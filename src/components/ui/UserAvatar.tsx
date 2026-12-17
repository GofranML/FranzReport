import React from "react";

interface UserAvatarProps {
  name: string;
  seed?: string;
  size?: "sm" | "md" | "lg";
}

const PALETTES = [
  "bg-blue-600 text-white",
  "bg-emerald-600 text-white",
  "bg-indigo-600 text-white",
  "bg-slate-700 text-white",
  "bg-amber-600 text-white",
  "bg-cyan-600 text-white",
];

function getInitials(name: string): string {
  const parts = name.trim().split(/\s+/).filter(Boolean);
  if (parts.length === 0) return "U";
  if (parts.length === 1) return parts[0].slice(0, 2).toUpperCase();
  return (parts[0][0] + parts[parts.length - 1][0]).toUpperCase();
}

function getColorClass(seed: string): string {
  let hash = 0;
  for (let i = 0; i < seed.length; i++) {
    hash = (hash * 31 + seed.charCodeAt(i)) >>> 0;
  }
  return PALETTES[hash % PALETTES.length];
}

export const UserAvatar: React.FC<UserAvatarProps> = ({ name, seed, size = "md" }) => {
  const initials = getInitials(name);
  const color = getColorClass(seed || name);
  const sizeClass =
    size === "sm"
      ? "w-7 h-7 text-[10px]"
      : size === "lg"
      ? "w-14 h-14 text-lg"
      : "w-9 h-9 text-xs";

  return (
    <div
      className={`${sizeClass} ${color} rounded-full flex items-center justify-center font-bold shrink-0 select-none`}
      title={name}
    >
      {initials}
    </div>
  );
};
