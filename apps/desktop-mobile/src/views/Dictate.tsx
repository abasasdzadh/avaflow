import { useEffect, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { Button, LiveWaveform, Badge } from "@avaflow/ui";
import { useSettings } from "../stores/settings";
import { dictateStart, dictateStop, dictateCancel, isTauri, historyAdd } from "../lib/tauri";

interface PartialState {
  text: string;
  finalized: string;
  level: number;
}

/**
 * Dictate view — live streaming transcription.
 * The Rust side owns the mic + engine; this view renders partial text,
 * the waveform, and inserts the finalized text (via the backend clipboard
 * injection for system-wide dictation in Phase 4).
 */
export default function Dictate() {
  const { t } = useTranslation();
  const settings = useSettings();
  const [state, setState] = useState<PartialState>({ text: "", finalized: "", level: 0 });
  const [running, setRunning] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const finalTextRef = useRef("");

  const start = async () => {
    if (!isTauri()) {
      setError("Dictation needs the desktop app (Tauri).");
      return;
    }
    setError(null);
    try {
      await dictateStart(settings.engineLanguage(), settings.beam, undefined, settings.activePackId);
      setRunning(true);
    } catch (e) {
      setError(String(e));
    }
  };

  const stop = async () => {
    try {
      const text = await dictateStop();
      finalTextRef.current = text;
      setState((s) => ({ ...s, finalized: text }));
      if (text.trim() && settings.privacy === "private") {
        void historyAdd(text, settings.engineLanguage(), settings.activePackId, 0, "dictation");
      }
    } finally {
      setRunning(false);
    }
  };

  const cancel = async () => {
    if (isTauri()) void dictateCancel();
    setRunning(false);
    setState({ text: "", finalized: "", level: 0 });
  };

  // Esc (local + global hotkey) cancels an active session
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Escape" && running) void cancel();
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [running]);

  // global hotkeys: Ctrl+Space toggles, Esc cancels (fired from Rust)
  useEffect(() => {
    if (!isTauri()) return;
    let un1: (() => void) | null = null;
    let un2: (() => void) | null = null;
    void (async () => {
      const { listen } = await import("@tauri-apps/api/event");
      un1 = await listen("hotkey-toggle-dictation", () => {
        setRunning((r) => {
          if (r) { void stop(); } else { void start(); }
          return !r;
        });
      });
      un2 = await listen("hotkey-cancel-dictation", () => {
        setRunning((r) => {
          if (r) void cancel();
          return false;
        });
      });
    })();
    return () => { un1?.(); un2?.(); };
    // handlers are stable across renders (state via setRunning(fn))
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  // listen for the backend's dictation-event stream (drives in-app UI too)
  useEffect(() => {
    if (!isTauri()) return;
    let un: (() => void) | null = null;
    void (async () => {
      const { listen } = await import("@tauri-apps/api/event");
      un = await listen<{
        type: string;
        text?: string;
        level?: number;
        words?: { text: string; start: number; end: number; join: boolean }[];
      }>("dictate-event", (e) => {
        const p = e.payload;
        setState((s) => ({
          text: p.type === "partial" ? (p.text ?? s.text) : s.text,
          finalized:
            p.type === "final" ? (p.text ?? s.finalized) : s.finalized,
          level: p.level ?? s.level,
        }));
        if (p.type === "final" || p.type === "cancelled" || p.type === "empty") {
          setRunning(false);
        }
      });
    })();
    return () => { un?.(); };
  }, []);

  const lang = settings.engineLanguage();

  return (
    <div className="flex h-full flex-col items-center justify-center gap-6 px-6 py-10">
      <div className="flex items-center gap-2">
        <h1 className="text-xl font-semibold">{t("dictate.title")}</h1>
        <Badge tone="neutral">{lang ? lang.toUpperCase() : t("dictate.autoDetect")}</Badge>
        <Badge tone={settings.preset === "auto" ? "accent" : "neutral"}>
          {settings.preset === "auto" ? t("dictate.autoDetect") : t("dictate.modeStreaming")}
        </Badge>
      </div>

      <div className="w-full max-w-2xl">
        <LiveWaveform level={state.level} active={running} height={96} />
      </div>

      <div
        className="min-h-40 w-full max-w-2xl rounded-[var(--radius-lg)] border border-[var(--border)] bg-[var(--surface)] p-5 shadow-[var(--shadow-card)]"
        dir="auto"
      >
        <p className="whitespace-pre-wrap break-words text-[15px] leading-7">
          {state.finalized && <span style={{ color: "var(--text)" }}>{state.finalized} </span>}
          {state.text && <span style={{ color: "var(--text-secondary)" }}>{state.text}</span>}
          {!state.text && !state.finalized && (
            <span style={{ color: "var(--text-faint)" }}>
              {running ? t("dictate.listening") : t("dictate.pressToTalk")}
            </span>
          )}
        </p>
      </div>

      {error && <p className="text-sm" style={{ color: "var(--danger)" }}>{error}</p>}

      <div className="flex items-center gap-3">
        {!running ? (
          <Button size="lg" onClick={start} className="min-w-40">
            ● {t("dictate.tapToRecord")}
          </Button>
        ) : (
          <>
            <Button size="lg" onClick={stop} style={{ background: "var(--danger)", color: "#fff" }}>
              ■ {t("common.finish")}
            </Button>
            <Button size="lg" variant="ghost" onClick={cancel}>
              {t("common.cancel")} <span className="ltr-inline">Esc</span>
            </Button>
          </>
        )}
      </div>

      {running && <p className="text-xs" style={{ color: "var(--text-faint)" }}>{t("dictate.cancelHint")}</p>}
    </div>
  );
}
