import React, { useEffect, useState } from "react";
import { ExternalLink, Eye, FileText, Trash2, Upload } from "lucide-react";
import { useApp } from "../context/AppContext";
import { formatDate, formatFileSize } from "../lib/formatters";
import { api } from "../lib/tauri";
import type { DocumentRecord } from "../types";
import { ConfirmDialog } from "../components/ui/ConfirmDialog";
import { EmptyState } from "../components/ui/EmptyState";
import { Modal } from "../components/ui/Modal";

export const DocumentsPage: React.FC = () => {
  const { refreshTick, triggerRefresh, toast } = useApp();
  const [docs, setDocs] = useState<DocumentRecord[]>([]);
  const [previewDoc, setPreviewDoc] = useState<DocumentRecord | null>(null);
  const [previewBase64, setPreviewBase64] = useState<string | null>(null);
  const [deleteTarget, setDeleteTarget] = useState<DocumentRecord | null>(null);

  useEffect(() => {
    api.listDocuments().then(setDocs).catch(() => {});
  }, [refreshTick]);

  const handleUpload = async () => {
    const picked = await api.pickFile([
      { name: "Bukti Transaksi", extensions: ["png", "jpg", "jpeg", "webp", "pdf"] },
    ]);
    if (!picked || typeof picked !== "string") return;
    try {
      await api.attachDocument({ sourcePath: picked });
      toast.success("Dokumen berhasil diunggah");
      await triggerRefresh();
    } catch (err) {
      toast.error("Gagal mengunggah dokumen", String(err));
    }
  };

  const openPreview = async (d: DocumentRecord) => {
    setPreviewDoc(d);
    setPreviewBase64(null);
    try {
      const b64 = await api.readDocumentBase64(d.filePath);
      setPreviewBase64(b64);
    } catch (err) {
      toast.error("Gagal membaca file dokumen", String(err));
    }
  };

  return (
    <div className="space-y-4">
      <div className="flex justify-end">
        <button
          onClick={handleUpload}
          className="inline-flex items-center gap-1.5 px-4 py-2 rounded-xl bg-navy-900 text-white text-xs font-semibold hover:bg-navy-800"
        >
          <Upload className="w-4 h-4" />
          Unggah Dokumen / Bukti
        </button>
      </div>

      {docs.length === 0 ? (
        <EmptyState
          title="Brankas Dokumen Kosong"
          description="Unggah foto struk, kuitansi, atau faktur PDF untuk disimpan rapi di brankas lokal."
        />
      ) : (
        <div className="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-3 gap-4">
          {docs.map((d) => (
            <div key={d.id} className="bg-white rounded-2xl border border-slate-200 p-4 flex flex-col justify-between gap-3">
              <div className="flex items-start gap-3">
                <div className="w-10 h-10 rounded-xl bg-blue-50 text-blue-600 flex items-center justify-center shrink-0">
                  <FileText className="w-5 h-5" />
                </div>
                <div className="min-w-0 flex-1">
                  <h4 className="text-xs font-bold text-slate-900 truncate">{d.originalName}</h4>
                  <p className="text-[11px] text-slate-400 mt-0.5">
                    {formatFileSize(d.fileSize)} · {formatDate(d.createdAt)}
                  </p>
                </div>
              </div>
              <div className="flex items-center justify-end gap-1.5 pt-2 border-t border-slate-100">
                <button
                  onClick={() => openPreview(d)}
                  className="inline-flex items-center gap-1 px-2.5 py-1.5 rounded-lg text-xs font-medium text-slate-700 hover:bg-slate-100"
                >
                  <Eye className="w-3.5 h-3.5" /> Pratinjau
                </button>
                <button
                  onClick={() => api.openExternalPath(d.filePath)}
                  className="inline-flex items-center gap-1 px-2.5 py-1.5 rounded-lg text-xs font-medium text-blue-600 hover:bg-blue-50"
                >
                  <ExternalLink className="w-3.5 h-3.5" /> Buka
                </button>
                <button
                  onClick={() => setDeleteTarget(d)}
                  className="p-1.5 rounded-lg text-slate-400 hover:text-rose-600 hover:bg-rose-50"
                >
                  <Trash2 className="w-3.5 h-3.5" />
                </button>
              </div>
            </div>
          ))}
        </div>
      )}

      <Modal
        open={!!previewDoc}
        onClose={() => setPreviewDoc(null)}
        title={previewDoc?.originalName || "Pratinjau Dokumen"}
        maxWidth="max-w-3xl"
      >
        {!previewBase64 ? (
          <div className="py-12 text-center text-xs text-slate-400">Memuat pratinjau...</div>
        ) : previewDoc?.mimeType.startsWith("image/") ? (
          <img
            src={`data:${previewDoc.mimeType};base64,${previewBase64}`}
            alt={previewDoc.originalName}
            className="max-h-[65vh] mx-auto rounded-lg border border-slate-200"
          />
        ) : (
          <div className="py-10 text-center space-y-3">
            <p className="text-xs text-slate-600">Pratinjau langsung tersedia untuk gambar. Untuk PDF, buka di aplikasi default.</p>
            <button
              onClick={() => previewDoc && api.openExternalPath(previewDoc.filePath)}
              className="px-4 py-2 rounded-lg bg-blue-600 text-white text-xs font-semibold"
            >
              Buka di Aplikasi Default
            </button>
          </div>
        )}
      </Modal>

      <ConfirmDialog
        open={!!deleteTarget}
        onClose={() => setDeleteTarget(null)}
        title="Hapus Dokumen?"
        description={`Dokumen "${deleteTarget?.originalName}" akan dihapus permanen.`}
        confirmLabel="Hapus"
        onConfirm={async () => {
          if (!deleteTarget) return;
          await api.deleteDocument(deleteTarget.id);
          toast.success("Dokumen dihapus");
          await triggerRefresh();
        }}
      />
    </div>
  );
};
