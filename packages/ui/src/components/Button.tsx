import type { ButtonHTMLAttributes, ReactNode } from "react";

type Variant = "primary" | "secondary" | "ghost" | "danger";
type Size = "sm" | "md" | "lg";

interface Props extends ButtonHTMLAttributes<HTMLButtonElement> {
  variant?: Variant;
  size?: Size;
  children: ReactNode;
}

const styles: Record<Variant, React.CSSProperties> = {
  primary: {
    background: "var(--accent)",
    color: "var(--accent-text)",
    border: "1px solid transparent",
  },
  secondary: {
    background: "var(--surface-2)",
    color: "var(--text)",
    border: "1px solid var(--border)",
  },
  ghost: {
    background: "transparent",
    color: "var(--text-secondary)",
    border: "1px solid transparent",
  },
  danger: {
    background: "transparent",
    color: "var(--danger)",
    border: "1px solid var(--danger)",
  },
};

const sizes: Record<Size, React.CSSProperties> = {
  sm: { padding: "6px 12px", fontSize: 13 },
  md: { padding: "9px 18px", fontSize: 14 },
  lg: { padding: "13px 26px", fontSize: 15 },
};

export function Button({ variant = "primary", size = "md", children, style, ...rest }: Props) {
  return (
    <button
      {...rest}
      style={{
        borderRadius: "var(--radius-md)",
        fontWeight: 500,
        cursor: "pointer",
        transition: "filter var(--dur-fast) var(--ease-out), background var(--dur-fast) var(--ease-out)",
        ...styles[variant],
        ...sizes[size],
        ...style,
      }}
      onMouseEnter={(e) => { e.currentTarget.style.filter = "brightness(1.08)"; rest.onMouseEnter?.(e); }}
      onMouseLeave={(e) => { e.currentTarget.style.filter = ""; rest.onMouseLeave?.(e); }}
    >
      {children}
    </button>
  );
}
