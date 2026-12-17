import React, { useEffect, useState } from "react";
import {
  AlertTriangle,
  ArrowUpRight,
  CreditCard,
  PlusCircle,
  Receipt,
  ShoppingBag,
  Sparkles,
  TrendingDown,
  TrendingUp,
  Wallet,
  X,
} from "lucide-react";
import {
  Bar,
  BarChart,
  Cell,
  Legend,
  Pie,
  PieChart,
  ResponsiveContainer,
  Tooltip,
  XAxis,
  YAxis,
} from "recharts";
import { useApp } from "../context/AppContext";
import { CHANGELOG_ENTRIES } from "../data/changelog";
import { formatCompactRupiah, formatDate, formatPercent, formatRupiah } from "../lib/formatters";
import { api } from "../lib/tauri";
import type {
  BudgetAlert,
  CategoryBudgetAnalysis,
  MasterSummaryMetrics,
  RecentActivityResponse,
} from "../types";
import { Badge, statusVariant } from "../components/ui/Badge";
import { CopyableId } from "../components/ui/CopyableId";

const CHART_COLORS = [
  "#2563EB",
  "#16A34A",
  "#F59E0B",
  "#E11D48",
  "#8B5CF6",
  "#06B6D4",
  "#EC4899",
  "#1D3557",
];

export const DashboardPage: React.FC = () => {
  const {
    activeProjectId,
    refreshTick,
    setActivePage,
    toast,
    changelogPinned,
    setChangelogPinned,
    setChangelogOpen,
  } = useApp();
  const [summary, setSummary] = useState<MasterSummaryMetrics | null>(null);
  const [categories, setCategories] = useState<CategoryBudgetAnalysis[]>([]);
  const [alerts, setAlerts] = useState<BudgetAlert[]>([]);
  const [recent, setRecent] = useState<RecentActivityResponse | null>(null);
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    let mounted = true;
    setLoading(true);
    Promise.all([
      api.getDashboardSummary(activeProjectId),
      api.getBudgetAnalysis(activeProjectId),
      api.getDashboardAlerts(activeProjectId),
      api.getRecentActivity(activeProjectId),
    ])
      .then(([s, c, a, r]) => {
        if (!mounted) return;
        setSummary(s);
        setCategories(c);
        setAlerts(a);
        setRecent(r);
      })
      .catch((err) => toast.error("Gagal memuat dashboard", String(err)))
      .finally(() => {
        if (mounted) setLoading(false);
      });
    return () => {
      mounted = false;
    };
  }, [activeProjectId, refreshTick]);

  if (loading && !summary) {
    return (
      <div className="grid grid-cols-1 md:grid-cols-2 xl:grid-cols-4 gap-4">
        {[1, 2, 3, 4].map((i) => (
          <div key={i} className="h-28 bg-white rounded-2xl border border-slate-200" />
        ))}
      </div>
    );
  }

  const isEmptyDb =
    summary &&
    summary.totalBudget === 0 &&
    summary.totalRealizedExpenses === 0 &&
    summary.totalIncome === 0;

  const latestChangelog = CHANGELOG_ENTRIES[0];

  return (
    <div className="space-y-6">
      {/* Pinned Changelog Ribbon Tag */}
      {changelogPinned && latestChangelog && (
        <div className="bg-blue-50 border border-blue-200 rounded-2xl px-4 py-3 flex flex-wrap items-center justify-between gap-3">
          <div className="flex items-center gap-2.5 min-w-0">
            <span className="inline-flex items-center gap-1 px-2.5 py-0.5 rounded-full bg-blue-600 text-white text-[11px] font-bold shrink-0">
              <Sparkles className="w-3 h-3" />
              v{latestChangelog.version}
            </span>
            <span className="text-xs font-semibold text-slate-800 truncate">
              {latestChangelog.title}
            </span>
          </div>
          <div className="flex items-center gap-2 shrink-0">
            <button
              onClick={() => setChangelogOpen(true)}
              className="px-3 py-1.5 rounded-lg bg-white border border-blue-200 text-blue-700 text-xs font-semibold hover:bg-blue-100/60"
            >
              Lihat Changelog
            </button>
            <button
              onClick={() => setChangelogPinned(false)}
              className="p-1.5 rounded-lg text-slate-400 hover:text-slate-700 hover:bg-blue-100"
              title="Lepas pita changelog"
              aria-label="Lepas pita changelog"
            >
              <X className="w-3.5 h-3.5" />
            </button>
          </div>
        </div>
      )}

      {/* Empty DB Onboarding Banner */}
      {isEmptyDb && (
        <div className="bg-navy-900 text-white rounded-2xl p-5 flex flex-col sm:flex-row items-start sm:items-center justify-between gap-4">
          <div>
            <h2 className="text-sm font-bold">Selamat Datang di FranzReport</h2>
            <p className="text-xs text-slate-300 mt-1">
              Belum ada data proyek tercatat. Mulai dengan membuat proyek baru.
            </p>
          </div>
          <div className="flex items-center gap-2.5 shrink-0">
            <button
              onClick={() => setActivePage("projects")}
              className="inline-flex items-center gap-1.5 px-3.5 py-2 rounded-xl bg-blue-600 text-white text-xs font-semibold hover:bg-blue-500"
            >
              <PlusCircle className="w-3.5 h-3.5" />
              Buat Proyek
            </button>
          </div>
        </div>
      )}

      {/* Alerts */}
      {alerts.length > 0 && (
        <div className="grid grid-cols-1 lg:grid-cols-2 gap-3">
          {alerts.slice(0, 4).map((a, idx) => (
            <div
              key={idx}
              className={`flex items-start gap-3 p-3.5 rounded-xl border ${
                a.level === "DANGER" || a.level === "CRITICAL"
                  ? "bg-rose-50/80 border-rose-200 text-rose-900"
                  : "bg-amber-50/80 border-amber-200 text-amber-900"
              }`}
            >
              <AlertTriangle className="w-4 h-4 shrink-0 mt-0.5" />
              <div className="min-w-0">
                <p className="text-xs font-bold">{a.title}</p>
                <p className="text-[11px] opacity-90 mt-0.5">{a.message}</p>
              </div>
            </div>
          ))}
        </div>
      )}

      {/* Primary KPI Cards */}
      {summary && (
        <div className="grid grid-cols-1 sm:grid-cols-2 xl:grid-cols-4 gap-4">
          <div className="bg-white rounded-2xl border border-slate-200 p-5 shadow-2xs">
            <div className="flex items-center justify-between">
              <span className="text-xs font-semibold text-slate-500">Total Pagu Anggaran</span>
              <div className="w-8 h-8 rounded-lg bg-blue-50 text-blue-600 flex items-center justify-center">
                <Wallet className="w-4 h-4" />
              </div>
            </div>
            <div className="text-xl font-bold text-slate-900 tabular-nums mt-2">
              {formatRupiah(summary.totalBudget)}
            </div>
            <div className="text-[11px] text-slate-500 mt-1.5 flex items-center justify-between">
              <span>Sisa Pagu</span>
              <span className="font-semibold text-slate-700 tabular-nums">
                {formatRupiah(summary.remainingBudget)}
              </span>
            </div>
          </div>

          <div className="bg-white rounded-2xl border border-slate-200 p-5 shadow-2xs">
            <div className="flex items-center justify-between">
              <span className="text-xs font-semibold text-slate-500">Realisasi Belanja</span>
              <div className="w-8 h-8 rounded-lg bg-rose-50 text-rose-600 flex items-center justify-center">
                <TrendingDown className="w-4 h-4" />
              </div>
            </div>
            <div className="text-xl font-bold text-slate-900 tabular-nums mt-2">
              {formatRupiah(summary.totalRealizedExpenses)}
            </div>
            <div className="text-[11px] text-slate-500 mt-1.5 flex items-center justify-between">
              <span>Utilisasi Pagu</span>
              <span className="font-semibold text-slate-800 tabular-nums">
                {formatPercent(summary.budgetUtilizationRate)}
              </span>
            </div>
          </div>

          <div className="bg-white rounded-2xl border border-slate-200 p-5 shadow-2xs">
            <div className="flex items-center justify-between">
              <span className="text-xs font-semibold text-slate-500">Kas Masuk (Income)</span>
              <div className="w-8 h-8 rounded-lg bg-emerald-50 text-emerald-600 flex items-center justify-center">
                <TrendingUp className="w-4 h-4" />
              </div>
            </div>
            <div className="text-xl font-bold text-slate-900 tabular-nums mt-2">
              {formatRupiah(summary.totalIncome)}
            </div>
            <div className="text-[11px] text-slate-500 mt-1.5 flex items-center justify-between">
              <span>Saldo Kas Riil</span>
              <span
                className={`font-semibold tabular-nums ${
                  summary.availableCashBalance < 0 ? "text-rose-600" : "text-emerald-600"
                }`}
              >
                {formatRupiah(summary.availableCashBalance)}
              </span>
            </div>
          </div>

          <div className="bg-white rounded-2xl border border-slate-200 p-5 shadow-2xs">
            <div className="flex items-center justify-between">
              <span className="text-xs font-semibold text-slate-500">Sisa Kewajiban Bayar</span>
              <div className="w-8 h-8 rounded-lg bg-amber-50 text-amber-600 flex items-center justify-center">
                <CreditCard className="w-4 h-4" />
              </div>
            </div>
            <div className="text-xl font-bold text-slate-900 tabular-nums mt-2">
              {formatRupiah(summary.outstandingLiabilities)}
            </div>
            <div className="text-[11px] text-slate-500 mt-1.5 flex items-center justify-between">
              <span>Total PO / Non-PO</span>
              <span className="font-semibold text-slate-700 tabular-nums">
                {summary.totalPurchaseOrders} PO · {summary.totalDirectExpenses} Exp
              </span>
            </div>
          </div>
        </div>
      )}

      {/* Quick Actions */}
      <div className="flex flex-wrap items-center gap-2.5">
        <button
          onClick={() => setActivePage("purchases")}
          className="inline-flex items-center gap-1.5 px-3.5 py-2 rounded-xl bg-navy-900 text-white text-xs font-semibold hover:bg-navy-800 transition-colors"
        >
          <ShoppingBag className="w-3.5 h-3.5" />
          Buat Purchase Order
        </button>
        <button
          onClick={() => setActivePage("expenses")}
          className="inline-flex items-center gap-1.5 px-3.5 py-2 rounded-xl bg-white border border-slate-200 text-slate-700 text-xs font-semibold hover:bg-slate-50 transition-colors"
        >
          <Receipt className="w-3.5 h-3.5" />
          Catat Pengeluaran Non-PO
        </button>
        <button
          onClick={() => setActivePage("payments")}
          className="inline-flex items-center gap-1.5 px-3.5 py-2 rounded-xl bg-white border border-slate-200 text-slate-700 text-xs font-semibold hover:bg-slate-50"
        >
          <CreditCard className="w-3.5 h-3.5" />
          Catat Pembayaran
        </button>
      </div>

      {/* Charts */}
      <div className="grid grid-cols-1 xl:grid-cols-3 gap-5">
        <div className="xl:col-span-2 bg-white rounded-2xl border border-slate-200 p-5">
          <div className="flex items-center justify-between mb-4">
            <div>
              <h3 className="text-sm font-bold text-slate-900">Pagu vs Realisasi per Kategori</h3>
              <p className="text-[11px] text-slate-500">Perbandingan alokasi anggaran terhadap belanja aktual</p>
            </div>
            <button
              onClick={() => setActivePage("budget")}
              className="text-xs font-semibold text-blue-600 hover:underline flex items-center gap-1"
            >
              Detail <ArrowUpRight className="w-3.5 h-3.5" />
            </button>
          </div>
          {categories.length === 0 ? (
            <div className="h-64 flex items-center justify-center text-xs text-slate-400">
              Belum ada kategori anggaran.
            </div>
          ) : (
            <div className="h-64">
              <ResponsiveContainer width="100%" height="100%">
                <BarChart data={categories}>
                  <XAxis dataKey="category" tick={{ fontSize: 11 }} />
                  <YAxis tickFormatter={(v) => formatCompactRupiah(v)} tick={{ fontSize: 11 }} />
                  <Tooltip formatter={(val: number) => formatRupiah(val)} />
                  <Legend wrapperStyle={{ fontSize: 11 }} />
                  <Bar dataKey="allocatedAmount" name="Pagu Anggaran" fill="#CBD5E1" radius={[4, 4, 0, 0]} isAnimationActive={false} />
                  <Bar dataKey="realizedAmount" name="Realisasi" fill="#2563EB" radius={[4, 4, 0, 0]} isAnimationActive={false} />
                </BarChart>
              </ResponsiveContainer>
            </div>
          )}
        </div>

        <div className="bg-white rounded-2xl border border-slate-200 p-5">
          <h3 className="text-sm font-bold text-slate-900">Komposisi Belanja</h3>
          <p className="text-[11px] text-slate-500 mb-4">Distribusi realisasi per kategori</p>
          {categories.filter((c) => c.realizedAmount > 0).length === 0 ? (
            <div className="h-64 flex items-center justify-center text-xs text-slate-400">
              Belum ada realisasi belanja.
            </div>
          ) : (
            <div className="h-64">
              <ResponsiveContainer width="100%" height="100%">
                <PieChart>
                  <Pie
                    data={categories.filter((c) => c.realizedAmount > 0)}
                    dataKey="realizedAmount"
                    nameKey="category"
                    innerRadius={52}
                    outerRadius={82}
                    paddingAngle={3}
                    isAnimationActive={false}
                  >
                    {categories
                      .filter((c) => c.realizedAmount > 0)
                      .map((_, i) => (
                        <Cell key={i} fill={CHART_COLORS[i % CHART_COLORS.length]} />
                      ))}
                  </Pie>
                  <Tooltip formatter={(val: number) => formatRupiah(val)} />
                  <Legend wrapperStyle={{ fontSize: 11 }} />
                </PieChart>
              </ResponsiveContainer>
            </div>
          )}
        </div>
      </div>

      {/* Recent Transactions */}
      {recent && (
        <div className="grid grid-cols-1 lg:grid-cols-2 gap-5">
          <div className="bg-white rounded-2xl border border-slate-200 p-5">
            <div className="flex items-center justify-between mb-3">
              <h3 className="text-sm font-bold text-slate-900">Purchase Order Terbaru</h3>
              <button
                onClick={() => setActivePage("purchases")}
                className="text-xs font-semibold text-blue-600 hover:underline"
              >
                Lihat Semua
              </button>
            </div>
            {recent.recentPurchaseOrders.length === 0 ? (
              <p className="text-xs text-slate-400 py-6 text-center">Belum ada Purchase Order.</p>
            ) : (
              <div className="divide-y divide-slate-100">
                {recent.recentPurchaseOrders.map((po) => (
                  <div key={po.id} className="py-2.5 flex items-center justify-between gap-3">
                    <div className="min-w-0">
                      <CopyableId value={po.transactionId} />
                      <p className="text-[11px] text-slate-500 truncate">
                        {po.marketplace || "Umum"} · {formatDate(po.orderDate)}
                      </p>
                    </div>
                    <div className="text-right shrink-0">
                      <div className="text-xs font-bold text-slate-900 tabular-nums">
                        {formatRupiah(po.orderTotal)}
                      </div>
                      <Badge variant={statusVariant(po.paymentStatus)}>{po.paymentStatus}</Badge>
                    </div>
                  </div>
                ))}
              </div>
            )}
          </div>

          <div className="bg-white rounded-2xl border border-slate-200 p-5">
            <div className="flex items-center justify-between mb-3">
              <h3 className="text-sm font-bold text-slate-900">Pembayaran Terbaru</h3>
              <button
                onClick={() => setActivePage("payments")}
                className="text-xs font-semibold text-blue-600 hover:underline"
              >
                Lihat Semua
              </button>
            </div>
            {recent.recentPayments.length === 0 ? (
              <p className="text-xs text-slate-400 py-6 text-center">Belum ada pembayaran tercatat.</p>
            ) : (
              <div className="divide-y divide-slate-100">
                {recent.recentPayments.map((pay) => (
                  <div key={pay.id} className="py-2.5 flex items-center justify-between gap-3">
                    <div className="min-w-0">
                      <CopyableId value={pay.paymentNumber} />
                      <p className="text-[11px] text-slate-500 truncate">
                        {pay.targetLabel || "-"} · {pay.paymentMethod || "-"}
                      </p>
                    </div>
                    <div className="text-right shrink-0">
                      <div className="text-xs font-bold text-emerald-700 tabular-nums">
                        {formatRupiah(pay.amount)}
                      </div>
                      <span className="text-[10px] text-slate-400">{formatDate(pay.paymentDate)}</span>
                    </div>
                  </div>
                ))}
              </div>
            )}
          </div>
        </div>
      )}
    </div>
  );
};
