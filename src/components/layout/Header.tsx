import React, { useEffect, useState } from "react";
import {
  ArrowDownToLine,
  ChevronDown,
  FolderKanban,
  Layers,
  RefreshCw,
  Search,
} from "lucide-react";
import { useApp } from "../../context/AppContext";
import { formatRupiah } from "../../lib/formatters";
import { api } from "../../lib/tauri";
import type { MasterSummaryMetrics, PageId } from "../../types";

const PAGE_TITLES: Record<PageId, { title: string; subtitle: string }> = {
  dashboard: { title: "Executive Financial Dashboard", subtitle: "Ringkasan kesehatan keuangan & realisasi anggaran" },
  projects: { title: "Manajemen Proyek", subtitle: "Kelola portofolio proyek & target pagu anggaran" },
  purchases: { title: "Purchase Orders (PO)", subtitle: "Pesanan barang multi-item & alokasi Hare-Niemeyer" },
  catalog: { title: "Katalog Komponen", subtitle: "Inventaris barang & perbandingan harga alokasi" },
  expenses: { title: "Pengeluaran Langsung (Non-PO)", subtitle: "Biaya operasional, transport, jasa & konsumsi" },
  payments: { title: "Buku Kas & Pembayaran", subtitle: "Pencatatan pembayaran & jejak audit pembatalan" },
  income: { title: "Kas Masuk (Income & Hibah)", subtitle: "Penerimaan dana termin, hibah & modal proyek" },
  budget: { title: "Alokasi Anggaran", subtitle: "Pagu kategori & pemantauan variansi belanja" },
  documents: { title: "Brankas Dokumen", subtitle: "Bukti transaksi, struk, kuitansi & faktur" },
  reports: { title: "Pusat Laporan & Database", subtitle: "Ekspor PDF & Excel ber-watermark, serta database anti-modifikasi" },
  activity: { title: "Log Aktivitas", subtitle: "Jejak audit permanen seluruh perubahan data" },
  profile: { title: "Profil Akun", subtitle: "Informasi akun & pengaturan PIN akses" },
  accounts: { title: "Manajemen Akun", subtitle: "Kelola akun Finance terdaftar (Khusus Developer)" },
};

export const Header: React.FC = () => {
  const {
    activePage,
    projects,
    activeProjectId,
    activeProject,
    setActiveProjectId,
    refreshTick,
    triggerRefresh,
    setCommandOpen,
    updateInfo,
    checkingUpdate,
    setUpdateModalOpen,
    checkForUpdate,
  } = useApp();

  const [summary, setSummary] = useState<MasterSummaryMetrics | null>(null);
  const [dropdownOpen, setDropdownOpen] = useState(false);

  useEffect(() => {
    api
      .getDashboardSummary(activeProjectId)
      .then(setSummary)
      .catch(() => {});
  }, [activeProjectId, refreshTick]);

  const handleRefresh = async () => {
    await triggerRefresh();
  };

  const info = PAGE_TITLES[activePage];

  return (
    <header className="h-16 bg-white border-b border-slate-200 px-6 flex items-center justify-between shrink-0 z-20">
      <div className="min-w-0">
        <div className="flex items-center gap-2">
          <h1 className="text-base font-bold text-slate-900 truncate">{info.title}</h1>
          {activeProject ? (
            <span className="px-2 py-0.5 rounded-md text-[10px] font-semibold bg-blue-50 text-blue-700 border border-blue-200">
              {activeProject.code}
            </span>
          ) : (
            <span className="px-2 py-0.5 rounded-md text-[10px] font-semibold bg-slate-100 text-slate-600 border border-slate-200">
              Semua Proyek
            </span>
          )}
        </div>
        <p className="text-[11px] text-slate-500 truncate">
          {activeProject ? activeProject.name : info.subtitle}
        </p>
      </div>

      <div className="flex items-center gap-3">
        {/* Quick Search / Command Palette */}
        <button
          onClick={() => setCommandOpen(true)}
          className="hidden md:flex items-center gap-2 px-3 py-1.5 rounded-lg border border-slate-200 bg-slate-50 hover:bg-slate-100 text-xs text-slate-500 transition-colors"
        >
          <Search className="w-3.5 h-3.5" />
          <span>Cari...</span>
          <kbd className="ml-1 px-1.5 py-0.5 text-[10px] font-mono bg-white border border-slate-200 rounded">
            Ctrl+K
          </kbd>
        </button>

        {/* Project Switcher */}
        <div className="relative">
          <button
            onClick={() => setDropdownOpen(!dropdownOpen)}
            className="flex items-center gap-2 px-3 py-1.5 rounded-lg border border-slate-200 bg-slate-50 hover:bg-slate-100 text-xs font-medium text-slate-800 transition-colors"
          >
            <FolderKanban className="w-4 h-4 text-blue-600 shrink-0" />
            <span className="max-w-[180px] truncate">
              {activeProject ? `${activeProject.code} - ${activeProject.name}` : "Semua Proyek"}
            </span>
            <ChevronDown className="w-3.5 h-3.5 text-slate-400" />
          </button>

          {dropdownOpen && (
            <>
              <div className="fixed inset-0 z-30" onClick={() => setDropdownOpen(false)} />
              <div className="absolute right-0 mt-2 w-72 bg-white rounded-xl shadow-xl border border-slate-200 z-40 py-1.5">
                <div className="px-3 py-1.5 border-b border-slate-100 text-[10px] font-semibold text-slate-400 uppercase tracking-wider">
                  Konteks Proyek Aktif
                </div>
                <div className="max-h-64 overflow-y-auto py-1">
                  <button
                    onClick={() => {
                      setActiveProjectId(null);
                      setDropdownOpen(false);
                    }}
                    className={`w-full text-left px-3 py-2 flex items-center gap-2.5 text-xs ${
                      activeProjectId === null
                        ? "bg-blue-50 text-blue-700 font-semibold"
                        : "text-slate-700 hover:bg-slate-50"
                    }`}
                  >
                    <Layers className="w-4 h-4 text-slate-400 shrink-0" />
                    <span>Semua Proyek (Portofolio)</span>
                  </button>
                  {projects.map((p) => (
                    <button
                      key={p.id}
                      onClick={() => {
                        setActiveProjectId(p.id);
                        setDropdownOpen(false);
                      }}
                      className={`w-full text-left px-3 py-2 flex items-center gap-2.5 text-xs border-t border-slate-50 ${
                        activeProjectId === p.id
                          ? "bg-blue-50 text-blue-700 font-semibold"
                          : "text-slate-700 hover:bg-slate-50"
                      }`}
                    >
                      <FolderKanban className="w-4 h-4 text-blue-500 shrink-0" />
                      <div className="truncate">
                        <span className="font-mono text-[10px] text-slate-400 mr-1.5">{p.code}</span>
                        <span>{p.name}</span>
                      </div>
                    </button>
                  ))}
                </div>
              </div>
            </>
          )}
        </div>

        {/* Quick KPIs */}
        {summary && (
          <div className="hidden xl:flex items-center gap-3 bg-slate-50 px-3 py-1.5 rounded-lg border border-slate-200 text-xs">
            <div>
              <span className="text-[10px] text-slate-400 block uppercase font-medium">
                Sisa Anggaran
              </span>
              <span className="font-bold text-slate-900 tabular-nums">
                {formatRupiah(summary.remainingBudget)}
              </span>
            </div>
            <div className="w-px h-6 bg-slate-200" />
            <div>
              <span className="text-[10px] text-slate-400 block uppercase font-medium">
                Kas Riil
              </span>
              <span
                className={`font-bold tabular-nums ${
                  summary.availableCashBalance < 0 ? "text-rose-600" : "text-emerald-600"
                }`}
              >
                {formatRupiah(summary.availableCashBalance)}
              </span>
            </div>
          </div>
        )}

        {updateInfo?.hasUpdate ? (
          <button
            onClick={() => setUpdateModalOpen(true)}
            className="inline-flex items-center gap-1.5 px-2.5 py-1.5 rounded-lg bg-blue-600 text-white text-xs font-semibold hover:bg-blue-700"
            title={`Update ke v${updateInfo.latestVersion}`}
          >
            <ArrowDownToLine className="w-3.5 h-3.5" />
            <span>Update v{updateInfo.latestVersion}</span>
          </button>
        ) : (
          <button
            onClick={() => checkForUpdate(true)}
            disabled={checkingUpdate}
            className="p-2 rounded-lg text-slate-500 hover:text-slate-900 hover:bg-slate-100 disabled:opacity-50"
            title="Cek Pembaruan"
          >
            <ArrowDownToLine className="w-4 h-4" />
          </button>
        )}

        <button
          onClick={handleRefresh}
          className="p-2 rounded-lg text-slate-500 hover:text-slate-900 hover:bg-slate-100"
          title="Segarkan Data"
        >
          <RefreshCw className="w-4 h-4" />
        </button>
      </div>
    </header>
  );
};
