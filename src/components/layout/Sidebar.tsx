import React, { useState } from "react";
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
  PanelLeftClose,
  PanelLeftOpen,
  UserCircle,
  Users,
  LogOut,
} from "lucide-react";
import { useApp } from "../../context/AppContext";
import { BrandLogo } from "../ui/BrandLogo";
import { UserAvatar } from "../ui/UserAvatar";
import type { PageId } from "../../types";

const BASE_NAV_GROUPS: {
  title: string;
  items: { id: PageId; label: string; icon: React.FC<{ className?: string }> }[];
}[] = [
  {
    title: "Ringkasan",
    items: [
      { id: "dashboard", label: "Dashboard", icon: LayoutDashboard },
      { id: "projects", label: "Manajemen Proyek", icon: FolderKanban },
    ],
  },
  {
    title: "Transaksi",
    items: [
      { id: "purchases", label: "Purchase Orders", icon: ShoppingBag },
      { id: "catalog", label: "Katalog Komponen", icon: Cpu },
      { id: "expenses", label: "Pengeluaran Non-PO", icon: Receipt },
      { id: "payments", label: "Buku Kas & Bayar", icon: CreditCard },
      { id: "income", label: "Kas Masuk (Income)", icon: TrendingUp },
    ],
  },
  {
    title: "Kontrol & Laporan",
    items: [
      { id: "budget", label: "Alokasi Anggaran", icon: PieChart },
      { id: "documents", label: "Brankas Dokumen", icon: FileText },
      { id: "reports", label: "Laporan & Database", icon: BarChart3 },
      { id: "activity", label: "Log Aktivitas", icon: History },
    ],
  },
];

export const Sidebar: React.FC = () => {
  const { activePage, setActivePage, currentUser, logoutUser } = useApp();
  const [collapsed, setCollapsed] = useState(false);

  const accountItems: { id: PageId; label: string; icon: React.FC<{ className?: string }> }[] = [
    { id: "profile", label: "Profil Akun", icon: UserCircle },
  ];
  if (currentUser?.role === "DEVELOPER") {
    accountItems.push({ id: "accounts", label: "Manajemen Akun", icon: Users });
  }

  const navGroups = [
    ...BASE_NAV_GROUPS,
    { title: "Akun & Akses", items: accountItems },
  ];

  return (
    <aside
      className={`${
        collapsed ? "w-16" : "w-60"
      } bg-navy-900 text-white flex flex-col border-r border-navy-800 shrink-0 select-none`}
    >
      {/* Brand */}
      <div
        className={`h-16 flex items-center border-b border-navy-800 ${
          collapsed ? "justify-center px-2" : "justify-between px-4"
        }`}
      >
        {!collapsed && (
          <button
            onClick={() => setActivePage("dashboard")}
            className="flex items-center gap-2.5 min-w-0"
          >
            <BrandLogo size={32} />
            <span className="text-sm font-bold tracking-tight text-white truncate">
              FranzReport
            </span>
          </button>
        )}
        <button
          onClick={() => setCollapsed(!collapsed)}
          className="p-2 rounded-lg text-slate-400 hover:text-white hover:bg-navy-800"
          title={collapsed ? "Perluas Sidebar" : "Ciutkan Sidebar"}
        >
          {collapsed ? (
            <PanelLeftOpen className="w-4 h-4" />
          ) : (
            <PanelLeftClose className="w-4 h-4" />
          )}
        </button>
      </div>

      {/* Navigation */}
      <nav className="flex-1 px-2 py-3 space-y-4 overflow-y-auto">
        {navGroups.map((group) => (
          <div key={group.title}>
            {!collapsed && (
              <div className="px-3 pb-1 text-[10px] font-semibold text-slate-400 uppercase tracking-wider">
                {group.title}
              </div>
            )}
            <div className="space-y-0.5">
              {group.items.map((item) => {
                const Icon = item.icon;
                const isActive = activePage === item.id;
                return (
                  <button
                    key={item.id}
                    onClick={() => setActivePage(item.id)}
                    title={collapsed ? item.label : undefined}
                    className={`${
                      collapsed
                        ? "w-10 h-10 mx-auto justify-center"
                        : "w-full px-3 py-2 justify-start gap-3"
                    } flex items-center rounded-xl text-xs font-medium ${
                      isActive
                        ? "bg-blue-600 text-white font-semibold"
                        : "text-slate-300 hover:text-white hover:bg-navy-800"
                    }`}
                  >
                    <Icon
                      className={`w-4 h-4 shrink-0 ${
                        isActive ? "text-white" : "text-slate-400"
                      }`}
                    />
                    {!collapsed && <span className="truncate">{item.label}</span>}
                  </button>
                );
              })}
            </div>
          </div>
        ))}
      </nav>

      {/* Footer: Logged-in User */}
      {currentUser && (
        <div className="p-2.5 border-t border-navy-800 bg-navy-950/40">
          {collapsed ? (
            <button
              onClick={() => setActivePage("profile")}
              title={`${currentUser.name} (${currentUser.role})`}
              className="w-10 h-10 mx-auto flex items-center justify-center rounded-xl hover:bg-navy-800"
            >
              <UserAvatar name={currentUser.name} seed={currentUser.avatarSeed} size="sm" />
            </button>
          ) : (
            <div className="flex items-center justify-between gap-2 px-1">
              <button
                onClick={() => setActivePage("profile")}
                className="flex items-center gap-2.5 min-w-0 text-left hover:opacity-90"
              >
                <UserAvatar name={currentUser.name} seed={currentUser.avatarSeed} size="sm" />
                <div className="min-w-0">
                  <div className="text-xs font-semibold text-white truncate">
                    {currentUser.name}
                  </div>
                  <div className="text-[10px] text-slate-400 uppercase tracking-wider">
                    {currentUser.role}
                  </div>
                </div>
              </button>
              <button
                onClick={logoutUser}
                title="Keluar"
                className="p-1.5 rounded-lg text-slate-400 hover:text-rose-400 hover:bg-navy-800 shrink-0"
              >
                <LogOut className="w-4 h-4" />
              </button>
            </div>
          )}
        </div>
      )}
    </aside>
  );
};
