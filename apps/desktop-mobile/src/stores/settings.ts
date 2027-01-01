import { create } from "zustand";
import { persist } from "zustand/middleware";
import type { ThemeName, AccentName, UiLanguage } from "@avaflow/ui";

export type SpeechPreset = "fa-en" | "en" | "auto" | "custom";
export type SpokenPunct = "off" | "fa" | "en" | "auto";
export type Privacy = "private" | "incognito";

interface SettingsState {
  // first run
  onboarded: boolean;
  // appearance
  uiLanguage: UiLanguage;
  theme: ThemeName;
  accent: AccentName;
  // speech
  preset: SpeechPreset;
  activePackId: string | null;
  language: string | null; // null = auto
  vadSensitivity: number; // 0..100
  endOfTurnSilence: number; // seconds
  beam: number;
  // cleanup
  persianChars: boolean;
  zwnj: boolean;
  persianDigits: boolean;
  spokenPunct: SpokenPunct;
  // privacy
  privacy: Privacy;
  // network
  proxy: string;
  mirror: string;
  // hotwords live in the backend DB; store just a dirty flag
  hotwordsDirty: boolean;

  set: <K extends keyof SettingsState>(key: K, value: SettingsState[K]) => void;
  setOnboarded: (v: boolean) => void;
  effectiveLanguage: () => UiLanguage;
  engineLanguage: () => string | null;
}

export const useSettings = create<SettingsState>()(
  persist(
    (set, get) => ({
      onboarded: false,
      uiLanguage: "en",
      theme: "dark",
      accent: "azure",
      preset: "fa-en",
      activePackId: null,
      language: null,
      vadSensitivity: 50,
      endOfTurnSilence: 0.7,
      beam: 4,
      persianChars: true,
      zwnj: true,
      persianDigits: false,
      spokenPunct: "fa",
      privacy: "private",
      proxy: "",
      mirror: "",
      hotwordsDirty: false,

      set: (key, value) => set({ [key]: value } as Partial<SettingsState>),
      setOnboarded: (v) => set({ onboarded: v }),
      effectiveLanguage: () => get().uiLanguage,
      engineLanguage: () => {
        const s = get();
        switch (s.preset) {
          case "fa-en": return "fa";       // en-fa pack, Persian-primary; LID + streaming handles en
          case "en": return "en";
          case "auto": return null;
          case "custom": return s.language;
        }
      },
    }),
    {
      name: "avaflow-settings",
      partialize: (s) => {
        const fns = ["set", "setOnboarded", "effectiveLanguage", "engineLanguage"] as const;
        return Object.fromEntries(
          Object.entries(s).filter(([k]) => !(fns as readonly string[]).includes(k)),
        ) as Omit<SettingsState, (typeof fns)[number]>;
      },
    },
  ),
);
