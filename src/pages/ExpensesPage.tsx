import React, { useEffect, useState } from "react";
import { Plus, Trash2 } from "lucide-react";
import { useApp } from "../context/AppContext";
import { formatDate, formatRupiah } from "../lib/formatters";
import { api } from "../lib/tauri";
import type { DirectExpense } from "../types";
import { Badge, statusVariant } from "../components/ui/Badge";
import { ConfirmDialog } from "../components/ui/ConfirmDialog";
import { CopyableId } from "../components/ui/CopyableId";
import { CurrencyInput } from "../components/ui/CurrencyInput";
import { EmptyState } from "../components/ui/EmptyState";
import { Modal } from "../components/ui/Modal";

export const ExpensesPage: React.FC = () => {
  const { activeProjectId, refreshTick, triggerRefresh, toast } = useApp();
  const [list, setList] = useState<DirectExpense[]>([]);
  const [modalOpen, setModalOpen] = useState(false);
  const [deleteTarget, setDeleteTarget] = useState<DirectExpense | null>(null);

  const [expenseNumber, setExpenseNumber] = useState("");
  const [expenseDate, setExpenseDate] = useState(new Date().toISOString().slice(0, 10));
  const [title, setTitle] = useState("");
  const [category, setCategory] = useState("Operasional");
  const [amount, setAmount] = useState(0);
  const [payee, setPayee] = useState("");
  const [notes, setNotes] = useState("");
  const [saving, setSaving] = useState(false);

  useEffect(() => {
    api.listExpenses(activeProjectId).then(setList).catch(() => {});
  }, [activeProjectId, refreshTick]);

  const openCreate = () => {
    setExpenseNumber(`EXP-${Date.now().toString().slice(-5)}`);
    setExpenseDate(new Date().toISOString().slice(0, 10));
    setTitle("");
    setCategory("Operasional");
    setAmount(0);
    setPayee("");
    setNotes("");
    setModalOpen(true);
  };

  const handleSave = async (e: React.FormEvent) => {
    e.preventDefault();
    try {
      setSaving(true);
      await api.createExpense({
        expenseNumber,
        expenseDate,
        title,
        category,
        amount,
        payee: payee || null,
        notes: notes || null,
        projectId: activeProjectId,
      });
      toast.success("Pengeluaran dicatat");
      setModalOpen(false);
      await triggerRefresh();
    } catch (err) {
      toast.error("Gagal mencatat pengeluaran", String(err));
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
          Catat Pengeluaran Non-PO
        </button>
      </div>

      {list.length === 0 ? (
        <EmptyState
          title="Belum Ada Pengeluaran Langsung"
          description="Catat biaya operasional, transportasi, konsumsi, atau jasa tanpa Purchase Order."
        />
      ) : (
        <div className="bg-white rounded-2xl border border-slate-200 overflow-hidden">
          <table className="w-full text-left border-collapse text-xs">
            <thead>
              <tr className="bg-slate-50 border-b border-slate-200 text-[11px] font-semibold text-slate-500 uppercase">
                <th className="py-3 px-4">No. Pengeluaran</th>
                <th className="py-3 px-4">Tanggal</th>
                <th className="py-3 px-4">Judul / Deskripsi</th>
                <th className="py-3 px-4">Kategori</th>
                <th className="py-3 px-4 text-right">Nominal</th>
                <th className="py-3 px-4 text-right">Sisa Bayar</th>
                <th className="py-3 px-4 text-center">Status</th>
                <th className="py-3 px-4 text-right">Aksi</th>
              </tr>
            </thead>
            <tbody className="divide-y divide-slate-100">
              {list.map((ex) => (
                <tr key={ex.id} className="hover:bg-slate-50/70">
                  <td className="py-3 px-4"><CopyableId value={ex.expenseNumber} /></td>
                  <td className="py-3 px-4 tabular-nums text-slate-600">{formatDate(ex.expenseDate)}</td>
                  <td className="py-3 px-4 font-medium text-slate-900">{ex.title}</td>
                  <td className="py-3 px-4 text-slate-500">{ex.category}</td>
                  <td className="py-3 px-4 text-right font-bold tabular-nums">{formatRupiah(ex.amount)}</td>
                  <td className="py-3 px-4 text-right font-semibold text-rose-600 tabular-nums">
                    {formatRupiah(ex.remainingPayment)}
                  </td>
                  <td className="py-3 px-4 text-center">
                    <Badge variant={statusVariant(ex.paymentStatus)}>{ex.paymentStatus}</Badge>
                  </td>
                  <td className="py-3 px-4 text-right">
                    <button
                      onClick={() => setDeleteTarget(ex)}
                      className="p-1.5 rounded-lg text-slate-400 hover:text-rose-600 hover:bg-rose-50"
                    >
                      <Trash2 className="w-3.5 h-3.5" />
                    </button>
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      )}

      <Modal
        open={modalOpen}
        onClose={() => setModalOpen(false)}
        title="Catat Pengeluaran Langsung (Non-PO)"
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
              form="exp-form"
              disabled={saving}
              className="px-4 py-2 text-xs font-semibold text-white bg-blue-600 rounded-lg hover:bg-blue-700"
            >
              {saving ? "Menyimpan..." : "Simpan"}
            </button>
          </>
        }
      >
        <form id="exp-form" onSubmit={handleSave} className="space-y-4">
          <div className="grid grid-cols-2 gap-3">
            <div>
              <label className="block text-xs font-semibold text-slate-700 mb-1">Nomor *</label>
              <input
                required
                value={expenseNumber}
                onChange={(e) => setExpenseNumber(e.target.value)}
                className="w-full px-3 py-2 text-xs border border-slate-300 rounded-lg font-mono"
              />
            </div>
            <div>
              <label className="block text-xs font-semibold text-slate-700 mb-1">Tanggal</label>
              <input
                type="date"
                value={expenseDate}
                onChange={(e) => setExpenseDate(e.target.value)}
                className="w-full px-3 py-2 text-xs border border-slate-300 rounded-lg"
              />
            </div>
          </div>
          <div>
            <label className="block text-xs font-semibold text-slate-700 mb-1">Judul / Deskripsi *</label>
            <input
              required
              value={title}
              onChange={(e) => setTitle(e.target.value)}
              className="w-full px-3 py-2 text-xs border border-slate-300 rounded-lg"
            />
          </div>
          <div className="grid grid-cols-2 gap-3">
            <div>
              <label className="block text-xs font-semibold text-slate-700 mb-1">Kategori *</label>
              <input
                required
                value={category}
                onChange={(e) => setCategory(e.target.value)}
                className="w-full px-3 py-2 text-xs border border-slate-300 rounded-lg"
              />
            </div>
            <div>
              <label className="block text-xs font-semibold text-slate-700 mb-1">Penerima / Vendor</label>
              <input
                value={payee}
                onChange={(e) => setPayee(e.target.value)}
                className="w-full px-3 py-2 text-xs border border-slate-300 rounded-lg"
              />
            </div>
          </div>
          <CurrencyInput label="Nominal" value={amount} onChange={setAmount} required />
        </form>
      </Modal>

      <ConfirmDialog
        open={!!deleteTarget}
        onClose={() => setDeleteTarget(null)}
        title="Hapus Pengeluaran?"
        description={`Pengeluaran ${deleteTarget?.expenseNumber} akan dihapus.`}
        confirmLabel="Hapus"
        onConfirm={async () => {
          if (!deleteTarget) return;
          await api.deleteExpense(deleteTarget.id);
          toast.success("Pengeluaran dihapus");
          await triggerRefresh();
        }}
      />
    </div>
  );
};
