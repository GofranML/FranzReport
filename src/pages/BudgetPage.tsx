import React, { useEffect, useState } from "react";
import { Pencil, Plus, Trash2 } from "lucide-react";
import { useApp } from "../context/AppContext";
import { formatPercent, formatRupiah } from "../lib/formatters";
import { api } from "../lib/tauri";
import type { CategoryBudgetAnalysis } from "../types";
import { Badge, statusVariant } from "../components/ui/Badge";
import { ConfirmDialog } from "../components/ui/ConfirmDialog";
import { CurrencyInput } from "../components/ui/CurrencyInput";
import { EmptyState } from "../components/ui/EmptyState";
import { Modal } from "../components/ui/Modal";

export const BudgetPage: React.FC = () => {
  const { activeProjectId, refreshTick, triggerRefresh, toast } = useApp();
  const [cats, setCats] = useState<CategoryBudgetAnalysis[]>([]);
  const [modalOpen, setModalOpen] = useState(false);
  const [editing, setEditing] = useState<CategoryBudgetAnalysis | null>(null);
  const [deleteTarget, setDeleteTarget] = useState<CategoryBudgetAnalysis | null>(null);

  const [category, setCategory] = useState("");
  const [allocatedAmount, setAllocatedAmount] = useState(0);
  const [saving, setSaving] = useState(false);

  useEffect(() => {
    api.getBudgetAnalysis(activeProjectId).then(setCats).catch(() => {});
  }, [activeProjectId, refreshTick]);

  const openCreate = () => {
    setEditing(null);
    setCategory("");
    setAllocatedAmount(0);
    setModalOpen(true);
  };

  const openEdit = (c: CategoryBudgetAnalysis) => {
    setEditing(c);
    setCategory(c.category);
    setAllocatedAmount(c.allocatedAmount);
    setModalOpen(true);
  };

  const handleSave = async (e: React.FormEvent) => {
    e.preventDefault();
    try {
      setSaving(true);
      if (editing) {
        await api.updateBudget(editing.id, {
          category,
          allocatedAmount,
          projectId: activeProjectId,
        });
        toast.success("Anggaran diperbarui");
      } else {
        await api.createBudget({
          category,
          allocatedAmount,
          projectId: activeProjectId,
        });
        toast.success("Kategori anggaran ditambahkan");
      }
      setModalOpen(false);
      await triggerRefresh();
    } catch (err) {
      toast.error("Gagal menyimpan anggaran", String(err));
    } finally {
      setSaving(false);
    }
  };

  return (
    <div className="space-y-4">
      <div className="flex justify-end">
        <button
          onClick={openCreate}
          className="inline-flex items-center gap-1.5 px-4 py-2 rounded-xl bg-navy-900 text-white text-xs font-semibold hover:bg-navy-800"
        >
          <Plus className="w-4 h-4" />
          Tambah Kategori Anggaran
        </button>
      </div>

      {cats.length === 0 ? (
        <EmptyState
          title="Belum Ada Alokasi Anggaran"
          description="Buat kategori pagu anggaran untuk memantau realisasi dan variansi belanja."
        />
      ) : (
        <div className="bg-white rounded-2xl border border-slate-200 overflow-hidden">
          <table className="w-full text-left border-collapse text-xs">
            <thead>
              <tr className="bg-slate-50 border-b border-slate-200 text-[11px] font-semibold text-slate-500 uppercase">
                <th className="py-3 px-4">Kategori</th>
                <th className="py-3 px-4 text-right">Pagu Anggaran</th>
                <th className="py-3 px-4 text-right">Realisasi</th>
                <th className="py-3 px-4 text-right">Sisa</th>
                <th className="py-3 px-4 w-44">Utilisasi</th>
                <th className="py-3 px-4 text-center">Status</th>
                <th className="py-3 px-4 text-right">Aksi</th>
              </tr>
            </thead>
            <tbody className="divide-y divide-slate-100">
              {cats.map((c) => {
                const pct = Math.min(100, Math.max(0, c.utilizationRate * 100));
                return (
                  <tr key={c.id} className="hover:bg-slate-50/70">
                    <td className="py-3 px-4 font-bold text-slate-900">{c.category}</td>
                    <td className="py-3 px-4 text-right tabular-nums">{formatRupiah(c.allocatedAmount)}</td>
                    <td className="py-3 px-4 text-right font-semibold tabular-nums">{formatRupiah(c.realizedAmount)}</td>
                    <td className={`py-3 px-4 text-right font-semibold tabular-nums ${c.remainingAmount < 0 ? "text-rose-600" : "text-emerald-700"}`}>
                      {formatRupiah(c.remainingAmount)}
                    </td>
                    <td className="py-3 px-4">
                      <div className="flex items-center gap-2">
                        <div className="flex-1 h-2 bg-slate-100 rounded-full overflow-hidden">
                          <div
                            className={`h-full ${
                              c.status === "OVER_BUDGET" || c.status === "CRITICAL"
                                ? "bg-rose-500"
                                : c.status === "ATTENTION"
                                ? "bg-amber-500"
                                : "bg-blue-600"
                            }`}
                            style={{ width: `${pct}%` }}
                          />
                        </div>
                        <span className="text-[11px] font-semibold tabular-nums w-11 text-right">
                          {formatPercent(c.utilizationRate * 100)}
                        </span>
                      </div>
                    </td>
                    <td className="py-3 px-4 text-center">
                      <Badge variant={statusVariant(c.status)}>{c.status}</Badge>
                    </td>
                    <td className="py-3 px-4 text-right">
                      <div className="inline-flex items-center gap-1">
                        <button
                          onClick={() => openEdit(c)}
                          className="p-1.5 rounded-lg text-slate-400 hover:text-blue-600 hover:bg-blue-50"
                        >
                          <Pencil className="w-3.5 h-3.5" />
                        </button>
                        <button
                          onClick={() => setDeleteTarget(c)}
                          className="p-1.5 rounded-lg text-slate-400 hover:text-rose-600 hover:bg-rose-50"
                        >
                          <Trash2 className="w-3.5 h-3.5" />
                        </button>
                      </div>
                    </td>
                  </tr>
                );
              })}
            </tbody>
          </table>
        </div>
      )}

      <Modal
        open={modalOpen}
        onClose={() => setModalOpen(false)}
        title={editing ? "Edit Kategori Anggaran" : "Tambah Kategori Anggaran"}
        maxWidth="max-w-md"
        footer={
          <>
            <button
              type="button"
              onClick={() => setModalOpen(false)}
              className="px-4 py-2 text-xs font-medium text-slate-700 bg-white border border-slate-300 rounded-lg"
            >
              Batal
            </button>
            <button
              type="submit"
              form="budget-form"
              disabled={saving}
              className="px-4 py-2 text-xs font-semibold text-white bg-blue-600 rounded-lg hover:bg-blue-700"
            >
              {saving ? "Menyimpan..." : "Simpan"}
            </button>
          </>
        }
      >
        <form id="budget-form" onSubmit={handleSave} className="space-y-4">
          <div>
            <label className="block text-xs font-semibold text-slate-700 mb-1">Nama Kategori *</label>
            <input
              required
              value={category}
              onChange={(e) => setCategory(e.target.value)}
              className="w-full px-3 py-2 text-xs border border-slate-300 rounded-lg"
            />
          </div>
          <CurrencyInput label="Pagu Anggaran" value={allocatedAmount} onChange={setAllocatedAmount} required />
        </form>
      </Modal>

      <ConfirmDialog
        open={!!deleteTarget}
        onClose={() => setDeleteTarget(null)}
        title="Hapus Kategori Anggaran?"
        description={`Kategori "${deleteTarget?.category}" akan dihapus.`}
        confirmLabel="Hapus"
        onConfirm={async () => {
          if (!deleteTarget) return;
          await api.deleteBudget(deleteTarget.id);
          toast.success("Kategori dihapus");
          await triggerRefresh();
        }}
      />
    </div>
  );
};
