import { useCallback, useEffect, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { Button, Badge, LiveWaveform, StaticWaveform, formatBytes, applyTheme } from "@avaflow/ui";
import {
  loadCatalog, downloadPack, loadModels, cachedPack, type Catalog, type PackEntry,
} from "./lib/models";
import { startMic, decodeFileTo16k, type MicCapture } from "./lib/audio";
import type { AsrModels, AsrSession } from "./wasm/asr_wasm.js";

type Stage = "pick-pack" | "downloading" | "ready";
interface Word { text: string; start: number; end: number; join: boolean }

const ESSENTIAL_FA = "en-fa";

export default function App() {
  const { t, i18n } = useTranslation();
  const [catalog, setCatalog] = useState<Catalog | null>(null);
  const [stage, setStage] = useState<Stage>("pick-pack");
  const [progress, setProgress] = useState(0);
  const [error, setError] = useState<string | null>(null);
  const [models, setModels] = useState<AsrModels | null>(null);
  const [pack, setPack] = useState<PackEntry | null>(null);
  const [language, setLanguage] = useState<string>("fa");

  const [listening, setListening] = useState(false);
  const [level, setLevel] = useState(0);
  const [partial, setPartial] = useState("");
  const [finalized, setFinalized] = useState<Word[]>([]);
  const micRef = useRef<MicCapture | null>(null);
  const sessionRef = useRef<AsrSession | null>(null);

  const [jobProgress, setJobProgress] = useState<number | null>(null);
  const [fileWords, setFileWords] = useState<Word[] | null>(null);
  const [fileName, setFileName] = useState<string | null>(null);

  useEffect(() => { applyTheme("dark", "azure"); }, []);

  const fa = i18n.language.startsWith("fa");

  // load catalog + restore state on boot (reload must not lose the pack)
  useEffect(() => {
    void loadCatalog()
      .then(async (c) => {
        setCatalog(c);
        const essentials = ["silero_vad", "tinypar"];
        const cachedPackOk = await cachedPack(ESSENTIAL_FA) !== null;
        const companionsOk = (
          await Promise.all(essentials.map((id) => cachedPack(id)))
        ).every((v) => v !== null);
        if (cachedPackOk && companionsOk) {
          const entry = c.packs.find((p) => p.id === ESSENTIAL_FA);
          if (entry) {
            setPack(entry);
            setProgress(1);
            setStage("ready");
          }
        }
      })
      .catch((e) => setError(String(e)));
    return () => { void micRef.current?.stop(); };
  }, []);

  const download = useCallback(async (entry: PackEntry) => {
    setStage("downloading");
    setProgress(0);
    setError(null);
    try {
      const handle = downloadPack(entry, setProgress);
      await handle.promise;
      const essentials = catalog!.packs.filter((p) => p.id === "silero_vad" || p.id === "tinypar");
      for (const c of essentials) {
        if (!(await cachedPack(c.id))) {
          await downloadPack(c, () => {}).promise;
        }
      }
      setPack(entry);
      setStage("ready");
    } catch (e) {
      setError(String(e));
      setStage("pick-pack");
    }
  }, [catalog]);

  const bootEngine = useCallback(async () => {
    if (!pack || !catalog) return;
    setError(null);
    try {
      const companions = catalog.packs.filter((p) => p.kind !== "language-pack");
      const m = await loadModels(pack, companions);
      setModels(m);
      const langs = m.languages().map((l) => String(l));
      setLanguage(langs.includes("fa") ? "fa" : (langs[0] ?? "fa"));
    } catch (e) {
      setError(String(e));
    }
  }, [pack, catalog]);

  // ── live dictation ────────────────────────────────────────────────
  const startDictation = useCallback(async () => {
    if (!models) return;
    setError(null);
    try {
      const wasm = await import("./wasm/asr_wasm.js");
      sessionRef.current = new wasm.AsrSession(models, language, 4);
      setFinalized([]);
      setPartial("");
      micRef.current = await startMic(
        (chunk) => {
          const session = sessionRef.current;
          if (!session) return;
          const events = session.push(chunk);
          for (const ev of events) {
            const e = ev as { type: string; text?: string; words?: Word[]; language?: string };
            if (e.type === "partial" && e.text) setPartial(e.text);
            if (e.type === "finalized" && e.words) { setFinalized(e.words); setPartial(""); }
            if (e.type === "languageChanged" && e.language) setLanguage(e.language);
          }
        },
        (rms) => setLevel(Math.min(1, rms * 6)),
      );
      setListening(true);
    } catch (e) {
      setError(String(e));
    }
  }, [models, language]);

  const stopDictation = useCallback(async () => {
    setListening(false);
    try {
      const session = sessionRef.current;
      if (session) {
        for (const ev of session.finish()) {
          const e = ev as { type: string; words?: Word[] };
          if (e.type === "finalized" && e.words) setFinalized(e.words);
        }
        sessionRef.current = null;
      }
      await micRef.current?.stop();
      micRef.current = null;
    } catch { /* ignore */ }
  }, []);

  // ── file transcription (high-accuracy pass) ───────────────────────
  const transcribeFile = useCallback(async (file: File) => {
    if (!models) return;
    setError(null);
    setFileWords(null);
    setFileName(file.name);
    setJobProgress(0);
    try {
      const wasm = await import("./wasm/asr_wasm.js");
      const pcm = await decodeFileTo16k(file);
      const job = new wasm.AsrFileJob(models, language, 4, pcm.length / 16000);
      job.push_audio(pcm);
      for (;;) {
        const p = job.poll();
        if (p === null || p === undefined) break;
        setJobProgress(p);
        await new Promise((r) => setTimeout(r, 0)); // yield to UI
      }
      const words = (job.result_json() as Word[] | null) ?? [];
      setFileWords(words);
      setJobProgress(null);
    } catch (e) {
      setError(String(e));
      setJobProgress(null);
    }
  }, [models, language]);

  const text = (words: Word[] | null) =>
    (words ?? []).map((w, i) => (i === 0 || w.join || (words![i - 1]?.join ?? false) ? "" : " ") + w.text).join("");

  const exportSrt = (words: Word[]) => {
    const fmt = (v: number) => {
      const ms = Math.round(v * 1000);
      return `${String(Math.floor(ms / 3.6e6)).padStart(2, "0")}:${String(Math.floor((ms % 3.6e6) / 6e4)).padStart(2, "0")}:${String(Math.floor((ms % 6e4) / 1e3)).padStart(2, "0")},${String(ms % 1000).padStart(3, "0")}`;
    };
    const cues: string[] = [];
    let chunk: Word[] = [];
    for (const w of words) {
      chunk.push(w);
      if (/[.!?۔؟。]$/.test(w.text) || chunk.length >= 12) { cues.push(cue(chunk)); chunk = []; }
    }
    if (chunk.length) cues.push(cue(chunk));
    function cue(c: Word[]): string {
      const a = c[0]!, b = c[c.length - 1]!;
      return `${fmt(a.start)} --> ${fmt(b.end)}\n${c.map((w) => w.text).join(" ")}`;
    }
    const blob = new Blob([cues.join("\n") + "\n"], { type: "text/plain" });
    const a = document.createElement("a");
    a.href = URL.createObjectURL(blob);
    a.download = "transcript.srt";
    a.click();
  };

  const duration = fileWords?.at(-1)?.end ?? 0;

  return (
    <div className="mx-auto flex min-h-dvh max-w-3xl flex-col gap-6 px-6 py-10">
      <header className="flex flex-wrap items-center gap-3">
        <h1 className="text-2xl font-bold">{t("common.appName")}</h1>
        <Badge tone="success">{t("common.offline")}</Badge>
        <Badge tone="neutral" dir="ltr">WASM · SIMD128</Badge>
      </header>

      {error && <p className="text-sm" style={{ color: "var(--danger)" }}>{error}</p>}

      {stage === "pick-pack" && catalog && (
        <section className="rounded-[var(--radius-lg)] border border-[var(--border)] bg-[var(--surface)] p-6 shadow-[var(--shadow-card)]">
          <h2 className="mb-2 text-lg font-semibold">{t("onboarding.stepModel")}</h2>
          <p className="mb-4 text-sm" style={{ color: "var(--text-secondary)" }}>{t("web.scaffoldNote")}</p>
          <div className="flex flex-col gap-2">
            {catalog.packs
              .filter((p) => p.kind === "language-pack" && !p.optional && (p.recommended || ["fa", "en-fa", "en-es-it-pt", "en-ru-uk", "ar", "tr-az"].includes(p.id)))
              .map((p) => (
                <button key={p.id}
                  onClick={() => void download(p)}
                  className="flex items-center justify-between rounded-[var(--radius-md)] border border-[var(--border)] bg-[var(--surface-2)] px-4 py-3 text-start transition-colors hover:border-[var(--accent)]">
                  <div>
                    <div className="text-sm font-semibold" dir="auto">{fa ? p.displayNames.fa : p.displayNames.en}</div>
                    <div className="text-xs ltr-inline" style={{ color: "var(--text-faint)" }}>{p.languages.join(" + ").toUpperCase()} · {p.license}</div>
                  </div>
                  <Badge tone="neutral" dir="ltr">{formatBytes(p.sizeBytes)}</Badge>
                </button>
              ))}
          </div>
        </section>
      )}

      {stage === "downloading" && (
        <section className="rounded-[var(--radius-lg)] border border-[var(--border)] bg-[var(--surface)] p-6 text-center shadow-[var(--shadow-card)]">
          <div className="mx-auto mb-4 h-2 w-full max-w-xs overflow-hidden rounded-full" style={{ background: "var(--surface-3)" }}>
            <div className="h-full rounded-full transition-all" style={{ width: `${Math.round(progress * 100)}%`, background: "var(--accent)" }} />
          </div>
          <p className="text-sm">{t("studio.transcribing", { percent: Math.round(progress * 100) })}</p>
        </section>
      )}

      {stage === "ready" && !models && (
        <section className="rounded-[var(--radius-lg)] border border-[var(--border)] bg-[var(--surface)] p-6 text-center shadow-[var(--shadow-card)]">
          <Badge tone="success" dir="ltr">{pack?.id}</Badge>
          <div className="mt-4">
            <Button size="lg" onClick={() => void bootEngine()}>{t("models.activate")}</Button>
          </div>
        </section>
      )}

      {stage === "ready" && models && (
        <>
          <section className="rounded-[var(--radius-lg)] border border-[var(--border)] bg-[var(--surface)] p-6 shadow-[var(--shadow-card)]">
            <div className="mb-3 flex items-center justify-between">
              <h2 className="text-lg font-semibold">{t("dictate.title")}</h2>
              <Badge tone="accent" dir="ltr">{language.toUpperCase()}</Badge>
            </div>
            <LiveWaveform level={level} active={listening} height={80} />
            <div dir="auto" className="mt-3 min-h-20 whitespace-pre-wrap break-words text-[15px] leading-7">
              {finalized.length > 0 && <span>{text(finalized)} </span>}
              {partial && <span style={{ color: "var(--text-secondary)" }}>{partial}</span>}
              {!partial && finalized.length === 0 && (
                <span style={{ color: "var(--text-faint)" }}>{listening ? t("dictate.listening") : t("dictate.tapToRecord")}</span>
              )}
            </div>
            <div className="mt-4 flex gap-2">
              {!listening ? (
                <Button size="lg" onClick={() => void startDictation()}>● {t("dictate.tapToRecord")}</Button>
              ) : (
                <>
                  <Button size="lg" style={{ background: "var(--danger)", color: "#fff" }} onClick={() => void stopDictation()}>■ {t("common.finish")}</Button>
                  <Button size="lg" variant="ghost" onClick={() => void navigator.clipboard.writeText(text(finalized))}>{t("common.copy")}</Button>
                </>
              )}
            </div>
          </section>

          <section className="rounded-[var(--radius-lg)] border border-[var(--border)] bg-[var(--surface)] p-6 shadow-[var(--shadow-card)]">
            <h2 className="mb-3 text-lg font-semibold">{t("studio.title")}</h2>
            <label className="inline-block cursor-pointer rounded-[var(--radius-md)] border border-[var(--border)] bg-[var(--surface-2)] px-4 py-2 text-sm">
              {t("studio.importMedia")}
              <input className="hidden" type="file" accept="audio/*,video/*"
                onChange={(e) => e.target.files?.[0] && void transcribeFile(e.target.files[0])} />
            </label>
            {jobProgress !== null && (
              <div className="mt-3">
                <div className="h-2 w-full overflow-hidden rounded-full" style={{ background: "var(--surface-3)" }}>
                  <div className="h-full rounded-full" style={{ width: `${Math.round(jobProgress * 100)}%`, background: "var(--accent)" }} />
                </div>
                <p className="mt-1 text-xs">{t("studio.transcribing", { percent: Math.round(jobProgress * 100) })}</p>
              </div>
            )}
            {fileWords && fileWords.length > 0 && (
              <div className="mt-4">
                <StaticWaveform peaks={fileWords.map((w) => 0.2 + 0.4 * Math.abs(Math.sin(w.start * 3)))}
                  progress={duration > 0 ? 0 : 0} height={72} />
                <p dir="auto" className="mt-3 whitespace-pre-wrap break-words text-[14.5px] leading-7">{text(fileWords)}</p>
                <div className="mt-3 flex gap-2">
                  <Button size="sm" variant="secondary" onClick={() => exportSrt(fileWords)}>.srt</Button>
                  <Button size="sm" variant="ghost" onClick={() => void navigator.clipboard.writeText(text(fileWords))}>{t("common.copy")}</Button>
                </div>
              </div>
            )}
            {fileName && <p className="mt-2 text-xs ltr-inline" style={{ color: "var(--text-faint)" }}>{fileName}</p>}
          </section>
        </>
      )}

      <footer className="pt-6 text-center text-xs" style={{ color: "var(--text-faint)" }}>
        {t("common.tagline")} · Apache-2.0
      </footer>
    </div>
  );
}
