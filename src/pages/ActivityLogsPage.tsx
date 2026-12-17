import React, { useEffect, useState } from "react";
import { Lock } from "lucide-react";
import { useApp } from "../context/AppContext";
import { formatDateTime } from "../lib/formatters";
import { api } from "../lib/tauri";
import type { ActivityLog } from "../types";
import { Badge } from "../components/ui/Badge";
import { EmptyState } from "../components/ui/EmptyState";
import { UserAvatar } from "../components/ui/UserAvatar";

export const ActivityLogsPage: React.FC = () => {
  const { refreshTick } = useApp();
  const [logs, setLogs] = useState<ActivityLog[]>([]);

  useEffect(() => {
    api.listActivityLogs(150).then(setLogs).catch(() => {});
  }, [refreshTick]);

  return (
    <div className="space-y-4">
      <div className="flex items-center justify-between bg-white rounded-2xl border border-slate-200 px-5 py-3.5">
        <div className="text-xs font-semibold text-slate-700">
          Total {logs.length} catatan aktivitas terbaru
        </div>
        <div className="inline-flex items-center gap-1.5 px-3 py-1 rounded-full bg-slate-100 text-slate-600 text-[11px] font-semibold">
          <Lock className="w-3 h-3" />
          Log Aktivitas Permanen (Tidak Dapat Dihapus)
        </div>
      </div>

      {logs.length === 0 ? (
        <EmptyState
          title="Belum Ada Log Aktivitas"
          description="Setiap aksi penambahan, perubahan, pembayaran, atau pembatalan akan tercatat otomatis."
        />
      ) : (
        <div className="bg-white rounded-2xl border border-slate-200 divide-y divide-slate-100">
          {logs.map((l) => {
            const isSecurity =
              l.actionType === "SECURITY_TAMPERED_DB_UPLOAD" ||
              l.actionType === "LOGIN_FAILED_LOCKOUT";
            return (
              <div
                key={l.id}
                className={`p-4 flex items-start justify-between gap-4 ${
                  isSecurity ? "bg-rose-50/50" : ""
                }`}
              >
                <div className="space-y-1.5 min-w-0">
                  <div className="flex flex-wrap items-center gap-2">
                    <Badge variant={isSecurity ? "danger" : "info"}>{l.actionType}</Badge>
                    {l.entityType && (
                      <span className="text-[11px] font-mono text-slate-400">{l.entityType}</span>
                    )}
                    {l.actorName && (
                      <div className="inline-flex items-center gap-1.5 pl-1 pr-2 py-0.5 rounded-full bg-slate-100 text-[11px] font-medium text-slate-700">
                        <UserAvatar name={l.actorName} size="sm" />
                        <span>{l.actorName}</span>
                        {l.actorRole && (
                          <span className="text-[10px] text-slate-400 uppercase">
                            ({l.actorRole})
                          </span>
                        )}
                      </div>
                    )}
                  </div>
                  <p className="text-xs font-medium text-slate-800">{l.description}</p>
                </div>
                <span className="text-[11px] text-slate-400 tabular-nums shrink-0">
                  {formatDateTime(l.timestamp)}
                </span>
              </div>
            );
          })}
        </div>
      )}
    </div>
  );
};
