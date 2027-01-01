import { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import { applyDocumentDir, applyTheme } from "@avaflow/ui";
import { useSettings } from "./stores/settings";
import { isTauri } from "./lib/tauri";
import Onboarding from "./views/Onboarding";
import Dictate from "./views/Dictate";
import Capsule from "./views/Capsule";
import Studio from "./views/Studio";
import HistoryView from "./views/HistoryView";
import ModelsView from "./views/ModelsView";
import SettingsView from "./views/SettingsView";

type View = "dictate" | "studio" | "history" | "models" | "settings";

const ICONS: Record<View, string> = {
  dictate: "🎙️",
  studio: "🎬",
  history: "🗂️",
  models: "🧠",
  settings: "⚙️",
};

export default function App() {
  const { t } = useTranslation();
  const [view, setView] = useState<View>("dictate");
  const [hasCatalog, setHasCatalog] = useState(true);
  const [isCapsule, setIsCapsule] = useState(false);

  // the floating capsule window renders only the capsule
  useEffect(() => {
    void (async () => {
      try {
        const { getCurrentWebviewWindow } = await import("@tauri-apps/api/webviewWindow");
        setIsCapsule(getCurrentWebviewWindow().label === "capsule");
      } catch { /* not in Tauri */ }
    })();
  }, []);

  const settings = useSettings();

  // keep <html> dir/lang/theme in sync with settings
  useEffect(() => {
    applyDocumentDir(settings.uiLanguage);
    applyTheme(settings.theme, settings.accent);
  }, [settings.uiLanguage, settings.theme, settings.accent]);

  // catalog sanity check (light) — if backend reports nothing installed,
  // nudge first-run users through onboarding
  useEffect(() => {
    if (!isTauri()) return;
    void import("./lib/tauri").then(({ catalogList }) =>
      catalogList()
        .then((c) => setHasCatalog(c.packs.some((p) => p.installed)))
        .catch(() => setHasCatalog(false)),
    );
  }, []);

  if (isCapsule) return <Capsule />;

  if (!settings.onboarded && isTauri()) {
    return <Onboarding onDone={() => settings.setOnboarded(true)} />;
  }

  return (
    <div className="flex h-full w-full bg-[var(--bg)] text-[var(--text)]">
      {/* Slim left rail (desktop) / bottom bar (mobile) */}
      <nav
        className="fixed inset-x-0 bottom-0 z-20 flex border-t border-[var(--border)] bg-[var(--surface)]/90 backdrop-blur md:static md:h-full md:w-16 md:flex-col md:border-e md:border-t-0 md:py-3"
        aria-label={t("common.appName")}
      >
        {(Object.keys(ICONS) as View[]).map((v) => (
          <button
            key={v}
            onClick={() => setView(v)}
            aria-current={view === v}
            title={t(`nav.${v}`)}
            className="flex flex-1 flex-col items-center justify-center gap-0.5 py-2 text-[11px] transition-colors md:flex-none md:py-3"
            style={{ color: view === v ? "var(--accent)" : "var(--text-secondary)" }}
          >
            <span className="text-lg leading-none">{ICONS[v]}</span>
            <span className="hidden md:inline">{t(`nav.${v}`)}</span>
          </button>
        ))}
      </nav>

      {/* Workspace */}
      <main className="flex min-w-0 flex-1 flex-col pb-14 md:pb-0">
        {view === "dictate" && <Dictate />}
        {view === "studio" && <Studio />}
        {view === "history" && <HistoryView />}
        {view === "models" && <ModelsView needPack={!hasCatalog} />}
        {view === "settings" && <SettingsView />}
      </main>
    </div>
  );
}
