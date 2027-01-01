//! Theme + accent store (zustand) shared by desktop, mobile and web apps.
import { create } from "zustand";
import { persist } from "zustand/middleware";

export type ThemeName = "light" | "dark" | "amoled" | "system";
export type AccentName = "azure" | "emerald" | "violet";

export type ResolvedTheme = "light" | "dark" | "amoled";

interface ThemeState {
  theme: ThemeName;
  accent: AccentName;
  setTheme: (t: ThemeName) => void;
  setAccent: (a: AccentName) => void;
}

export const useTheme = create<ThemeState>()(
  persist(
    (set) => ({
      theme: "dark",
      accent: "azure",
      setTheme: (theme) => set({ theme }),
      setAccent: (accent) => set({ accent }),
    }),
    { name: "avaflow-theme" },
  ),
);

/** Resolve "system" against the OS preference. */
export function resolveTheme(theme: ThemeName): ResolvedTheme {
  if (theme !== "system") return theme;
  if (typeof matchMedia === "undefined") return "dark";
  return matchMedia("(prefers-color-scheme: dark)").matches ? "dark" : "light";
}

/** Apply resolved theme + accent as data attributes on <html>. */
export function applyTheme(theme: ThemeName, accent: AccentName): ResolvedTheme {
  const resolved = resolveTheme(theme);
  const el = document.documentElement;
  el.dataset.theme = resolved;
  el.dataset.accent = accent;
  return resolved;
}
