import React, { useEffect, useState } from "react";
import { ShieldAlert, Trash2, UserPlus, Users } from "lucide-react";
import { useApp } from "../context/AppContext";
import { api } from "../lib/tauri";
import { formatDateTime } from "../lib/formatters";
import type { SessionUser } from "../types";
import { UserAvatar } from "../components/ui/UserAvatar";
import { Badge } from "../components/ui/Badge";

export const AccountsPage: React.FC = () => {
  const { currentUser, toast } = useApp();
  const [accounts, setAccounts] = useState<SessionUser[]>([]);
  const [name, setName] = useState("");
  const [pin, setPin] = useState("");
  const [busy, setBusy] = useState(false);

  const loadAccounts = () => {
    api
      .listAccounts()
      .then(setAccounts)
      .catch((err) => toast.error("Gagal memuat daftar akun", String(err)));
  };

  useEffect(() => {
    if (currentUser?.role === "DEVELOPER") {
      loadAccounts();
    }
  }, [currentUser]);

  if (currentUser?.role !== "DEVELOPER") {
    return (
      <div className="bg-rose-50 border border-rose-200 rounded-2xl p-6 flex items-center gap-3 text-rose-800 text-xs font-semibold">
        <ShieldAlert className="w-5 h-5 shrink-0" />
        <span>Akses ditolak. Halaman Manajemen Akun hanya dapat diakses oleh akun Developer.</span>
      </div>
    );
  }

  const handleCreate = async (e: React.FormEvent) => {
    e.preventDefault();
    if (name.trim().length < 2) {
      toast.error("Nama minimal 2 karakter");
      return;
    }
    if (!/^\d{4,8}$/.test(pin)) {
      toast.error("PIN harus 4–8 digit angka");
      return;
    }
    try {
      setBusy(true);
      await api.createFinanceAccount({ name: name.trim(), pin });
      toast.success("Akun Finance Berhasil Dibuat", name.trim());
      setName("");
      setPin("");
      loadAccounts();
    } catch (err) {
      toast.error("Gagal membuat akun", String(err));
    } finally {
      setBusy(false);
    }
  };

  const handleDelete = async (acc: SessionUser) => {
    try {
      await api.deleteAccount(acc.id);
      toast.success("Akun Dihapus", acc.name);
      loadAccounts();
    } catch (err) {
      toast.error("Gagal menghapus akun", String(err));
    }
  };

  return (
    <div className="space-y-6 max-w-4xl">
      {/* Create Finance Account */}
      <div className="bg-white rounded-2xl border border-slate-200 p-6">
        <div className="flex items-center gap-2 mb-1">
          <UserPlus className="w-4 h-4 text-blue-600" />
          <h3 className="text-sm font-bold text-slate-900">Daftarkan Akun Finance Baru</h3>
        </div>
        <p className="text-xs text-slate-500 mb-4">
          Akun Developer hanya diperbolehkan 1 (akun pertama). Akun baru otomatis berstatus Finance.
        </p>
        <form onSubmit={handleCreate} className="grid grid-cols-1 sm:grid-cols-3 gap-3 items-end">
          <div>
            <label className="block text-xs font-semibold text-slate-700 mb-1">Nama Pengguna</label>
            <input
              type="text"
              value={name}
              onChange={(e) => setName(e.target.value)}
              placeholder="Contoh: Budi (Finance)"
              className="w-full px-3.5 py-2 rounded-xl border border-slate-300 text-xs focus:outline-none focus:border-blue-600"
              required
            />
          </div>
          <div>
            <label className="block text-xs font-semibold text-slate-700 mb-1">
              PIN Unik (4–8 digit)
            </label>
            <input
              type="password"
              inputMode="numeric"
              maxLength={8}
              value={pin}
              onChange={(e) => setPin(e.target.value.replace(/\D/g, ""))}
              placeholder="••••"
              className="w-full px-3.5 py-2 rounded-xl border border-slate-300 text-xs tracking-widest focus:outline-none focus:border-blue-600"
              required
            />
          </div>
          <button
            type="submit"
            disabled={busy}
            className="px-4 py-2 rounded-xl bg-blue-600 text-white text-xs font-semibold hover:bg-blue-700 disabled:opacity-50"
          >
            {busy ? "Menyimpan..." : "Tambah Akun Finance"}
          </button>
        </form>
      </div>

      {/* Registered Accounts List */}
      <div className="bg-white rounded-2xl border border-slate-200 overflow-hidden">
        <div className="px-6 py-4 border-b border-slate-200 flex items-center gap-2">
          <Users className="w-4 h-4 text-slate-600" />
          <h3 className="text-sm font-bold text-slate-900">Daftar Akun Terdaftar ({accounts.length})</h3>
        </div>
        <div className="divide-y divide-slate-100">
          {accounts.map((acc) => (
            <div key={acc.id} className="px-6 py-4 flex items-center justify-between gap-4">
              <div className="flex items-center gap-3 min-w-0">
                <UserAvatar name={acc.name} seed={acc.avatarSeed} size="md" />
                <div className="min-w-0">
                  <div className="flex items-center gap-2">
                    <span className="text-xs font-bold text-slate-900 truncate">{acc.name}</span>
                    <Badge variant={acc.role === "DEVELOPER" ? "info" : "neutral"}>
                      {acc.role}
                    </Badge>
                  </div>
                  <p className="text-[11px] text-slate-400 mt-0.5">
                    Terdaftar: {formatDateTime(acc.createdAt)}
                  </p>
                </div>
              </div>
              {acc.role !== "DEVELOPER" && (
                <button
                  onClick={() => handleDelete(acc)}
                  className="inline-flex items-center gap-1.5 px-3 py-1.5 rounded-lg border border-rose-200 bg-rose-50 text-rose-700 text-xs font-semibold hover:bg-rose-100"
                >
                  <Trash2 className="w-3.5 h-3.5" />
                  Hapus
                </button>
              )}
            </div>
          ))}
        </div>
      </div>
    </div>
  );
};
