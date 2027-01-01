//! i18n bootstrap — fa (RTL) and en complete; ar/tr/de/ru starters fall back to en.
import i18next, { type i18n as I18n } from "i18next";
import { initReactI18next } from "react-i18next";

import en from "./locales/en.json";
import fa from "./locales/fa.json";
import ar from "./locales/ar.json";
import tr from "./locales/tr.json";
import de from "./locales/de.json";
import ru from "./locales/ru.json";

export const RTL_LANGS = ["fa", "ar"] as const;

export type UiLanguage = "en" | "fa" | "ar" | "tr" | "de" | "ru";

export const LANGUAGES: { code: UiLanguage; name: string; native: string; rtl: boolean }[] = [
  { code: "en", name: "English", native: "English", rtl: false },
  { code: "fa", name: "Persian", native: "فارسی", rtl: true },
  { code: "ar", name: "Arabic", native: "العربية", rtl: true },
  { code: "tr", name: "Turkish", native: "Türkçe", rtl: false },
  { code: "de", name: "German", native: "Deutsch", rtl: false },
  { code: "ru", name: "Russian", native: "Русский", rtl: false },
];

export const resources = {
  en: { translation: en },
  fa: { translation: fa },
  ar: { translation: ar },
  tr: { translation: tr },
  de: { translation: de },
  ru: { translation: ru },
} as const;

export function isRtl(lang: string): boolean {
  return (RTL_LANGS as readonly string[]).includes(lang.split("-")[0] ?? "");
}

/// Detect the best default language from navigator/system locales.
export function detectLanguage(): UiLanguage {
  const candidates: string[] =
    typeof navigator !== "undefined"
      ? [...navigator.languages ?? [], navigator.language ?? ""]
      : ["en"];
  for (const c of candidates) {
    const base = (c ?? "").split("-")[0]?.toLowerCase() ?? "";
    if (base === "fa") return "fa";
    if (base === "ar") return "ar";
    if (base === "tr") return "tr";
    if (base === "de") return "de";
    if (base === "ru") return "ru";
    if (base === "en") return "en";
  }
  return "en";
}

export function dirFor(lang: string): "rtl" | "ltr" {
  return isRtl(lang) ? "rtl" : "ltr";
}

/** Init i18next once (idempotent). `initial` overrides detection. */
export function initI18n(initial?: UiLanguage): I18n {
  if (!i18next.isInitialized) {
    void i18next.use(initReactI18next).init({
      resources,
      lng: initial ?? detectLanguage(),
      fallbackLng: "en",
      interpolation: { escapeValue: false },
      returnEmptyString: false,
    });
  } else if (initial) {
    void i18next.changeLanguage(initial);
  }
  return i18next;
}

/** Apply dir + lang attributes to <html> (RTL correctness). */
export function applyDocumentDir(lang: string): void {
  if (typeof document === "undefined") return;
  document.documentElement.lang = lang;
  document.documentElement.dir = dirFor(lang);
}
