import { useId } from "react";

interface Props {
  value: number;
  min: number;
  max: number;
  step?: number;
  onChange: (v: number) => void;
  label?: string;
  format?: (v: number) => string;
}

/** Range slider with a calm track and live value label. */
export function Slider({ value, min, max, step = 1, onChange, label, format }: Props) {
  const id = useId();
  const pct = ((value - min) / (max - min)) * 100;
  return (
    <div style={{ padding: "6px 0" }}>
      {(label || format) && (
        <div style={{ display: "flex", justifyContent: "space-between", marginBottom: 6 }}>
          {label && <label htmlFor={id} style={{ fontSize: 14, color: "var(--text)" }}>{label}</label>}
          {format && <span className="ltr-inline" style={{ fontSize: 13, color: "var(--text-secondary)" }}>{format(value)}</span>}
        </div>
      )}
      <input
        id={id}
        type="range"
        min={min}
        max={max}
        step={step}
        value={value}
        onChange={(e) => onChange(Number(e.target.value))}
        style={{
          width: "100%",
          appearance: "none",
          height: 4,
          borderRadius: "var(--radius-pill)",
          background: `linear-gradient(to var(--slider-dir, right), var(--accent) ${pct}%, var(--surface-3) ${pct}%)`,
          cursor: "pointer",
        }}
      />
    </div>
  );
}
