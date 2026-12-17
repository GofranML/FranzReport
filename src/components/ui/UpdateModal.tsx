import React, { useState } from "react";
import { ArrowDownToLine, ShieldCheck, X } from "lucide-react";
import { useApp } from "../../context/AppContext";
import { formatFileSize } from "../../lib/formatters";
import { api } from "../../lib/tauri";

export const UpdateModal: React.FC = () => {
  const { updateInfo, updateModalOpen, setUpdateModalOpen, toast } = useApp();
  const [installing, setInstalling] = useState(false);

  if (!updateModalOpen || !updateInfo || !updateInfo.hasUpdate) return null;

  const handleInstall = async () => {
    try {
      setInstalling(true);
      await api.installUpdate({
        downloadUrl: updateInfo.downloadUrl,
        assetName: updateInfo.assetName,
        latestVersion: updateInfo.latestVersion,
      });
    } catch (err) {
      toast.error("Gagal memperbarui aplikasi", String(err));
      setInstalling(false);
    }
  };

  return (
    <div className="fixed inset-0 z-50 flex items-center justify-center p-4">
      <div
        className="fixed inset-0 bg-slate-950/50"
        onClick={() => !installing && setUpdateModalOpen(false)}
      />
      <div className="relative z-10 w-full max-w-md bg-white rounded-2xl shadow-2xl border border-slate-200 overflow-hidden">
        <div className="px-6 py-4 border-b border-slate-200 flex items-start justify-between bg-slate-50">
          <div>
            <h3 className="text-base font-bold text-slate-900">
              Pembaruan Tersedia (v{updateInfo.latestVersion})
            </h3>
            <p className="text-xs text-slate-500 mt-0.5">
              Versi terpasang: v{updateInfo.currentVersion} · Ukuran:{" "}
              {formatFileSize(updateInfo.assetSize)}
            </p>
          </div>
          {!installing && (
            <button
              onClick={() => setUpdateModalOpen(false)}
              className="p-1.5 rounded-lg text-slate-400 hover:text-slate-700 hover:bg-slate-200/60"
              aria-label="Tutup"
            >
              <X className="w-4 h-4" />
            </button>
          )}
        </div>

        <div className="p-6 space-y-4">
          <div className="p-3.5 rounded-xl bg-emerald-50 border border-emerald-200 flex items-start gap-2.5 text-emerald-900">
            <ShieldCheck className="w-4 h-4 text-emerald-600 shrink-0 mt-0.5" />
            <p className="text-xs leading-relaxed">
              <strong>Data &amp; database Anda tetap aman</strong> (tidak akan terhapus) dan
              sistem akan mencadangkan database secara otomatis sebelum proses pembaruan berjalan.
            </p>
          </div>

          {updateInfo.releaseNotes && (
            <div className="bg-slate-50 border border-slate-200 rounded-xl p-3.5 max-h-40 overflow-y-auto">
              <div className="text-[10px] font-semibold text-slate-400 uppercase tracking-wider mb-1.5">
                Catatan Rilis
              </div>
              <pre className="text-xs text-slate-700 whitespace-pre-wrap font-sans">
                {updateInfo.releaseNotes}
              </pre>
            </div>
          )}
        </div>

        <div className="px-6 py-3.5 border-t border-slate-200 bg-slate-50 flex items-center justify-end gap-2.5">
          <button
            disabled={installing}
            onClick={() => setUpdateModalOpen(false)}
            className="px-4 py-2 rounded-xl border border-slate-300 bg-white text-slate-700 text-xs font-semibold hover:bg-slate-50 disabled:opacity-50"
          >
            Nanti Saja
          </button>
          <button
            disabled={installing}
            onClick={handleInstall}
            className="inline-flex items-center gap-1.5 px-4 py-2 rounded-xl bg-blue-600 text-white text-xs font-semibold hover:bg-blue-700 disabled:opacity-50"
          >
            <ArrowDownToLine className="w-3.5 h-3.5" />
            {installing ? "Mencadangkan & Mengunduh..." : "Update Sekarang"}
          </button>
        </div>
      </div>
    </div>
  );
};
