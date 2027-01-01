import { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import { Button, Toggle, Slider, Badge, type ThemeName, type AccentName, type UiLanguage, LANGUAGES } from "@avaflow/ui";
import { useSettings, type SpeechPreset, type SpokenPunct } from "../stores/settings";
import {
  hotwordsList, hotwordAdd, hotwordDelete, hotwordToggle, historyClear, isTauri,
} from "../lib/tauri";

function Section({ title, children }: { title: string; children: React.ReactNode }) {
  return (
    <section className="rounded-[var(--radius-lg)] border border-[var(--border)] bg-[var(--surface)] p-5 shadow-[var(--shadow-card)]">
      <h2 className="mb-3 text-xs font-semibold uppercase tracking-wider" style={{ color: "var(--text-secondary)" }}>
        {title}
      </h2>
      <div className="flex flex-col gap-2">{children}</div>
    </section>
  );
}

function Choice<T extends string>({ value, options, onChange, dir }: {
  value: T;
  options: { key: T; label: string }[];
  onChange: (v: T) => void;
  dir?: "auto" | "ltr" | "rtl";
}) {
  return (
    <div className="flex flex-wrap gap-2">
      {options.map((o) => (
        <button key={o.key}
          onClick={() => onChange(o.key)}
          dir={dir}
          className="rounded-[var(--radius-md)] border px-3.5 py-1.5 text-[13px] transition-colors"
          style={{
            borderColor: value === o.key ? "var(--accent)" : "var(--border)",
            background: value === o.key ? "var(--accent-soft)" : "transparent",
            color: value === o.key ? "var(--accent)" : "var(--text-secondary)",
          }}>
          {o.label}
        </button>
      ))}
    </div>
  );
}

export default function SettingsView() {
  const { t, i18n } = useTranslation();
  const s = useSettings();
  const [hotwords, setHotwords] = useState<{ id: number; phrase: string; weight: number; enabled: boolean }[]>([]);
  const [newHotword, setNewHotword] = useState("");

  const loadHotwords = async () => {
    if (!isTauri()) return;
    try { setHotwords(await hotwordsList()); } catch { /* backend unavailable */ }
  };
  useEffect(() => { void loadHotwords(); }, []);

  const addHw = async () => {
    if (!newHotword.trim()) return;
    await hotwordAdd(newHotword.trim());
    setNewHotword("");
    void loadHotwords();
  };

  const changeLanguage = async (code: UiLanguage) => {
    s.set("uiLanguage", code);
    await i18n.changeLanguage(code);
    // applyDocumentDir handled by App effect
  };

  return (
    <div className="mx-auto flex h-full w-full max-w-3xl flex-col gap-4 overflow-auto px-6 py-6">
      <h1 className="text-xl font-semibold">{t("settings.title")}</h1>

      <Section title={t("settings.appearance")}>
        <div className="text-sm">{t("settings.theme")}</div>
        <Choice<ThemeName>
          value={s.theme}
          onChange={(v) => s.set("theme", v)}
          options={[
            { key: "light", label: t("settings.themeLight") },
            { key: "dark", label: t("settings.themeDark") },
            { key: "amoled", label: t("settings.themeAmoled") },
            { key: "system", label: t("settings.themeSystem") },
          ]}
        />
        <div className="mt-2 text-sm">{t("settings.accent")}</div>
        <Choice<AccentName>
          value={s.accent}
          onChange={(v) => s.set("accent", v)}
          options={[
            { key: "azure", label: t("settings.accentAzure") },
            { key: "emerald", label: t("settings.accentEmerald") },
            { key: "violet", label: t("settings.accentViolet") },
          ]}
        />
        <div className="mt-2 text-sm">{t("settings.language")}</div>
        <Choice<UiLanguage>
          value={s.uiLanguage}
          onChange={(v) => void changeLanguage(v)}
          options={LANGUAGES.map((l) => ({ key: l.code, label: l.native }))}
        />
      </Section>

      <Section title={t("settings.speech")}>
        <div className="text-sm">{t("settings.speechPreset")}</div>
        <Choice<SpeechPreset>
          value={s.preset}
          onChange={(v) => {
            s.set("preset", v);
            if (v === "fa-en") s.set("activePackId", s.activePackId ?? "en-fa");
          }}
          options={[
            { key: "fa-en", label: t("settings.presetFaEn") },
            { key: "en", label: t("settings.presetEn") },
            { key: "auto", label: t("settings.presetAuto") },
          ]}
        />
        <Slider label={t("settings.vadSensitivity")} value={s.vadSensitivity} min={0} max={100}
          onChange={(v) => s.set("vadSensitivity", v)} format={(v) => `${v}%`} />
        <Slider label={t("settings.hotkeys")} value={s.beam} min={1} max={8}
          onChange={(v) => s.set("beam", v)} format={(v) => `beam ${v}`} />
        <div className="mt-2 flex items-center gap-2">
          <input
            value={newHotword}
            onChange={(e) => setNewHotword(e.target.value)}
            onKeyDown={(e) => e.key === "Enter" && void addHw()}
            placeholder={t("settings.hotwordsHint")}
            className="flex-1 rounded-[var(--radius-md)] border border-[var(--border)] bg-[var(--surface-2)] px-3 py-2 text-sm outline-none"
            dir="auto"
          />
          <Button size="sm" onClick={addHw}>{t("settings.addHotword")}</Button>
        </div>
        <div className="flex flex-wrap gap-2">
          {hotwords.map((h) => (
            <span key={h.id}
              className="flex items-center gap-1.5 rounded-[var(--radius-pill)] border px-3 py-1 text-[13px]"
              style={{ borderColor: h.enabled ? "var(--accent)" : "var(--border)", opacity: h.enabled ? 1 : 0.5 }}>
              <button onClick={() => void hotwordToggle(h.id, !h.enabled).then(loadHotwords)} dir="auto">{h.phrase}</button>
              <button style={{ color: "var(--danger)" }} onClick={() => void hotwordDelete(h.id).then(loadHotwords)}>×</button>
            </span>
          ))}
        </div>
      </Section>

      <Section title={t("settings.cleanup")}>
        <Toggle label={t("settings.persianChars")} checked={s.persianChars} onChange={(v) => s.set("persianChars", v)} />
        <Toggle label={t("settings.zwnj")} checked={s.zwnj} onChange={(v) => s.set("zwnj", v)} />
        <Toggle label={t("settings.persianDigits")} checked={s.persianDigits} onChange={(v) => s.set("persianDigits", v)} />
        <div className="mt-1 text-sm">{t("settings.spokenPunctuation")}</div>
        <Choice<SpokenPunct>
          value={s.spokenPunct}
          onChange={(v) => s.set("spokenPunct", v)}
          options={[
            { key: "off", label: "—" },
            { key: "fa", label: t("settings.spokenFa") },
            { key: "en", label: t("settings.spokenEn") },
            { key: "auto", label: t("settings.presetAuto") },
          ]}
        />
      </Section>

      <Section title={t("settings.privacy")}>
        <Toggle label={t("settings.incognito")} hint={t("settings.incognitoHint")}
          checked={s.privacy === "incognito"}
          onChange={(v) => s.set("privacy", v ? "incognito" : "private")} />
        <Button size="sm" variant="danger" onClick={() => void historyClear()}>
          {t("settings.clearHistory")}
        </Button>
      </Section>

      <Section title={t("settings.network")}>
        <label className="text-sm" htmlFor="proxy">{t("settings.proxy")}</label>
        <input id="proxy" value={s.proxy} dir="ltr"
          onChange={(e) => s.set("proxy", e.target.value)}
          placeholder="http://127.0.0.1:8080"
          className="rounded-[var(--radius-md)] border border-[var(--border)] bg-[var(--surface-2)] px-3 py-2 font-mono text-sm outline-none" />
        <p className="text-xs" style={{ color: "var(--text-faint)" }}>{t("settings.proxyHint")}</p>
        <label className="mt-2 text-sm" htmlFor="mirror">{t("settings.mirror")}</label>
        <input id="mirror" value={s.mirror} dir="ltr"
          onChange={(e) => s.set("mirror", e.target.value)}
          placeholder="https://hf-mirror.example.com"
          className="rounded-[var(--radius-md)] border border-[var(--border)] bg-[var(--surface-2)] px-3 py-2 font-mono text-sm outline-none" />
      </Section>

      <Section title={t("settings.about")}>
        <div className="flex items-center gap-2">
          <Badge tone="accent">v0.1.0</Badge>
          <Badge tone="neutral" dir="ltr">Apache-2.0</Badge>
          <Badge tone="success">{t("common.offline")}</Badge>
        </div>
      </Section>
    </div>
  );
}
