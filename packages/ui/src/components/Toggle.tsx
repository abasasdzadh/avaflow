import { useId } from "react";

interface Props {
  checked: boolean;
  onChange: (v: boolean) => void;
  label?: string;
  hint?: string;
  disabled?: boolean;
}

/** Calm switch — Telegram-style pill. */
export function Toggle({ checked, onChange, label, hint, disabled }: Props) {
  const id = useId();
  return (
    <div style={{ display: "flex", alignItems: "flex-start", gap: 12, padding: "6px 0" }}>
      <button
        id={id}
        type="button"
        role="switch"
        aria-checked={checked}
        aria-label={label}
        disabled={disabled}
        onClick={() => onChange(!checked)}
        style={{
          flex: "0 0 auto",
          width: 44,
          height: 26,
          borderRadius: "var(--radius-pill)",
          border: "1px solid var(--border)",
          background: checked ? "var(--accent)" : "var(--surface-3)",
          position: "relative",
          cursor: disabled ? "not-allowed" : "pointer",
          transition: "background var(--dur-med) var(--ease-out)",
          opacity: disabled ? 0.5 : 1,
        }}
      >
        <span
          style={{
            position: "absolute",
            top: 3,
            insetInlineStart: checked ? 21 : 3,
            width: 18,
            height: 18,
            borderRadius: "50%",
            background: checked ? "var(--accent-text)" : "var(--text-secondary)",
            transition: "inset-inline-start var(--dur-med) var(--ease-out)",
          }}
        />
      </button>
      {(label || hint) && (
        <div style={{ display: "flex", flexDirection: "column", gap: 2 }}>
          {label && (
            <label htmlFor={id} style={{ fontSize: 14, color: "var(--text)", cursor: "pointer" }}>
              {label}
            </label>
          )}
          {hint && <span style={{ fontSize: 12.5, color: "var(--text-secondary)" }}>{hint}</span>}
        </div>
      )}
    </div>
  );
}
