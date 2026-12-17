import React, { useEffect, useState } from "react";
import { FolderKanban, Pencil, Plus, Trash2 } from "lucide-react";
import { useApp } from "../context/AppContext";
import { formatPercent, formatRupiah } from "../lib/formatters";
import { api } from "../lib/tauri";
import type { Project } from "../types";
import { Badge, statusVariant } from "../components/ui/Badge";
import { ConfirmDialog } from "../components/ui/ConfirmDialog";
import { CurrencyInput } from "../components/ui/CurrencyInput";
import { EmptyState } from "../components/ui/EmptyState";
import { Modal } from "../components/ui/Modal";

export const ProjectsPage: React.FC = () => {
  const { projects, activeProjectId, setActiveProjectId, triggerRefresh, toast } = useApp();
  const [modalOpen, setModalOpen] = useState(false);
  const [editing, setEditing] = useState<Project | null>(null);
  const [deleteTarget, setDeleteTarget] = useState<Project | null>(null);

  const [code, setCode] = useState("");
  const [name, setName] = useState("");
  const [clientName, setClientName] = useState("");
  const [targetBudget, setTargetBudget] = useState(0);
  const [status, setStatus] = useState("ACTIVE");
  const [description, setDescription] = useState("");
  const [saving, setSaving] = useState(false);

  const openCreate = () => {
    setEditing(null);
    setCode(`PRJ-${String(projects.length + 1).padStart(2, "0")}`);
    setName("");
    setClientName("");
    setTargetBudget(0);
    setStatus("ACTIVE");
    setDescription("");
    setModalOpen(true);
  };

  const openEdit = (p: Project) => {
    setEditing(p);
    setCode(p.code);
    setName(p.name);
    setClientName(p.clientName || "");
    setTargetBudget(p.targetBudget);
    setStatus(p.status);
    setDescription(p.description || "");
    setModalOpen(true);
  };

  const handleSave = async (e: React.FormEvent) => {
    e.preventDefault();
    try {
      setSaving(true);
      const payload = {
        code,
        name,
        clientName: clientName || null,
        targetBudget,
        status,
        description: description || null,
      };
      if (editing) {
        await api.updateProject(editing.id, payload);
        toast.success("Proyek diperbarui");
      } else {
        await api.createProject(payload);
        toast.success("Proyek baru dibuat");
      }
      setModalOpen(false);
      await triggerRefresh();
    } catch (err) {
      toast.error("Gagal menyimpan proyek", String(err));
    } finally {
      setSaving(false);
    }
  };

  return (
    <div className="space-y-5">
      <div className="flex items-center justify-between">
        <p className="text-xs text-slate-500">
          Klik kartu proyek untuk mengaktifkan konteks proyek di seluruh aplikasi.
        </p>
        <button
          onClick={openCreate}
          className="inline-flex items-center gap-1.5 px-4 py-2 rounded-xl bg-navy-900 text-white text-xs font-semibold hover:bg-navy-800"
        >
          <Plus className="w-4 h-4" />
          Proyek Baru
        </button>
      </div>

      {projects.length === 0 ? (
        <EmptyState
          title="Belum Ada Proyek"
          description="Buat proyek pertama Anda untuk mulai mencatat anggaran, PO, dan pengeluaran."
          action={
            <button
              onClick={openCreate}
              className="px-4 py-2 rounded-xl bg-blue-600 text-white text-xs font-semibold hover:bg-blue-700"
            >
              Buat Proyek Pertama
            </button>
          }
        />
      ) : (
        <div className="grid grid-cols-1 md:grid-cols-2 xl:grid-cols-3 gap-4">
          {projects.map((p) => {
            const isSelected = activeProjectId === p.id;
            const util = Math.min(100, Math.max(0, p.metrics.utilizationRate));
            return (
              <div
                key={p.id}
                onClick={() => setActiveProjectId(isSelected ? null : p.id)}
                className={`bg-white rounded-2xl border p-5 cursor-pointer transition-all ${
                  isSelected
                    ? "border-blue-500 ring-2 ring-blue-500/20 shadow-md"
                    : "border-slate-200 hover:border-slate-300 shadow-2xs"
                }`}
              >
                <div className="flex items-start justify-between gap-2">
                  <div className="flex items-center gap-2.5 min-w-0">
                    <div className="w-9 h-9 rounded-xl bg-blue-50 text-blue-600 flex items-center justify-center shrink-0">
                      <FolderKanban className="w-4 h-4" />
                    </div>
                    <div className="min-w-0">
                      <div className="text-[11px] font-mono text-slate-400">{p.code}</div>
                      <h3 className="text-sm font-bold text-slate-900 truncate">{p.name}</h3>
                    </div>
                  </div>
                  <Badge variant={statusVariant(p.status)}>{p.status}</Badge>
                </div>

                {p.clientName && (
                  <p className="text-[11px] text-slate-500 mt-2">Klien: {p.clientName}</p>
                )}

                <div className="mt-4 space-y-1.5">
                  <div className="flex justify-between text-[11px]">
                    <span className="text-slate-500">Utilisasi Pagu</span>
                    <span className="font-semibold text-slate-800 tabular-nums">
                      {formatPercent(p.metrics.utilizationRate)}
                    </span>
                  </div>
                  <div className="w-full h-2 bg-slate-100 rounded-full overflow-hidden">
                    <div
                      className={`h-full rounded-full ${
                        p.metrics.utilizationRate > 100
                          ? "bg-rose-500"
                          : p.metrics.utilizationRate >= 85
                          ? "bg-amber-500"
                          : "bg-blue-600"
                      }`}
                      style={{ width: `${util}%` }}
                    />
                  </div>
                </div>

                <div className="mt-4 pt-3 border-t border-slate-100 grid grid-cols-2 gap-2 text-xs">
                  <div>
                    <span className="text-[10px] text-slate-400 block">Pagu Anggaran</span>
                    <span className="font-bold text-slate-900 tabular-nums">
                      {formatRupiah(p.metrics.totalBudget)}
                    </span>
                  </div>
                  <div>
                    <span className="text-[10px] text-slate-400 block">Realisasi</span>
                    <span className="font-bold text-slate-900 tabular-nums">
                      {formatRupiah(p.metrics.realizedExpenses)}
                    </span>
                  </div>
                </div>

                <div className="mt-3 pt-2 border-t border-slate-100 flex items-center justify-between">
                  <span className="text-[11px] text-slate-400">
                    {p.metrics.poCount} PO · {p.metrics.expenseCount} Non-PO
                  </span>
                  <div className="flex items-center gap-1" onClick={(e) => e.stopPropagation()}>
                    <button
                      onClick={() => openEdit(p)}
                      className="p-1.5 rounded-lg text-slate-400 hover:text-blue-600 hover:bg-blue-50"
                      title="Edit Proyek"
                    >
                      <Pencil className="w-3.5 h-3.5" />
                    </button>
                    <button
                      onClick={() => setDeleteTarget(p)}
                      className="p-1.5 rounded-lg text-slate-400 hover:text-rose-600 hover:bg-rose-50"
                      title="Hapus Proyek"
                    >
                      <Trash2 className="w-3.5 h-3.5" />
                    </button>
                  </div>
                </div>
              </div>
            );
          })}
        </div>
      )}

      <Modal
        open={modalOpen}
        onClose={() => setModalOpen(false)}
        title={editing ? "Edit Proyek" : "Buat Proyek Baru"}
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
              form="project-form"
              disabled={saving}
              className="px-4 py-2 text-xs font-semibold text-white bg-blue-600 rounded-lg hover:bg-blue-700 disabled:opacity-50"
            >
              {saving ? "Menyimpan..." : "Simpan Proyek"}
            </button>
          </>
        }
      >
        <form id="project-form" onSubmit={handleSave} className="space-y-4">
          <div className="grid grid-cols-1 sm:grid-cols-3 gap-3">
            <div>
              <label className="block text-xs font-semibold text-slate-700 mb-1">Kode Proyek *</label>
              <input
                required
                value={code}
                onChange={(e) => setCode(e.target.value)}
                className="w-full px-3 py-2 text-xs border border-slate-300 rounded-lg font-mono"
              />
            </div>
            <div className="sm:col-span-2">
              <label className="block text-xs font-semibold text-slate-700 mb-1">Nama Proyek *</label>
              <input
                required
                value={name}
                onChange={(e) => setName(e.target.value)}
                className="w-full px-3 py-2 text-xs border border-slate-300 rounded-lg"
              />
            </div>
          </div>
          <div className="grid grid-cols-1 sm:grid-cols-2 gap-3">
            <div>
              <label className="block text-xs font-semibold text-slate-700 mb-1">Klien / Mitra</label>
              <input
                value={clientName}
                onChange={(e) => setClientName(e.target.value)}
                className="w-full px-3 py-2 text-xs border border-slate-300 rounded-lg"
              />
            </div>
            <div>
              <label className="block text-xs font-semibold text-slate-700 mb-1">Status</label>
              <select
                value={status}
                onChange={(e) => setStatus(e.target.value)}
                className="w-full px-3 py-2 text-xs border border-slate-300 rounded-lg bg-white"
              >
                <option value="ACTIVE">ACTIVE</option>
                <option value="PLANNED">PLANNED</option>
                <option value="COMPLETED">COMPLETED</option>
                <option value="ON_HOLD">ON_HOLD</option>
              </select>
            </div>
          </div>
          <CurrencyInput label="Target Pagu Anggaran" value={targetBudget} onChange={setTargetBudget} />
          <div>
            <label className="block text-xs font-semibold text-slate-700 mb-1">Deskripsi</label>
            <textarea
              rows={2}
              value={description}
              onChange={(e) => setDescription(e.target.value)}
              className="w-full px-3 py-2 text-xs border border-slate-300 rounded-lg"
            />
          </div>
        </form>
      </Modal>

      <ConfirmDialog
        open={!!deleteTarget}
        onClose={() => setDeleteTarget(null)}
        title="Hapus Proyek?"
        description={`Proyek "${deleteTarget?.name}" akan dihapus. Transaksi terkait tidak akan ikut terhapus.`}
        confirmLabel="Hapus Proyek"
        onConfirm={async () => {
          if (!deleteTarget) return;
          await api.deleteProject(deleteTarget.id);
          if (activeProjectId === deleteTarget.id) setActiveProjectId(null);
          toast.success("Proyek dihapus");
          await triggerRefresh();
        }}
      />
    </div>
  );
};
