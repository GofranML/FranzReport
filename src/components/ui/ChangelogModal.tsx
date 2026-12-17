import React from "react";
import { Bookmark, BookmarkCheck, Sparkles, X } from "lucide-react";
import { useApp } from "../../context/AppContext";
import { CHANGELOG_ENTRIES } from "../../data/changelog";

export const ChangelogModal: React.FC = () => {
  const {
    changelogOpen,
    setChangelogOpen,
    changelogPinned,
    setChangelogPinned,
    markChangelogSeen,
    toast,
  } = useApp();

  if (!changelogOpen) return null;

  const latest = CHANGELOG_ENTRIES[0];

  const handleClose = () => {
    markChangelogSeen();
    setChangelogOpen(false);
  };

  const handlePinToDashboard = () => {
    markChangelogSeen();
    setChangelogPinned(true);
    setChangelogOpen(false);
    toast.success("Changelog Disimpan", "Pita tag changelog kini tampil di menu Dashboard.");
  };

  return (
    <div className="fixed inset-0 z-50 flex items-center justify-center p-4">
      <div className="fixed inset-0 bg-slate-950/50" onClick={handleClose} />
      <div className="relative z-10 w-full max-w-lg bg-white rounded-2xl shadow-2xl border border-slate-200 flex flex-col max-h-[85vh] overflow-hidden">
        {/* Header */}
        <div className="px-6 py-4 border-b border-slate-200 flex items-start justify-between bg-slate-50">
          <div className="flex items-center gap-2.5">
            <div className="w-9 h-9 rounded-xl bg-blue-600 text-white flex items-center justify-center shrink-0">
              <Sparkles className="w-4 h-4" />
            </div>
            <div>
              <div className="flex items-center gap-2">
                <h3 className="text-base font-bold text-slate-900">Catatan Pembaruan</h3>
                <span className="px-2 py-0.5 rounded-full text-[10px] font-bold bg-blue-100 text-blue-700">
                  v{latest.version}
                </span>
              </div>
              <p className="text-xs text-slate-500 mt-0.5">{latest.title}</p>
            </div>
          </div>
          <button
            onClick={handleClose}
            className="p-1.5 rounded-lg text-slate-400 hover:text-slate-700 hover:bg-slate-200/60"
            aria-label="Tutup"
          >
            <X className="w-4 h-4" />
          </button>
        </div>

        {/* Body */}
        <div className="p-6 overflow-y-auto space-y-5">
          {CHANGELOG_ENTRIES.map((entry, idx) => (
            <div
              key={entry.version}
              className={`rounded-xl border p-4 ${
                idx === 0
                  ? "bg-blue-50/50 border-blue-200"
                  : "bg-slate-50/70 border-slate-200"
              }`}
            >
              <div className="flex items-center justify-between mb-2">
                <div className="flex items-center gap-2">
                  <span
                    className={`px-2 py-0.5 rounded-md text-[11px] font-bold ${
                      idx === 0
                        ? "bg-blue-600 text-white"
                        : "bg-slate-200 text-slate-700"
                    }`}
                  >
                    v{entry.version}
                  </span>
                  <span className="text-xs font-bold text-slate-900">{entry.title}</span>
                </div>
                <span className="text-[11px] text-slate-400">{entry.date}</span>
              </div>
              <ul className="space-y-1.5 text-xs text-slate-700 list-disc pl-4">
                {entry.items.map((item, i) => (
                  <li key={i}>{item}</li>
                ))}
              </ul>
            </div>
          ))}
        </div>

        {/* Footer */}
        <div className="px-6 py-3.5 border-t border-slate-200 bg-slate-50 flex items-center justify-between gap-2.5">
          {changelogPinned ? (
            <span className="inline-flex items-center gap-1.5 text-xs font-semibold text-emerald-700">
              <BookmarkCheck className="w-4 h-4" />
              Tersimpan di Pita Dashboard
            </span>
          ) : (
            <button
              onClick={handlePinToDashboard}
              className="inline-flex items-center gap-1.5 px-3.5 py-2 rounded-xl border border-blue-200 bg-blue-50 text-blue-700 text-xs font-semibold hover:bg-blue-100"
            >
              <Bookmark className="w-3.5 h-3.5" />
              Simpan ke Pita Dashboard
            </button>
          )}
          <button
            onClick={handleClose}
            className="px-4 py-2 rounded-xl bg-navy-900 text-white text-xs font-semibold hover:bg-navy-800 ml-auto"
          >
            Tutup
          </button>
        </div>
      </div>
    </div>
  );
};
