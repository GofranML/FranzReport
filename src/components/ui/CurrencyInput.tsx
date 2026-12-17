import React from "react";

interface CurrencyInputProps {
  label?: string;
  value: number;
  onChange: (val: number) => void;
  placeholder?: string;
  required?: boolean;
  quickFillLabel?: string;
  quickFillValue?: number;
}

export const CurrencyInput: React.FC<CurrencyInputProps> = ({
  label,
  value,
  onChange,
  placeholder = "0",
  required = false,
  quickFillLabel,
  quickFillValue,
}) => {
  const formatted = value > 0 ? new Intl.NumberFormat("id-ID").format(value) : "";

  const handleChange = (e: React.ChangeEvent<HTMLInputElement>) => {
    const digits = e.target.value.replace(/\D/g, "");
    onChange(digits ? parseInt(digits, 10) : 0);
  };

  return (
    <div>
      {label && (
        <div className="flex items-center justify-between mb-1">
          <label className="block text-xs font-semibold text-slate-700">
            {label} {required && <span className="text-rose-500">*</span>}
          </label>
          {quickFillLabel && quickFillValue !== undefined && (
            <button
              type="button"
              onClick={() => onChange(quickFillValue)}
              className="text-[11px] font-medium text-blue-600 hover:text-blue-700 hover:underline"
            >
              {quickFillLabel}
            </button>
          )}
        </div>
      )}
      <div className="relative">
        <span className="absolute left-3 top-1/2 -translate-y-1/2 text-xs font-semibold text-slate-400 select-none">
          Rp
        </span>
        <input
          type="text"
          inputMode="numeric"
          value={formatted}
          onChange={handleChange}
          placeholder={placeholder}
          className="w-full pl-9 pr-3 py-2 text-xs font-medium text-slate-900 tabular-nums bg-white border border-slate-300 rounded-lg focus:outline-none focus:ring-2 focus:ring-blue-500 focus:border-blue-500"
        />
      </div>
    </div>
  );
};
