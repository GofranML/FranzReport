import React, { useEffect, useState } from "react";
import { Ban, Plus } from "lucide-react";
import { useApp } from "../context/AppContext";
import { formatDate, formatRupiah } from "../lib/formatters";
import { api } from "../lib/tauri";
import type { DirectExpense, Payment, PurchaseOrder } from "../types";
import { Badge, statusVariant } from "../components/ui/Badge";
import { ConfirmDialog } from "../components/ui/ConfirmDialog";
import { CopyableId } from "../components/ui/CopyableId";
import { CurrencyInput } from "../components/ui/CurrencyInput";
import { EmptyState } from "../components/ui/EmptyState";
import { Modal } from "../components/ui/Modal";

export const PaymentsPage: React.FC = () => {
  const { activeProjectId, refreshTick, triggerRefresh, toast } = useApp();
  const [payments, setPayments] = useState<Payment[]>([]);
  const [statusFilter, setStatusFilter] = useState("ALL");
  const [modalOpen, setModalOpen] = useState(false);
  const [cancelTarget, setCancelTarget] = useState<Payment | null>(null);

  const [unpaidPOs, setUnpaidPOs] = useState<PurchaseOrder[]>([]);
  const [unpaidExps, setUnpaidExps] = useState<DirectExpense[]>([]);
  const [targetType, setTargetType] = useState<"PO" | "EXP">("PO");
  const [targetId, setTargetId] = useState("");
  const [paymentNumber, setPaymentNumber] = useState("");
  const [paymentDate, setPaymentDate] = useState(new Date().toISOString().slice(0, 10));
  const [amount, setAmount] = useState(0);
  const [paymentMethod, setPaymentMethod] = useState("Transfer Bank");
  const [referenceNumber, setReferenceNumber] = useState("");
  const [paidBy, setPaidBy] = useState("");
  const [saving, setSaving] = useState(false);

  useEffect(() => {
    api.listPayments(activeProjectId, statusFilter).then(setPayments).catch(() => {});
  }, [activeProjectId, refreshTick, statusFilter]);

  const openRecord = async () => {
    const [pos, exps] = await Promise.all([
      api.listPurchases({ projectId: activeProjectId }),
      api.listExpenses(activeProjectId),
    ]);
    const uPO = pos.filter((p) => p.remainingPayment > 0 && p.purchaseStatus !== "CANCELLED");
    const uExp = exps.filter((e) => e.remainingPayment > 0);
    setUnpaidPOs(uPO);
    setUnpaidExps(uExp);
    setPaymentNumber(`PAY-${Date.now().toString().slice(-5)}`);
    setPaymentDate(new Date().toISOString().slice(0, 10));
    if (uPO.length > 0) {
      setTargetType("PO");
      setTargetId(uPO[0].id);
      setAmount(uPO[0].remainingPayment);
    } else if (uExp.length > 0) {
      setTargetType("EXP");
      setTargetId(uExp[0].id);
      setAmount(uExp[0].remainingPayment);
    } else {
      setTargetId("");
      setAmount(0);
    }
    setModalOpen(true);
  };

  const selectedRemaining =
    targetType === "PO"
      ? unpaidPOs.find((p) => p.id === targetId)?.remainingPayment ?? 0
      : unpaidExps.find((e) => e.id === targetId)?.remainingPayment ?? 0;

  const handleRecord = async (e: React.FormEvent) => {
    e.preventDefault();
    try {
      setSaving(true);
      await api.recordPayment({
        paymentNumber,
        amount,
        paymentDate,
        paymentMethod,
        referenceNumber: referenceNumber || null,
        paidBy: paidBy || null,
        purchaseOrderId: targetType === "PO" ? targetId : null,
        directExpenseId: targetType === "EXP" ? targetId : null,
      });
      toast.success("Pembayaran berhasil dicatat");
      setModalOpen(false);
      await triggerRefresh();
    } catch (err) {
      toast.error("Gagal mencatat pembayaran", String(err));
    } finally {
      setSaving(false);
    }
  };

  return (
    <div className="space-y-4">
      <div className="flex items-center justify-between">
        <div className="flex items-center gap-1.5 bg-white p-1 rounded-xl border border-slate-200">
          {["ALL", "ACTIVE", "CANCELLED"].map((st) => (
            <button
              key={st}
              onClick={() => setStatusFilter(st)}
              className={`px-3 py-1.5 rounded-lg text-xs font-semibold transition-colors ${
                statusFilter === st ? "bg-navy-900 text-white" : "text-slate-600 hover:bg-slate-100"
              }`}
            >
              {st === "ALL" ? "Semua" : st}
            </button>
          ))}
        </div>
        <button
          onClick={openRecord}
          className="inline-flex items-center gap-1.5 px-4 py-2 rounded-xl bg-navy-900 text-white text-xs font-semibold hover:bg-navy-800"
        >
          <Plus className="w-4 h-4" />
          Catat Pembayaran
        </button>
      </div>

      {payments.length === 0 ? (
        <EmptyState
          title="Belum Ada Pembayaran"
          description="Catat pembayaran untuk Purchase Order atau Pengeluaran Langsung."
        />
      ) : (
        <div className="bg-white rounded-2xl border border-slate-200 overflow-hidden">
          <table className="w-full text-left border-collapse text-xs">
            <thead>
              <tr className="bg-slate-50 border-b border-slate-200 text-[11px] font-semibold text-slate-500 uppercase">
                <th className="py-3 px-4">No. Bayar</th>
                <th className="py-3 px-4">Tanggal</th>
                <th className="py-3 px-4">Referensi Tagihan</th>
                <th className="py-3 px-4">Metode</th>
                <th className="py-3 px-4 text-right">Nominal</th>
                <th className="py-3 px-4 text-center">Status</th>
                <th className="py-3 px-4 text-right">Aksi</th>
              </tr>
            </thead>
            <tbody className="divide-y divide-slate-100">
              {payments.map((p) => (
                <tr key={p.id} className="hover:bg-slate-50/70">
                  <td className="py-3 px-4"><CopyableId value={p.paymentNumber} /></td>
                  <td className="py-3 px-4 tabular-nums text-slate-600">{formatDate(p.paymentDate)}</td>
                  <td className="py-3 px-4 font-medium text-slate-800">{p.targetLabel || "-"}</td>
                  <td className="py-3 px-4 text-slate-500">{p.paymentMethod || "-"}</td>
                  <td className="py-3 px-4 text-right font-bold tabular-nums">{formatRupiah(p.amount)}</td>
                  <td className="py-3 px-4 text-center">
                    <Badge variant={statusVariant(p.status)}>{p.status}</Badge>
                  </td>
                  <td className="py-3 px-4 text-right">
                    {p.status === "ACTIVE" && (
                      <button
                        onClick={() => setCancelTarget(p)}
                        className="p-1.5 rounded-lg text-slate-400 hover:text-rose-600 hover:bg-rose-50"
                        title="Batalkan Pembayaran"
                      >
                        <Ban className="w-3.5 h-3.5" />
                      </button>
                    )}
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
        title="Catat Pembayaran"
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
              form="pay-form"
              disabled={saving || !targetId}
              className="px-4 py-2 text-xs font-semibold text-white bg-blue-600 rounded-lg hover:bg-blue-700 disabled:opacity-50"
            >
              {saving ? "Menyimpan..." : "Simpan Pembayaran"}
            </button>
          </>
        }
      >
        <form id="pay-form" onSubmit={handleRecord} className="space-y-4">
          <div className="grid grid-cols-2 gap-3">
            <div>
              <label className="block text-xs font-semibold text-slate-700 mb-1">Jenis Tagihan</label>
              <select
                value={targetType}
                onChange={(e) => {
                  const t = e.target.value as "PO" | "EXP";
                  setTargetType(t);
                  if (t === "PO" && unpaidPOs[0]) {
                    setTargetId(unpaidPOs[0].id);
                    setAmount(unpaidPOs[0].remainingPayment);
                  } else if (t === "EXP" && unpaidExps[0]) {
                    setTargetId(unpaidExps[0].id);
                    setAmount(unpaidExps[0].remainingPayment);
                  } else {
                    setTargetId("");
                  }
                }}
                className="w-full px-3 py-2 text-xs border border-slate-300 rounded-lg bg-white"
              >
                <option value="PO">Purchase Order ({unpaidPOs.length})</option>
                <option value="EXP">Direct Expense ({unpaidExps.length})</option>
              </select>
            </div>
            <div>
              <label className="block text-xs font-semibold text-slate-700 mb-1">Pilih Tagihan *</label>
              <select
                required
                value={targetId}
                onChange={(e) => {
                  setTargetId(e.target.value);
                  const rem =
                    targetType === "PO"
                      ? unpaidPOs.find((p) => p.id === e.target.value)?.remainingPayment ?? 0
                      : unpaidExps.find((x) => x.id === e.target.value)?.remainingPayment ?? 0;
                  setAmount(rem);
                }}
                className="w-full px-3 py-2 text-xs border border-slate-300 rounded-lg bg-white"
              >
                {targetType === "PO"
                  ? unpaidPOs.map((p) => (
                      <option key={p.id} value={p.id}>
                        {p.transactionId} (Sisa {formatRupiah(p.remainingPayment)})
                      </option>
                    ))
                  : unpaidExps.map((x) => (
                      <option key={x.id} value={x.id}>
                        {x.expenseNumber} - {x.title} (Sisa {formatRupiah(x.remainingPayment)})
                      </option>
                    ))}
              </select>
            </div>
          </div>

          <div className="grid grid-cols-2 gap-3">
            <div>
              <label className="block text-xs font-semibold text-slate-700 mb-1">No. Pembayaran *</label>
              <input
                required
                value={paymentNumber}
                onChange={(e) => setPaymentNumber(e.target.value)}
                className="w-full px-3 py-2 text-xs border border-slate-300 rounded-lg font-mono"
              />
            </div>
            <div>
              <label className="block text-xs font-semibold text-slate-700 mb-1">Tanggal</label>
              <input
                type="date"
                value={paymentDate}
                onChange={(e) => setPaymentDate(e.target.value)}
                className="w-full px-3 py-2 text-xs border border-slate-300 rounded-lg"
              />
            </div>
          </div>

          <CurrencyInput
            label="Nominal Pembayaran"
            value={amount}
            onChange={setAmount}
            required
            quickFillLabel={selectedRemaining > 0 ? `Lunasi Penuh (${formatRupiah(selectedRemaining)})` : undefined}
            quickFillValue={selectedRemaining}
          />

          <div className="grid grid-cols-3 gap-3">
            <div>
              <label className="block text-xs font-semibold text-slate-700 mb-1">Metode</label>
              <input
                value={paymentMethod}
                onChange={(e) => setPaymentMethod(e.target.value)}
                className="w-full px-3 py-2 text-xs border border-slate-300 rounded-lg"
              />
            </div>
            <div>
              <label className="block text-xs font-semibold text-slate-700 mb-1">No. Referensi</label>
              <input
                value={referenceNumber}
                onChange={(e) => setReferenceNumber(e.target.value)}
                className="w-full px-3 py-2 text-xs border border-slate-300 rounded-lg"
              />
            </div>
            <div>
              <label className="block text-xs font-semibold text-slate-700 mb-1">Dibayar Oleh</label>
              <input
                value={paidBy}
                onChange={(e) => setPaidBy(e.target.value)}
                className="w-full px-3 py-2 text-xs border border-slate-300 rounded-lg"
              />
            </div>
          </div>
        </form>
      </Modal>

      <ConfirmDialog
        open={!!cancelTarget}
        onClose={() => setCancelTarget(null)}
        title="Batalkan Pembayaran?"
        description={`Pembayaran ${cancelTarget?.paymentNumber} (${formatRupiah(cancelTarget?.amount)}) akan dibatalkan tanpa menghapus riwayat audit.`}
        confirmLabel="Batalkan Pembayaran"
        requireReason
        reasonPlaceholder="Contoh: Salah input nominal atau transfer gagal..."
        onConfirm={async (reason) => {
          if (!cancelTarget || !reason) return;
          await api.cancelPayment(cancelTarget.id, reason);
          toast.success("Pembayaran dibatalkan");
          await triggerRefresh();
        }}
      />
    </div>
  );
};
