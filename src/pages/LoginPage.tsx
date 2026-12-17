import React, { useState } from "react";
import { KeyRound, ShieldCheck, UserPlus } from "lucide-react";
import { useApp } from "../context/AppContext";
import { api } from "../lib/tauri";
import { BrandLogo } from "../components/ui/BrandLogo";

export const LoginPage: React.FC = () => {
  const { hasAccounts, setCurrentUser, refreshAuth, toast } = useApp();
  const [name, setName] = useState("");
  const [pin, setPin] = useState("");
  const [confirmPin, setConfirmPin] = useState("");
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

  const handleLogin = async (e: React.FormEvent) => {
    e.preventDefault();
    setError(null);
    if (pin.length < 4) {
      setError("Masukkan PIN minimal 4 digit.");
      return;
    }
    try {
      setBusy(true);
      const user = await api.loginWithPin(pin);
      setCurrentUser(user);
      setPin("");
      toast.success(`Selamat datang, ${user.name}`);
    } catch (err) {
      setError(String(err));
      setPin("");
    } finally {
      setBusy(false);
    }
  };

  const handleRegisterDev = async (e: React.FormEvent) => {
    e.preventDefault();
    setError(null);
    if (name.trim().length < 2) {
      setError("Nama lengkap minimal 2 karakter.");
      return;
    }
    if (!/^\d{4,8}$/.test(pin)) {
      setError("PIN harus berupa 4–8 digit angka.");
      return;
    }
    if (pin !== confirmPin) {
      setError("Konfirmasi PIN tidak cocok.");
      return;
    }
    try {
      setBusy(true);
      const user = await api.registerFirstDeveloper({ name: name.trim(), pin });
      setCurrentUser(user);
      await refreshAuth();
      toast.success("Akun Developer Pertama Terdaftar", `Selamat datang, ${user.name}`);
    } catch (err) {
      setError(String(err));
    } finally {
      setBusy(false);
    }
  };

  return (
    <div className="min-h-screen w-screen bg-slate-100 flex items-center justify-center p-4">
      <div className="w-full max-w-sm bg-white rounded-2xl border border-slate-200 shadow-lg p-7">
        <div className="flex flex-col items-center text-center mb-6">
          <BrandLogo size={48} className="mb-3" />
          <h1 className="text-lg font-bold text-slate-900 tracking-tight">FranzReport</h1>
          <p className="text-xs text-slate-500 mt-1">
            {hasAccounts
              ? "Masukkan PIN akun Anda untuk masuk"
              : "Setup Akun Developer Pertama"}
          </p>
        </div>

        {error && (
          <div className="mb-4 p-3 rounded-xl bg-rose-50 border border-rose-200 text-xs text-rose-700 font-medium">
            {error}
          </div>
        )}

        {!hasAccounts ? (
          <form onSubmit={handleRegisterDev} className="space-y-3.5">
            <div>
              <label className="block text-xs font-semibold text-slate-700 mb-1">
                Nama Lengkap (Developer)
              </label>
              <input
                type="text"
                value={name}
                onChange={(e) => setName(e.target.value)}
                placeholder="Contoh: Franz"
                className="w-full px-3.5 py-2.5 rounded-xl border border-slate-300 text-sm focus:outline-none focus:border-blue-600"
                autoFocus
                required
              />
            </div>
            <div>
              <label className="block text-xs font-semibold text-slate-700 mb-1">
                PIN (4–8 digit angka)
              </label>
              <input
                type="password"
                inputMode="numeric"
                maxLength={8}
                value={pin}
                onChange={(e) => setPin(e.target.value.replace(/\D/g, ""))}
                placeholder="••••"
                className="w-full px-3.5 py-2.5 rounded-xl border border-slate-300 text-sm tracking-widest focus:outline-none focus:border-blue-600"
                required
              />
            </div>
            <div>
              <label className="block text-xs font-semibold text-slate-700 mb-1">
                Konfirmasi PIN
              </label>
              <input
                type="password"
                inputMode="numeric"
                maxLength={8}
                value={confirmPin}
                onChange={(e) => setConfirmPin(e.target.value.replace(/\D/g, ""))}
                placeholder="••••"
                className="w-full px-3.5 py-2.5 rounded-xl border border-slate-300 text-sm tracking-widest focus:outline-none focus:border-blue-600"
                required
              />
            </div>
            <button
              type="submit"
              disabled={busy}
              className="w-full py-2.5 rounded-xl bg-blue-600 text-white text-xs font-semibold hover:bg-blue-700 disabled:opacity-50 flex items-center justify-center gap-2"
            >
              <UserPlus className="w-4 h-4" />
              {busy ? "Mendaftarkan..." : "Daftarkan Akun Developer"}
            </button>
          </form>
        ) : (
          <form onSubmit={handleLogin} className="space-y-4">
            <div>
              <label className="block text-xs font-semibold text-slate-700 mb-1.5">
                PIN Akses
              </label>
              <input
                type="password"
                inputMode="numeric"
                maxLength={8}
                value={pin}
                onChange={(e) => setPin(e.target.value.replace(/\D/g, ""))}
                placeholder="Masukkan 4–8 digit PIN"
                className={`w-full px-4 py-3 rounded-xl border border-slate-300 text-center focus:outline-none focus:border-blue-600 placeholder:tracking-normal placeholder:font-sans placeholder:text-xs ${
                  pin ? "text-base font-mono tracking-[0.4em]" : "text-sm font-sans tracking-normal"
                }`}
                autoFocus
                required
              />
            </div>
            <button
              type="submit"
              disabled={busy}
              className="w-full py-2.5 rounded-xl bg-navy-900 text-white text-xs font-semibold hover:bg-navy-800 disabled:opacity-50 flex items-center justify-center gap-2"
            >
              <KeyRound className="w-4 h-4" />
              {busy ? "Memverifikasi..." : "Masuk"}
            </button>
          </form>
        )}

        <div className="mt-5 pt-4 border-t border-slate-100 flex items-center justify-center gap-1.5 text-[11px] text-slate-400">
          <ShieldCheck className="w-3.5 h-3.5 text-emerald-500" />
          <span>Setiap aktivitas tercatat otomatis</span>
        </div>
      </div>
    </div>
  );
};
