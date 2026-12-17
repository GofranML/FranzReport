import React, { useEffect, useState } from "react";
import {
  Database,
  Download,
  FileSpreadsheet,
  FileText,
  FolderKanban,
  HardDrive,
  ShieldAlert,
  ShieldCheck,
  Upload,
} from "lucide-react";
import { useApp } from "../context/AppContext";
import { formatDateTime, formatFileSize } from "../lib/formatters";
import { api } from "../lib/tauri";
import type { DbInfo } from "../types";

export const ReportsPage: React.FC = () => {
  const { activeProjectId, projects, currentUser, refreshTick, triggerRefresh, toast } = useApp();
  const [exportProjectId, setExportProjectId] = useState<string | null>(activeProjectId);
  const [dbInfo, setDbInfo] = useState<DbInfo | null>(null);
  const [busy, setBusy] = useState(false);

  useEffect(() => {
    setExportProjectId(activeProjectId);
  }, [activeProjectId]);

  useEffect(() => {
    api.getDbInfo().then(setDbInfo).catch(() => {});
  }, [refreshTick]);

  const selectedProject = projects.find((p) => p.id === exportProjectId) ?? null;
  const fileSuffix = selectedProject ? selectedProject.code : "Semua_Proyek";

  const handlePdf = async () => {
    const out = await api.saveFile(`FranzReport_${fileSuffix}.pdf`, [
      { name: "PDF Document", extensions: ["pdf"] },
    ]);
    if (!out) return;
    try {
      setBusy(true);
      await api.exportPdfReport(exportProjectId, out);
      toast.success("Laporan PDF Ber-Watermark Berhasil Dibuat", out);
      await triggerRefresh();
    } catch (err) {
      toast.error("Gagal mengekspor PDF", String(err));
    } finally {
      setBusy(false);
    }
  };

  const handleExcel = async () => {
    const out = await api.saveFile(`FranzReport_${fileSuffix}.xlsx`, [
      { name: "Excel Workbook", extensions: ["xlsx"] },
    ]);
    if (!out) return;
    try {
      setBusy(true);
      await api.exportExcelReport(exportProjectId, out);
      toast.success("Laporan Excel Ber-Watermark Berhasil Dibuat", out);
      await triggerRefresh();
    } catch (err) {
      toast.error("Gagal mengekspor Excel", String(err));
    } finally {
      setBusy(false);
    }
  };

  const handleRestoreSigned = async () => {
    const picked = await api.pickFile([{ name: "SQLite Database", extensions: ["db", "sqlite"] }]);
    if (!picked || typeof picked !== "string") return;
    try {
      setBusy(true);
      const res = await api.restoreSignedDatabase(picked);
      toast.success(
        "Database Terverifikasi & Dipulihkan",
        `${res.projects} proyek, ${res.purchaseOrders} PO, ${res.directExpenses} pengeluaran, ${res.payments} pembayaran.`
      );
      await triggerRefresh();
    } catch (err) {
      toast.error("Upload Database Ditolak", String(err));
      await triggerRefresh();
    } finally {
      setBusy(false);
    }
  };

  const handleLegacyImport = async () => {
    const picked = await api.pickFile([{ name: "Legacy SQLite DB", extensions: ["db", "sqlite"] }]);
    if (!picked || typeof picked !== "string") return;
    try {
      setBusy(true);
      const res = await api.importLegacyDatabase(picked);
      toast.success(
        "Migrasi Aplikasi Lama Berhasil",
        `${res.projects} proyek, ${res.purchaseOrders} PO, ${res.directExpenses} pengeluaran, ${res.payments} pembayaran, ${res.documents} dokumen.`
      );
      await triggerRefresh();
    } catch (err) {
      toast.error("Gagal migrasi database lama", String(err));
    } finally {
      setBusy(false);
    }
  };

  const handleBackup = async () => {
    const out = await api.saveFile("financial_signed_backup.db", [
      { name: "SQLite Database", extensions: ["db"] },
    ]);
    if (!out) return;
    try {
      await api.backupDatabase(out);
      toast.success("Cadangan Database Tersegel Berhasil", out);
      await triggerRefresh();
    } catch (err) {
      toast.error("Gagal mencadangkan database", String(err));
    }
  };

  return (
    <div className="space-y-6">
      {/* Project Scope Selector for Export */}
      <div className="bg-white rounded-2xl border border-slate-200 p-5 flex flex-col sm:flex-row items-start sm:items-center justify-between gap-4">
        <div className="flex items-center gap-3">
          <div className="w-10 h-10 rounded-xl bg-blue-50 text-blue-600 flex items-center justify-center shrink-0">
            <FolderKanban className="w-5 h-5" />
          </div>
          <div>
            <h3 className="text-sm font-bold text-slate-900">Lingkup Proyek untuk Ekspor</h3>
            <p className="text-xs text-slate-500">
              Pilih semua proyek atau proyek tertentu sebelum mengekspor PDF / Excel.
            </p>
          </div>
        </div>
        <select
          value={exportProjectId ?? ""}
          onChange={(e) => setExportProjectId(e.target.value || null)}
          className="w-full sm:w-80 px-3.5 py-2 rounded-xl border border-slate-300 bg-slate-50 text-xs font-semibold text-slate-800 focus:outline-none focus:border-blue-600"
        >
          <option value="">Semua Proyek (Portofolio Gabungan)</option>
          {projects.map((p) => (
            <option key={p.id} value={p.id}>
              {p.code} — {p.name}
            </option>
          ))}
        </select>
      </div>

      {/* 2 Export Choices: PDF & XLSX */}
      <div className="grid grid-cols-1 lg:grid-cols-2 gap-4">
        <div className="bg-white rounded-2xl border border-slate-200 p-6 flex flex-col justify-between gap-4">
          <div className="flex items-start gap-4">
            <div className="w-12 h-12 rounded-2xl bg-rose-50 text-rose-600 flex items-center justify-center shrink-0">
              <FileText className="w-6 h-6" />
            </div>
            <div>
              <h3 className="text-sm font-bold text-slate-900">Ekspor Laporan PDF (.pdf)</h3>
              <p className="text-xs text-slate-500 mt-1">
                Dokumen PDF terenkripsi (RC4-128) dengan metadata lengkap, hash verifikasi, serta
                watermark diagonal permanen yang tidak dapat dihapus.
              </p>
            </div>
          </div>
          <button
            disabled={busy}
            onClick={handlePdf}
            className="inline-flex items-center justify-center gap-2 px-5 py-2.5 rounded-xl bg-rose-600 text-white text-xs font-semibold hover:bg-rose-700 disabled:opacity-50"
          >
            <Download className="w-4 h-4" />
            Ekspor PDF (.pdf)
          </button>
        </div>

        <div className="bg-white rounded-2xl border border-slate-200 p-6 flex flex-col justify-between gap-4">
          <div className="flex items-start gap-4">
            <div className="w-12 h-12 rounded-2xl bg-emerald-50 text-emerald-600 flex items-center justify-center shrink-0">
              <FileSpreadsheet className="w-6 h-6" />
            </div>
            <div>
              <h3 className="text-sm font-bold text-slate-900">Ekspor Laporan Excel (.xlsx)</h3>
              <p className="text-xs text-slate-500 mt-1">
                Buku kerja Excel lengkap dengan sheet Metadata &amp; Verifikasi, watermark header/footer,
                serta proteksi kata sandi pada setiap lembar kerja.
              </p>
            </div>
          </div>
          <button
            disabled={busy}
            onClick={handleExcel}
            className="inline-flex items-center justify-center gap-2 px-5 py-2.5 rounded-xl bg-emerald-600 text-white text-xs font-semibold hover:bg-emerald-700 disabled:opacity-50"
          >
            <Download className="w-4 h-4" />
            Ekspor Excel (.xlsx)
          </button>
        </div>
      </div>

      {/* Database Management & Integrity */}
      <div className="bg-white rounded-2xl border border-slate-200 p-6 space-y-4">
        <div className="flex flex-wrap items-center justify-between gap-3">
          <div className="flex items-center gap-2.5">
            <HardDrive className="w-5 h-5 text-blue-600" />
            <h3 className="text-sm font-bold text-slate-900">Manajemen Database Anti-Modifikasi</h3>
          </div>
          {dbInfo && (
            <div
              className={`inline-flex items-center gap-1.5 px-3 py-1 rounded-full text-[11px] font-semibold ${
                dbInfo.integrityValid
                  ? "bg-emerald-50 text-emerald-700 border border-emerald-200"
                  : "bg-rose-50 text-rose-700 border border-rose-200"
              }`}
            >
              {dbInfo.integrityValid ? (
                <ShieldCheck className="w-3.5 h-3.5" />
              ) : (
                <ShieldAlert className="w-3.5 h-3.5" />
              )}
              {dbInfo.integrityValid
                ? `Segel Kriptografi Valid (${dbInfo.sealHashShort ?? "-"})`
                : "Peringatan: Integritas Database Tidak Valid"}
            </div>
          )}
        </div>

        {dbInfo && (
          <div className="grid grid-cols-2 sm:grid-cols-5 gap-3 bg-slate-50 p-4 rounded-xl border border-slate-200 text-xs">
            <div>
              <span className="text-[10px] text-slate-400 block uppercase">Ukuran DB</span>
              <span className="font-bold tabular-nums">{formatFileSize(dbInfo.dbSizeBytes)}</span>
            </div>
            <div>
              <span className="text-[10px] text-slate-400 block uppercase">Proyek</span>
              <span className="font-bold tabular-nums">{dbInfo.projectCount}</span>
            </div>
            <div>
              <span className="text-[10px] text-slate-400 block uppercase">Purchase Orders</span>
              <span className="font-bold tabular-nums">{dbInfo.poCount}</span>
            </div>
            <div>
              <span className="text-[10px] text-slate-400 block uppercase">Non-PO</span>
              <span className="font-bold tabular-nums">{dbInfo.expenseCount}</span>
            </div>
            <div>
              <span className="text-[10px] text-slate-400 block uppercase">Pembayaran</span>
              <span className="font-bold tabular-nums">{dbInfo.paymentCount}</span>
            </div>
            <div className="col-span-2 sm:col-span-5 text-[11px] text-slate-500 font-mono truncate pt-2 border-t border-slate-200">
              Lokasi: {dbInfo.dbPath}
              {dbInfo.lastSealedAt ? ` | Disegel: ${formatDateTime(dbInfo.lastSealedAt)}` : ""}
            </div>
          </div>
        )}

        <div className="flex flex-wrap gap-3">
          <button
            onClick={handleBackup}
            className="inline-flex items-center gap-1.5 px-4 py-2 rounded-xl bg-navy-900 text-white text-xs font-semibold hover:bg-navy-800"
          >
            <Database className="w-4 h-4" />
            Cadangkan Database Tersegel (.db)
          </button>
          <button
            disabled={busy}
            onClick={handleRestoreSigned}
            className="inline-flex items-center gap-1.5 px-4 py-2 rounded-xl bg-white border border-slate-300 text-slate-700 text-xs font-semibold hover:bg-slate-50 disabled:opacity-50"
          >
            <Upload className="w-4 h-4" />
            Upload / Pulihkan Database (.db)
          </button>
        </div>
        <p className="text-[11px] text-slate-500">
          Setiap file database yang diunggah diverifikasi menggunakan tanda tangan HMAC-SHA256. Database palsu
          atau hasil modifikasi eksternal akan ditolak otomatis dan dicatat ke Log Aktivitas.
        </p>
      </div>

      {/* Developer-Only Legacy Migration */}
      {currentUser?.role === "DEVELOPER" && (
        <div className="bg-slate-50 rounded-2xl border border-slate-200 p-6 flex flex-col sm:flex-row items-start sm:items-center justify-between gap-4">
          <div>
            <h3 className="text-sm font-bold text-slate-900">
              Migrasi Aplikasi Lama (Khusus Developer)
            </h3>
            <p className="text-xs text-slate-500 mt-1 max-w-2xl">
              Impor satu kali file <code className="bg-slate-200/70 px-1 rounded">financial.db</code> dari
              aplikasi web lama beserta seluruh metadata asli (ID, tanggal, timestamp, log, dan folder{" "}
              <code className="bg-slate-200/70 px-1 rounded">uploads/</code>).
            </p>
          </div>
          <button
            disabled={busy}
            onClick={handleLegacyImport}
            className="inline-flex items-center gap-1.5 px-4 py-2 rounded-xl bg-blue-600 text-white text-xs font-semibold hover:bg-blue-700 disabled:opacity-50 shrink-0"
          >
            <Upload className="w-4 h-4" />
            Impor financial.db Lama
          </button>
        </div>
      )}
    </div>
  );
};
