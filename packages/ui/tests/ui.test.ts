import { describe, expect, it } from "vitest";
import { formatDuration, formatBytes, languageList } from "../src/utils/format";
import { isRtl, dirFor, detectLanguage, LANGUAGES } from "../src/i18n";
import en from "../src/i18n/locales/en.json";
import fa from "../src/i18n/locales/fa.json";
import ar from "../src/i18n/locales/ar.json";
import tr from "../src/i18n/locales/tr.json";
import de from "../src/i18n/locales/de.json";
import ru from "../src/i18n/locales/ru.json";
import { resolveTheme } from "../src/theme/store";

describe("format", () => {
  it("formats durations", () => {
    expect(formatDuration(0)).toBe("0:00");
    expect(formatDuration(81.4)).toBe("1:21");
    expect(formatDuration(3661)).toBe("1:01:01");
  });
  it("formats bytes", () => {
    expect(formatBytes(0)).toBe("0 MB");
    expect(formatBytes(35_815_690)).toBe("35.8 MB");
    expect(formatBytes(360_000_000)).toBe("360 MB");
    expect(formatBytes(1_500_000_000)).toBe("1.5 GB");
  });
  it("joins language codes", () => {
    expect(languageList(["en", "fa"])).toBe("EN + FA");
  });
});

describe("i18n", () => {
  it("detects RTL languages", () => {
    expect(isRtl("fa")).toBe(true);
    expect(isRtl("ar")).toBe(true);
    expect(isRtl("en")).toBe(false);
    expect(isRtl("fa-IR")).toBe(true);
    expect(dirFor("fa")).toBe("rtl");
    expect(dirFor("en")).toBe("ltr");
  });
  it("has all six locales with valid JSON structure", () => {
    const locales = { en, fa, ar, tr, de, ru };
    for (const [name, data] of Object.entries(locales)) {
      expect(data, name).toBeTruthy();
      expect(data.common?.appName, name).toBeTruthy();
      expect(Object.keys(data.nav ?? {}), name).toHaveLength(5);
    }
  });
  it("fa translations differ from en (actually translated)", () => {
    expect(fa.nav.dictate).not.toBe(en.nav.dictate);
    expect(fa.settings.theme).not.toBe(en.settings.theme);
  });
  it("detectLanguage maps browser locales", () => {
    expect(LANGUAGES).toHaveLength(6);
    expect(detectLanguage()).toBeTruthy();
  });
});

describe("theme", () => {
  it("resolves system to light or dark", () => {
    const t = resolveTheme("system");
    expect(["light", "dark"]).toContain(t);
  });
  it("passes through explicit themes", () => {
    expect(resolveTheme("amoled")).toBe("amoled");
    expect(resolveTheme("light")).toBe("light");
  });
});
