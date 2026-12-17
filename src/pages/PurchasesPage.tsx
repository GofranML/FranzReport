import React, { useEffect, useState } from "react";
import { ChevronDown, ChevronRight, Plus, Search, Trash2 } from "lucide-react";
import { useApp } from "../context/AppContext";
import { formatDate, formatRupiah } from "../lib/formatters";
import { api } from "../lib/tauri";
import type { PurchaseOrder } from "../types";
import { Badge, statusVariant } from "../components/ui/Badge";
import { ConfirmDialog } from "../components/ui/ConfirmDialog";
import { CopyableId } from "../components/ui/CopyableId";
import { CurrencyInput } from "../components/ui/CurrencyInput";
import { EmptyState } from "../components/ui/EmptyState";
import { Modal } from "../components/ui/Modal";

interface ItemDraft {
  productName: string;
  category: string;
  quantity: number;
  unitPrice: number;
}

export const PurchasesPage: React.FC = () => {
  const { activeProjectId, refreshTick, triggerRefresh, toast } = useApp();
  const [orders, setOrders] = useState<PurchaseOrder[]>([]);
  const [search, setSearch] = useState("");
  const [payFilter, setPayFilter] = useState("ALL");
  const [expandedId, setExpandedId] = useState<string | null>(null);
  const [modalOpen, setModalOpen] = useState(false);
  const [deleteTarget, setDeleteTarget] = useState<PurchaseOrder | null>(null);

  // Form state
  const [transactionId, setTransactionId] = useState("");
  const [orderDate, setOrderDate] = useState(new Date().toISOString().slice(0, 10));
  const [purchaserName, setPurchaserName] = useState("");
  const [marketplace, setMarketplace] = useState("Tokopedia");
  const [sellerStoreName, setSellerStoreName] = useState("");
  const [shippingCost, setShippingCost] = useState(0);
  const [shippingDiscount, setShippingDiscount] = useState(0);
  const [voucherDiscount, setVoucherDiscount] = useState(0);
  const [storeVoucher, setStoreVoucher] = useState(0);
  const [serviceFee, setServiceFee] = useState(0);
  const [items, setItems] = useState<ItemDraft[]>([
    { productName: "", category: "Komponen", quantity: 1, unitPrice: 0 },
  ]);
  const [preview, setPreview] = useState<[number, number, number[]]>([0, 0, [0]]);
  const [saving, setSaving] = useState(false);

  const loadOrders = () => {
    api
      .listPurchases({
        projectId: activeProjectId,
        search,
        paymentStatus: payFilter,
      })
      .then(setOrders)
      .catch((err) => toast.error("Gagal memuat PO", String(err)));
  };

  useEffect(() => {
    loadOrders();
  }, [activeProjectId, refreshTick, search, payFilter]);

  useEffect(() => {
    if (!modalOpen) return;
    api
      .previewAllocation({
        items,
        shippingCost,
        shippingDiscount,
        voucherDiscount,
        storeVoucher,
        serviceFee,
      })
      .then(setPreview)
      .catch(() => {});
  }, [modalOpen, items, shippingCost, shippingDiscount, voucherDiscount, storeVoucher, serviceFee]);

  const openCreate = () => {
    setTransactionId(`PO-${Date.now().toString().slice(-5)}`);
    setOrderDate(new Date().toISOString().slice(0, 10));
    setPurchaserName("");
    setMarketplace("Tokopedia");
    setSellerStoreName("");
    setShippingCost(0);
    setShippingDiscount(0);
    setVoucherDiscount(0);
    setStoreVoucher(0);
    setServiceFee(0);
    setItems([{ productName: "", category: "Komponen", quantity: 1, unitPrice: 0 }]);
    setModalOpen(true);
  };

  const handleCreate = async (e: React.FormEvent) => {
    e.preventDefault();
    try {
      setSaving(true);
      await api.createPurchase({
        transactionId,
        orderDate,
        purchaserName: purchaserName || null,
        marketplace: marketplace || null,
        sellerStoreName: sellerStoreName || null,
        shippingCost,
        shippingDiscount,
        voucherDiscount,
        storeVoucher,
        serviceFee,
        projectId: activeProjectId,
        items,
      });
      toast.success("Purchase Order berhasil dibuat", "Alokasi Hare-Niemeyer Rp 0 selisih.");
      setModalOpen(false);
      await triggerRefresh();
    } catch (err) {
      toast.error("Gagal membuat PO", String(err));
    } finally {
      setSaving(false);
    }
  };

  return (
    <div className="space-y-4">
      {/* Toolbar */}
      <div className="flex flex-wrap items-center justify-between gap-3">
        <div className="flex items-center gap-2.5 flex-1 min-w-[240px]">
          <div className="relative flex-1 max-w-sm">
            <Search className="w-4 h-4 text-slate-400 absolute left-3 top-1/2 -translate-y-1/2" />
            <input
              type="text"
              value={search}
              onChange={(e) => setSearch(e.target.value)}
              placeholder="Cari No. PO, toko, atau nama barang..."
              className="w-full pl-9 pr-3 py-2 text-xs bg-white border border-slate-200 rounded-xl focus:outline-none focus:ring-2 focus:ring-blue-500"
            />
          </div>
          <select
            value={payFilter}
            onChange={(e) => setPayFilter(e.target.value)}
            className="px-3 py-2 text-xs bg-white border border-slate-200 rounded-xl"
          >
            <option value="ALL">Semua Status Bayar</option>
            <option value="UNPAID">UNPAID</option>
            <option value="PARTIAL">PARTIAL</option>
            <option value="PAID">PAID</option>
          </select>
        </div>
        <button
          onClick={openCreate}
          className="inline-flex items-center gap-1.5 px-4 py-2 rounded-xl bg-navy-900 text-white text-xs font-semibold hover:bg-navy-800"
        >
          <Plus className="w-4 h-4" />
          Buat Purchase Order
        </button>
      </div>

      {/* Table */}
      {orders.length === 0 ? (
        <EmptyState
          title="Belum Ada Purchase Order"
          description="Catat pesanan barang Anda dengan dukungan multi-item dan alokasi ongkir/diskon otomatis."
        />
      ) : (
        <div className="bg-white rounded-2xl border border-slate-200 overflow-hidden">
          <table className="w-full text-left border-collapse">
            <thead>
              <tr className="bg-slate-50 border-b border-slate-200 text-[11px] font-semibold text-slate-500 uppercase">
                <th className="py-3 px-4 w-8"></th>
                <th className="py-3 px-4">No. PO</th>
                <th className="py-3 px-4">Tanggal</th>
                <th className="py-3 px-4">Platform / Toko</th>
                <th className="py-3 px-4 text-right">Total Tagihan</th>
                <th className="py-3 px-4 text-right">Sisa Bayar</th>
                <th className="py-3 px-4 text-center">Status</th>
                <th className="py-3 px-4 text-right">Aksi</th>
              </tr>
            </thead>
            <tbody className="divide-y divide-slate-100 text-xs">
              {orders.map((po) => {
                const isExp = expandedId === po.id;
                return (
                  <React.Fragment key={po.id}>
                    <tr
                      onClick={() => setExpandedId(isExp ? null : po.id)}
                      className="hover:bg-slate-50/80 cursor-pointer transition-colors"
                    >
                      <td className="py-3 px-4 text-slate-400">
                        {isExp ? <ChevronDown className="w-4 h-4" /> : <ChevronRight className="w-4 h-4" />}
                      </td>
                      <td className="py-3 px-4">
                        <CopyableId value={po.transactionId} />
                      </td>
                      <td className="py-3 px-4 text-slate-600 tabular-nums">{formatDate(po.orderDate)}</td>
                      <td className="py-3 px-4">
                        <div className="font-medium text-slate-800">{po.marketplace || "-"}</div>
                        <div className="text-[11px] text-slate-400">{po.sellerStoreName || "-"}</div>
                      </td>
                      <td className="py-3 px-4 text-right font-bold text-slate-900 tabular-nums">
                        {formatRupiah(po.orderTotal)}
                      </td>
                      <td className="py-3 px-4 text-right font-semibold text-rose-600 tabular-nums">
                        {formatRupiah(po.remainingPayment)}
                      </td>
                      <td className="py-3 px-4 text-center">
                        <Badge variant={statusVariant(po.paymentStatus)}>{po.paymentStatus}</Badge>
                      </td>
                      <td className="py-3 px-4 text-right" onClick={(e) => e.stopPropagation()}>
                        <button
                          onClick={() => setDeleteTarget(po)}
                          className="p-1.5 rounded-lg text-slate-400 hover:text-rose-600 hover:bg-rose-50"
                          title="Hapus PO"
                        >
                          <Trash2 className="w-3.5 h-3.5" />
                        </button>
                      </td>
                    </tr>
                    {isExp && (
                      <tr className="bg-slate-50/70">
                        <td colSpan={8} className="p-4">
                          <div className="text-[11px] font-semibold text-slate-500 uppercase mb-2">
                            Rincian Item & Alokasi Hare-Niemeyer ({po.items.length} item)
                          </div>
                          <div className="bg-white rounded-xl border border-slate-200 overflow-hidden">
                            <table className="w-full text-xs">
                              <thead className="bg-slate-50 text-[10px] text-slate-500 uppercase">
                                <tr>
                                  <th className="py-2 px-3 text-left">Produk</th>
                                  <th className="py-2 px-3 text-left">Kategori</th>
                                  <th className="py-2 px-3 text-right">Qty</th>
                                  <th className="py-2 px-3 text-right">Harga Satuan</th>
                                  <th className="py-2 px-3 text-right">Subtotal</th>
                                  <th className="py-2 px-3 text-right">Alokasi Final</th>
                                </tr>
                              </thead>
                              <tbody className="divide-y divide-slate-100">
                                {po.items.map((it) => (
                                  <tr key={it.id}>
                                    <td className="py-2 px-3 font-medium text-slate-800">{it.productName}</td>
                                    <td className="py-2 px-3 text-slate-500">{it.category}</td>
                                    <td className="py-2 px-3 text-right tabular-nums">{it.quantity}</td>
                                    <td className="py-2 px-3 text-right tabular-nums">{formatRupiah(it.unitPrice)}</td>
                                    <td className="py-2 px-3 text-right tabular-nums">{formatRupiah(it.subtotal)}</td>
                                    <td className="py-2 px-3 text-right font-bold text-blue-700 tabular-nums">
                                      {formatRupiah(it.allocatedTotal)}
                                    </td>
                                  </tr>
                                ))}
                              </tbody>
                            </table>
                          </div>
                        </td>
                      </tr>
                    )}
                  </React.Fragment>
                );
              })}
            </tbody>
          </table>
        </div>
      )}

      {/* Create PO Modal */}
      <Modal
        open={modalOpen}
        onClose={() => setModalOpen(false)}
        title="Buat Purchase Order Baru"
        subtitle="Ongkir & diskon otomatis dialokasikan proporsional (Hare-Niemeyer) ke setiap item."
        maxWidth="max-w-3xl"
        footer={
          <>
            <div className="mr-auto text-xs">
              <span className="text-slate-500">Total Tagihan: </span>
              <span className="font-bold text-slate-900 tabular-nums">{formatRupiah(preview[1])}</span>
            </div>
            <button
              type="button"
              onClick={() => setModalOpen(false)}
              className="px-4 py-2 text-xs font-medium text-slate-700 bg-white border border-slate-300 rounded-lg"
            >
              Batal
            </button>
            <button
              type="submit"
              form="po-form"
              disabled={saving}
              className="px-4 py-2 text-xs font-semibold text-white bg-blue-600 rounded-lg hover:bg-blue-700 disabled:opacity-50"
            >
              {saving ? "Menyimpan..." : "Simpan Purchase Order"}
            </button>
          </>
        }
      >
        <form id="po-form" onSubmit={handleCreate} className="space-y-4">
          <div className="grid grid-cols-1 sm:grid-cols-3 gap-3">
            <div>
              <label className="block text-xs font-semibold text-slate-700 mb-1">No. PO *</label>
              <input
                required
                value={transactionId}
                onChange={(e) => setTransactionId(e.target.value)}
                className="w-full px-3 py-2 text-xs border border-slate-300 rounded-lg font-mono"
              />
            </div>
            <div>
              <label className="block text-xs font-semibold text-slate-700 mb-1">Tanggal Order</label>
              <input
                type="date"
                value={orderDate}
                onChange={(e) => setOrderDate(e.target.value)}
                className="w-full px-3 py-2 text-xs border border-slate-300 rounded-lg"
              />
            </div>
            <div>
              <label className="block text-xs font-semibold text-slate-700 mb-1">Marketplace</label>
              <input
                value={marketplace}
                onChange={(e) => setMarketplace(e.target.value)}
                className="w-full px-3 py-2 text-xs border border-slate-300 rounded-lg"
              />
            </div>
          </div>

          <div className="grid grid-cols-1 sm:grid-cols-2 gap-3">
            <div>
              <label className="block text-xs font-semibold text-slate-700 mb-1">Nama Pembeli</label>
              <input
                value={purchaserName}
                onChange={(e) => setPurchaserName(e.target.value)}
                className="w-full px-3 py-2 text-xs border border-slate-300 rounded-lg"
              />
            </div>
            <div>
              <label className="block text-xs font-semibold text-slate-700 mb-1">Nama Toko / Vendor</label>
              <input
                value={sellerStoreName}
                onChange={(e) => setSellerStoreName(e.target.value)}
                className="w-full px-3 py-2 text-xs border border-slate-300 rounded-lg"
              />
            </div>
          </div>

          {/* Items */}
          <div className="border border-slate-200 rounded-xl p-3 bg-slate-50/50 space-y-2.5">
            <div className="flex items-center justify-between">
              <span className="text-xs font-bold text-slate-800">Daftar Barang ({items.length})</span>
              <button
                type="button"
                onClick={() =>
                  setItems([...items, { productName: "", category: "Komponen", quantity: 1, unitPrice: 0 }])
                }
                className="text-xs font-semibold text-blue-600 hover:underline"
              >
                + Tambah Item
              </button>
            </div>
            {items.map((it, idx) => (
              <div key={idx} className="grid grid-cols-12 gap-2 items-end bg-white p-2.5 rounded-lg border border-slate-200">
                <div className="col-span-4">
                  <label className="block text-[10px] font-semibold text-slate-500 mb-1">Nama Barang *</label>
                  <input
                    required
                    value={it.productName}
                    onChange={(e) => {
                      const next = [...items];
                      next[idx].productName = e.target.value;
                      setItems(next);
                    }}
                    className="w-full px-2.5 py-1.5 text-xs border border-slate-300 rounded-md"
                  />
                </div>
                <div className="col-span-3">
                  <label className="block text-[10px] font-semibold text-slate-500 mb-1">Kategori *</label>
                  <input
                    required
                    value={it.category}
                    onChange={(e) => {
                      const next = [...items];
                      next[idx].category = e.target.value;
                      setItems(next);
                    }}
                    className="w-full px-2.5 py-1.5 text-xs border border-slate-300 rounded-md"
                  />
                </div>
                <div className="col-span-1">
                  <label className="block text-[10px] font-semibold text-slate-500 mb-1">Qty</label>
                  <input
                    type="number"
                    min={1}
                    value={it.quantity}
                    onChange={(e) => {
                      const next = [...items];
                      next[idx].quantity = Math.max(1, parseInt(e.target.value, 10) || 1);
                      setItems(next);
                    }}
                    className="w-full px-2 py-1.5 text-xs border border-slate-300 rounded-md tabular-nums"
                  />
                </div>
                <div className="col-span-3">
                  <CurrencyInput
                    label="Harga Satuan"
                    value={it.unitPrice}
                    onChange={(v) => {
                      const next = [...items];
                      next[idx].unitPrice = v;
                      setItems(next);
                    }}
                  />
                </div>
                <div className="col-span-1 text-right">
                  {items.length > 1 && (
                    <button
                      type="button"
                      onClick={() => setItems(items.filter((_, i) => i !== idx))}
                      className="p-1.5 text-rose-500 hover:bg-rose-50 rounded"
                    >
                      <Trash2 className="w-3.5 h-3.5" />
                    </button>
                  )}
                </div>
                <div className="col-span-12 text-[11px] text-slate-500 flex justify-between pt-1 border-t border-slate-100">
                  <span>Subtotal: {formatRupiah(it.quantity * it.unitPrice)}</span>
                  <span className="font-semibold text-blue-700">
                    Alokasi Final: {formatRupiah(preview[2][idx] ?? 0)}
                  </span>
                </div>
              </div>
            ))}
          </div>

          <div className="grid grid-cols-2 sm:grid-cols-5 gap-2.5">
            <CurrencyInput label="Ongkir" value={shippingCost} onChange={setShippingCost} />
            <CurrencyInput label="Biaya Layanan" value={serviceFee} onChange={setServiceFee} />
            <CurrencyInput label="Diskon Ongkir" value={shippingDiscount} onChange={setShippingDiscount} />
            <CurrencyInput label="Voucher" value={voucherDiscount} onChange={setVoucherDiscount} />
            <CurrencyInput label="Voucher Toko" value={storeVoucher} onChange={setStoreVoucher} />
          </div>
        </form>
      </Modal>

      <ConfirmDialog
        open={!!deleteTarget}
        onClose={() => setDeleteTarget(null)}
        title="Hapus Purchase Order?"
        description={`PO ${deleteTarget?.transactionId} akan dihapus (soft delete).`}
        confirmLabel="Hapus PO"
        onConfirm={async () => {
          if (!deleteTarget) return;
          await api.deletePurchase(deleteTarget.id);
          toast.success("Purchase Order dihapus");
          await triggerRefresh();
        }}
      />
    </div>
  );
};
