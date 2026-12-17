import React, { useEffect, useState } from "react";
import { Plus, Trash2 } from "lucide-react";
import { useApp } from "../context/AppContext";
import { formatDate, formatRupiah } from "../lib/formatters";
import { api } from "../lib/tauri";
import type { IncomeRecord } from "../types";
import { ConfirmDialog } from "../components/ui/ConfirmDialog";
import { CopyableId } from "../components/ui/CopyableId";
import { CurrencyInput } from "../components/ui/CurrencyInput";
import { EmptyState } from "../components/ui/EmptyState";
import { Modal } from "../components/ui/Modal";

export const IncomePage: React.FC = () => {
  const { activeProjectId, refreshTick, triggerRefresh, toast } = useApp();
  const [list, setList] = useState<IncomeRecord[]>([]);
  const [modalOpen, setModalOpen] = useState(false);
  const [deleteTarget, setDeleteTarget] = useState<IncomeRecord | null>(null);

  const [incomeId, setIncomeId] = useState("");
  const [date, setDate] = useState(new Date().toISOString().slice(0, 10));
  const [contributor, setContributor] = useState("");
  const [sourceType, setSourceType] = useState("Hibah");
  const [amount, setAmount] = useState(0);
  const [paymentMethod, setPaymentMethod] = useState("Transfer Bank");
  const [recipient, setRecipient] = useState("Bendahara Proyek");
  const [saving, setSaving] = useState(false);

  useEffect(() => {
    api.listIncomes(activeProjectId).then(setList).catch(() => {});
  }, [activeProjectId, refreshTick]);

  const openCreate = () => {
    setIncomeId(`INC-${Date.now().toString().slice(-5)}`);
    setDate(new Date().toISOString().slice(0, 10));
    setContributor("");
    setSourceType("Hibah");
    setAmount(0);
    setModalOpen(true);
  };

  const handleSave = async (e: React.FormEvent) => {
    e.preventDefault();
    try {
      setSaving(true);
      await api.createIncome({
        incomeId,
        date,
        contributor,
        sourceType,
        amount,
        paymentMethod,
        recipient,
        projectId: activeProjectId,
      });
      toast.success("Kas masuk dicatat");
      setModalOpen(false);
      await triggerRefresh();
    } catch (err) {
      toast.error("Gagal mencatat kas masuk", String(err));
    } finally {
      setSaving(false);
    }
  };

  const total = list.reduce((s, i) => s + i.amount, 0);

  return (
    <div className="space-y-4">
      <div className="flex items-center justify-between">
        <div className="bg-white px-4 py-2 rounded-xl border border-slate-200 text-xs">
          <span className="text-slate-500">Total Kas Masuk: </span>
          <span className="font-bold text-emerald-700 tabular-nums">{formatRupiah(total)}</span>
        </div>
        <button
          onClick={openCreate}
          className="inline-flex items-center gap-1.5 px-4 py-2 rounded-xl bg-navy-900 text-white text-xs font-semibold hover:bg-navy-800"
        >
          <Plus className="w-4 h-4" />
          Catat Kas Masuk
        </button>
      </div>

      {list.length === 0 ? (
        <EmptyState
          title="Belum Ada Kas Masuk"
          description="Catat penerimaan dana termin, hibah, atau modal proyek."
        />
      ) : (
        <div className="bg-white rounded-2xl border border-slate-200 overflow-hidden">
          <table className="w-full text-left border-collapse text-xs">
            <thead>
              <tr className="bg-slate-50 border-b border-slate-200 text-[11px] font-semibold text-slate-500 uppercase">
                <th className="py-3 px-4">ID Pemasukan</th>
                <th className="py-3 px-4">Tanggal</th>
                <th className="py-3 px-4">Kontributor / Sumber</th>
                <th className="py-3 px-4">Jenis</th>
                <th className="py-3 px-4">Metode</th>
                <th className="py-3 px-4 text-right">Nominal</th>
                <th className="py-3 px-4 text-right">Aksi</th>
              </tr>
            </thead>
            <tbody className="divide-y divide-slate-100">
              {list.map((inc) => (
                <tr key={inc.id} className="hover:bg-slate-50/70">
                  <td className="py-3 px-4"><CopyableId value={inc.incomeId} /></td>
                  <td className="py-3 px-4 tabular-nums text-slate-600">{formatDate(inc.date)}</td>
                  <td className="py-3 px-4 font-medium text-slate-900">{inc.contributor}</td>
                  <td className="py-3 px-4 text-slate-500">{inc.sourceType}</td>
                  <td className="py-3 px-4 text-slate-500">{inc.paymentMethod}</td>
                  <td className="py-3 px-4 text-right font-bold text-emerald-700 tabular-nums">
                    {formatRupiah(inc.amount)}
                  </td>
                  <td className="py-3 px-4 text-right">
                    <button
                      onClick={() => setDeleteTarget(inc)}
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
        title="Catat Kas Masuk"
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
              form="inc-form"
              disabled={saving}
              className="px-4 py-2 text-xs font-semibold text-white bg-blue-600 rounded-lg hover:bg-blue-700"
            >
              {saving ? "Menyimpan..." : "Simpan"}
            </button>
          </>
        }
      >
        <form id="inc-form" onSubmit={handleSave} className="space-y-4">
          <div className="grid grid-cols-2 gap-3">
            <div>
              <label className="block text-xs font-semibold text-slate-700 mb-1">ID Pemasukan *</label>
              <input
                required
                value={incomeId}
                onChange={(e) => setIncomeId(e.target.value)}
                className="w-full px-3 py-2 text-xs border border-slate-300 rounded-lg font-mono"
              />
            </div>
            <div>
              <label className="block text-xs font-semibold text-slate-700 mb-1">Tanggal</label>
              <input
                type="date"
                value={date}
                onChange={(e) => setDate(e.target.value)}
                className="w-full px-3 py-2 text-xs border border-slate-300 rounded-lg"
              />
            </div>
          </div>
          <div className="grid grid-cols-2 gap-3">
            <div>
              <label className="block text-xs font-semibold text-slate-700 mb-1">Kontributor *</label>
              <input
                required
                value={contributor}
                onChange={(e) => setContributor(e.target.value)}
                className="w-full px-3 py-2 text-xs border border-slate-300 rounded-lg"
              />
            </div>
            <div>
              <label className="block text-xs font-semibold text-slate-700 mb-1">Jenis Sumber</label>
              <input
                value={sourceType}
                onChange={(e) => setSourceType(e.target.value)}
                className="w-full px-3 py-2 text-xs border border-slate-300 rounded-lg"
              />
            </div>
          </div>
          <CurrencyInput label="Nominal" value={amount} onChange={setAmount} required />
          <div className="grid grid-cols-2 gap-3">
            <div>
              <label className="block text-xs font-semibold text-slate-700 mb-1">Metode</label>
              <input
                value={paymentMethod}
                onChange={(e) => setPaymentMethod(e.target.value)}
                className="w-full px-3 py-2 text-xs border border-slate-300 rounded-lg"
              />
            </div>
            <div>
              <label className="block text-xs font-semibold text-slate-700 mb-1">Penerima</label>
              <input
                value={recipient}
                onChange={(e) => setRecipient(e.target.value)}
                className="w-full px-3 py-2 text-xs border border-slate-300 rounded-lg"
              />
            </div>
          </div>
        </form>
      </Modal>

      <ConfirmDialog
        open={!!deleteTarget}
        onClose={() => setDeleteTarget(null)}
        title="Hapus Kas Masuk?"
        description={`Pemasukan ${deleteTarget?.incomeId} akan dihapus.`}
        confirmLabel="Hapus"
        onConfirm={async () => {
          if (!deleteTarget) return;
          await api.deleteIncome(deleteTarget.id);
          toast.success("Kas masuk dihapus");
          await triggerRefresh();
        }}
      />
    </div>
  );
};
