import type { ReactNode } from "react";

type Tone = "neutral" | "accent" | "success" | "danger" | "warn";

interface Props {
  tone?: Tone;
  children: ReactNode;
  dir?: "ltr" | "rtl" | "auto";
}

const tones: Record<Tone, React.CSSProperties> = {
  neutral: { background: "var(--surface-3)", color: "var(--text-secondary)" },
  accent: { background: "var(--accent-soft)", color: "var(--accent)" },
  success: { background: "rgb(48 164 108 / 0.14)", color: "var(--success)" },
  danger: { background: "rgb(229 72 77 / 0.14)", color: "var(--danger)" },
  warn: { background: "rgb(224 155 0 / 0.14)", color: "#e09b00" },
};

export function Badge({ tone = "neutral", children, dir }: Props) {
  return (
    <span
      dir={dir}
      style={{
        display: "inline-flex",
        alignItems: "center",
        padding: "3px 9px",
        borderRadius: "var(--radius-pill)",
        fontSize: 11.5,
        fontWeight: 600,
        letterSpacing: 0.2,
        ...tones[tone],
      }}
    >
      {children}
    </span>
  );
}
