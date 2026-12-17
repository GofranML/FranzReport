import React, { useEffect, useState } from "react";
import { ExternalLink, Search } from "lucide-react";
import { useApp } from "../context/AppContext";
import { formatRupiah } from "../lib/formatters";
import { api } from "../lib/tauri";
import type { PurchaseItem } from "../types";
import { CopyableId } from "../components/ui/CopyableId";
import { EmptyState } from "../components/ui/EmptyState";

export const CatalogPage: React.FC = () => {
  const { activeProjectId, refreshTick } = useApp();
  const [items, setItems] = useState<PurchaseItem[]>([]);
  const [search, setSearch] = useState("");

  useEffect(() => {
    api.listPurchaseItems(activeProjectId).then(setItems).catch(() => {});
  }, [activeProjectId, refreshTick]);

  const filtered = items.filter(
    (i) =>
      i.productName.toLowerCase().includes(search.toLowerCase()) ||
      i.category.toLowerCase().includes(search.toLowerCase()) ||
      (i.orderTransactionId || "").toLowerCase().includes(search.toLowerCase())
  );

  return (
    <div className="space-y-4">
      <div className="relative max-w-sm">
        <Search className="w-4 h-4 text-slate-400 absolute left-3 top-1/2 -translate-y-1/2" />
        <input
          type="text"
          value={search}
          onChange={(e) => setSearch(e.target.value)}
          placeholder="Cari komponen, kategori, atau No. PO..."
          className="w-full pl-9 pr-3 py-2 text-xs bg-white border border-slate-200 rounded-xl focus:outline-none focus:ring-2 focus:ring-blue-500"
        />
      </div>

      {filtered.length === 0 ? (
        <EmptyState
          title="Katalog Komponen Kosong"
          description="Item dari Purchase Order yang Anda buat akan muncul otomatis di sini."
        />
      ) : (
        <div className="bg-white rounded-2xl border border-slate-200 overflow-hidden">
          <table className="w-full text-left border-collapse text-xs">
            <thead>
              <tr className="bg-slate-50 border-b border-slate-200 text-[11px] font-semibold text-slate-500 uppercase">
                <th className="py-3 px-4">No. PO</th>
                <th className="py-3 px-4">Nama Komponen</th>
                <th className="py-3 px-4">Kategori</th>
                <th className="py-3 px-4 text-right">Qty</th>
                <th className="py-3 px-4 text-right">Harga Satuan</th>
                <th className="py-3 px-4 text-right">Alokasi Final</th>
                <th className="py-3 px-4 text-center">Tautan</th>
              </tr>
            </thead>
            <tbody className="divide-y divide-slate-100">
              {filtered.map((it) => (
                <tr key={it.id} className="hover:bg-slate-50/70">
                  <td className="py-3 px-4">
                    <CopyableId value={it.orderTransactionId || "-"} />
                  </td>
                  <td className="py-3 px-4 font-medium text-slate-900">{it.productName}</td>
                  <td className="py-3 px-4 text-slate-500">{it.category}</td>
                  <td className="py-3 px-4 text-right tabular-nums">{it.quantity}</td>
                  <td className="py-3 px-4 text-right tabular-nums">{formatRupiah(it.unitPrice)}</td>
                  <td className="py-3 px-4 text-right font-bold text-blue-700 tabular-nums">
                    {formatRupiah(it.allocatedTotal)}
                  </td>
                  <td className="py-3 px-4 text-center">
                    {it.productUrl ? (
                      <button
                        onClick={() => api.openExternalUrl(it.productUrl!)}
                        className="inline-flex items-center gap-1 text-blue-600 hover:underline"
                      >
                        <ExternalLink className="w-3.5 h-3.5" />
                      </button>
                    ) : (
                      <span className="text-slate-300">-</span>
                    )}
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      )}
    </div>
  );
};
