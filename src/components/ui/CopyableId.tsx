import React, { useState } from "react";
import { Check, Copy } from "lucide-react";

export const CopyableId: React.FC<{ value: string }> = ({ value }) => {
  const [copied, setCopied] = useState(false);

  const handleCopy = (e: React.MouseEvent) => {
    e.stopPropagation();
    navigator.clipboard.writeText(value);
    setCopied(true);
    setTimeout(() => setCopied(false), 1500);
  };

  return (
    <button
      type="button"
      onClick={handleCopy}
      title="Klik untuk menyalin ID"
      className="inline-flex items-center gap-1.5 font-mono text-xs font-semibold text-slate-800 hover:text-blue-600 group transition-colors"
    >
      <span>{value}</span>
      {copied ? (
        <Check className="w-3 h-3 text-emerald-600" />
      ) : (
        <Copy className="w-3 h-3 text-slate-300 group-hover:text-blue-500" />
      )}
    </button>
  );
};
