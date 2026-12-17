import React, { useState } from "react";
import { KeyRound, Lock, LogOut, Shield } from "lucide-react";
import { useApp } from "../context/AppContext";
import { api } from "../lib/tauri";
import { formatDateTime } from "../lib/formatters";
import { UserAvatar } from "../components/ui/UserAvatar";
import { Badge } from "../components/ui/Badge";

export const ProfilePage: React.FC = () => {
  const { currentUser, logoutUser, toast } = useApp();
  const [currentPin, setCurrentPin] = useState("");
  const [newPin, setNewPin] = useState("");
  const [confirmPin, setConfirmPin] = useState("");
  const [busy, setBusy] = useState(false);

  if (!currentUser) return null;

  const handleChangePin = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!/^\d{4,8}$/.test(newPin)) {
      toast.error("PIN baru harus berupa 4–8 digit angka");
      return;
    }
    if (newPin !== confirmPin) {
      toast.error("Konfirmasi PIN baru tidak cocok");
      return;
    }
    try {
      setBusy(true);
      await api.changeMyPin({ currentPin, newPin });
      toast.success("PIN Berhasil Diperbarui");
      setCurrentPin("");
      setNewPin("");
      setConfirmPin("");
    } catch (err) {
      toast.error("Gagal mengubah PIN", String(err));
    } finally {
      setBusy(false);
    }
  };

  return (
    <div className="max-w-2xl space-y-6">
      {/* Profile Card */}
      <div className="bg-white rounded-2xl border border-slate-200 p-6 flex flex-col sm:flex-row items-start sm:items-center justify-between gap-4">
        <div className="flex items-center gap-4">
          <UserAvatar name={currentUser.name} seed={currentUser.avatarSeed} size="lg" />
          <div>
            <div className="flex items-center gap-2">
              <h2 className="text-base font-bold text-slate-900">{currentUser.name}</h2>
              <Badge variant={currentUser.role === "DEVELOPER" ? "info" : "neutral"}>
                {currentUser.role}
              </Badge>
            </div>
            <p className="text-xs text-slate-500 mt-1 flex items-center gap-1.5">
              <Lock className="w-3.5 h-3.5 text-slate-400" />
              Nama akun terkunci permanen &amp; tidak dapat diubah
            </p>
            <p className="text-[11px] text-slate-400 mt-1">
              Terdaftar: {formatDateTime(currentUser.createdAt)}
            </p>
          </div>
        </div>

        <button
          onClick={logoutUser}
          className="inline-flex items-center gap-1.5 px-4 py-2 rounded-xl border border-rose-200 bg-rose-50 text-rose-700 text-xs font-semibold hover:bg-rose-100"
        >
          <LogOut className="w-4 h-4" />
          Keluar
        </button>
      </div>

      {/* Change PIN */}
      <div className="bg-white rounded-2xl border border-slate-200 p-6">
        <div className="flex items-center gap-2 mb-4">
          <KeyRound className="w-4 h-4 text-blue-600" />
          <h3 className="text-sm font-bold text-slate-900">Ubah PIN Akses</h3>
        </div>
        <form onSubmit={handleChangePin} className="space-y-4 max-w-sm">
          <div>
            <label className="block text-xs font-semibold text-slate-700 mb-1">PIN Lama</label>
            <input
              type="password"
              inputMode="numeric"
              maxLength={8}
              value={currentPin}
              onChange={(e) => setCurrentPin(e.target.value.replace(/\D/g, ""))}
              placeholder="••••"
              className="w-full px-3.5 py-2 rounded-xl border border-slate-300 text-sm tracking-widest focus:outline-none focus:border-blue-600"
              required
            />
          </div>
          <div>
            <label className="block text-xs font-semibold text-slate-700 mb-1">
              PIN Baru (4–8 digit angka)
            </label>
            <input
              type="password"
              inputMode="numeric"
              maxLength={8}
              value={newPin}
              onChange={(e) => setNewPin(e.target.value.replace(/\D/g, ""))}
              placeholder="••••"
              className="w-full px-3.5 py-2 rounded-xl border border-slate-300 text-sm tracking-widest focus:outline-none focus:border-blue-600"
              required
            />
          </div>
          <div>
            <label className="block text-xs font-semibold text-slate-700 mb-1">
              Konfirmasi PIN Baru
            </label>
            <input
              type="password"
              inputMode="numeric"
              maxLength={8}
              value={confirmPin}
              onChange={(e) => setConfirmPin(e.target.value.replace(/\D/g, ""))}
              placeholder="••••"
              className="w-full px-3.5 py-2 rounded-xl border border-slate-300 text-sm tracking-widest focus:outline-none focus:border-blue-600"
              required
            />
          </div>
          <button
            type="submit"
            disabled={busy}
            className="inline-flex items-center gap-2 px-5 py-2.5 rounded-xl bg-navy-900 text-white text-xs font-semibold hover:bg-navy-800 disabled:opacity-50"
          >
            <Shield className="w-4 h-4" />
            {busy ? "Menyimpan..." : "Simpan PIN Baru"}
          </button>
        </form>
      </div>
    </div>
  );
};
