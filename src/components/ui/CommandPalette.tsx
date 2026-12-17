import React, { useEffect, useState } from "react";
import {
  LayoutDashboard,
  FolderKanban,
  ShoppingBag,
  Cpu,
  Receipt,
  CreditCard,
  TrendingUp,
  PieChart,
  FileText,
  BarChart3,
  History,
  Search,
} from "lucide-react";
import { useApp } from "../../context/AppContext";
import type { PageId } from "../../types";

const COMMANDS: { id: PageId; label: string; group: string; icon: React.FC<{ className?: string }> }[] = [
  { id: "dashboard", label: "Buka Dashboard Finansial", group: "Navigasi", icon: LayoutDashboard },
  { id: "projects", label: "Manajemen Proyek", group: "Navigasi", icon: FolderKanban },
  { id: "purchases", label: "Purchase Orders (PO)", group: "Transaksi", icon: ShoppingBag },
  { id: "catalog", label: "Katalog Komponen", group: "Transaksi", icon: Cpu },
  { id: "expenses", label: "Pengeluaran Langsung (Non-PO)", group: "Transaksi", icon: Receipt },
  { id: "payments", label: "Buku Kas & Pembayaran", group: "Transaksi", icon: CreditCard },
  { id: "income", label: "Kas Masuk & Hibah", group: "Transaksi", icon: TrendingUp },
  { id: "budget", label: "Perencanaan Anggaran", group: "Kontrol", icon: PieChart },
  { id: "documents", label: "Brankas Dokumen & Bukti", group: "Kontrol", icon: FileText },
  { id: "reports", label: "Pusat Laporan Excel & Impor DB", group: "Kontrol", icon: BarChart3 },
  { id: "activity", label: "Log Aktivitas & Audit", group: "Kontrol", icon: History },
];

export const CommandPalette: React.FC = () => {
  const { commandOpen, setCommandOpen, setActivePage } = useApp();
  const [query, setQuery] = useState("");

  useEffect(() => {
    if (!commandOpen) setQuery("");
  }, [commandOpen]);

  useEffect(() => {
    if (!commandOpen) return;
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Escape") setCommandOpen(false);
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [commandOpen, setCommandOpen]);

  if (!commandOpen) return null;

  const filtered = COMMANDS.filter((c) =>
    c.label.toLowerCase().includes(query.toLowerCase()) ||
    c.group.toLowerCase().includes(query.toLowerCase())
  );

  return (
    <div className="fixed inset-0 z-50 flex items-start justify-center pt-24 px-4">
      <div
        className="fixed inset-0 bg-slate-950/50"
        onClick={() => setCommandOpen(false)}
      />
      <div className="relative z-10 w-full max-w-lg bg-white rounded-2xl shadow-2xl border border-slate-200 overflow-hidden">
        <div className="flex items-center px-4 py-3 border-b border-slate-200">
          <Search className="w-4 h-4 text-slate-400 mr-3 shrink-0" />
          <input
            autoFocus
            type="text"
            value={query}
            onChange={(e) => setQuery(e.target.value)}
            placeholder="Cari halaman atau aksi... (Esc untuk tutup)"
            className="w-full text-sm text-slate-900 placeholder:text-slate-400 focus:outline-none"
          />
        </div>
        <div className="max-h-80 overflow-y-auto p-2">
          {filtered.length === 0 ? (
            <p className="text-xs text-slate-400 text-center py-6">Tidak ada hasil cocok.</p>
          ) : (
            filtered.map((cmd) => {
              const Icon = cmd.icon;
              return (
                <button
                  key={cmd.id}
                  onClick={() => {
                    setActivePage(cmd.id);
                    setCommandOpen(false);
                  }}
                  className="w-full flex items-center justify-between px-3 py-2.5 rounded-lg text-left hover:bg-blue-50/70 group transition-colors"
                >
                  <div className="flex items-center gap-3">
                    <Icon className="w-4 h-4 text-slate-400 group-hover:text-blue-600" />
                    <span className="text-xs font-medium text-slate-800 group-hover:text-blue-700">
                      {cmd.label}
                    </span>
                  </div>
                  <span className="text-[10px] font-medium text-slate-400 uppercase">
                    {cmd.group}
                  </span>
                </button>
              );
            })
          )}
        </div>
      </div>
    </div>
  );
};
