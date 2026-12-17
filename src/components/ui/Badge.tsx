import React from "react";

type BadgeVariant = "success" | "warning" | "danger" | "info" | "neutral";

const STYLES: Record<BadgeVariant, string> = {
  success: "bg-emerald-50 text-emerald-700 border-emerald-200",
  warning: "bg-amber-50 text-amber-700 border-amber-200",
  danger: "bg-rose-50 text-rose-700 border-rose-200",
  info: "bg-blue-50 text-blue-700 border-blue-200",
  neutral: "bg-slate-100 text-slate-700 border-slate-200",
};

export const Badge: React.FC<{
  variant?: BadgeVariant;
  children: React.ReactNode;
}> = ({ variant = "neutral", children }) => (
  <span
    className={`inline-flex items-center px-2 py-0.5 rounded-md text-[11px] font-semibold border ${STYLES[variant]}`}
  >
    {children}
  </span>
);

export function statusVariant(status: string): BadgeVariant {
  switch (status) {
    case "PAID":
    case "ACTIVE":
    case "COMPLETED":
    case "NORMAL":
      return "success";
    case "PARTIAL":
    case "PENDING":
    case "PLANNED":
    case "ATTENTION":
      return "warning";
    case "UNPAID":
    case "CANCELLED":
    case "OVER_BUDGET":
    case "CRITICAL":
    case "DANGER":
      return "danger";
    case "ON_HOLD":
      return "info";
    default:
      return "neutral";
  }
}
