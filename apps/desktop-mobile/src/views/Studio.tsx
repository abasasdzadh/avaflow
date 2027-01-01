import { useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { Button, StaticWaveform, Badge, Slider } from "@avaflow/ui";
import { useSettings } from "../stores/settings";
import {
  transcribeFile, pickMediaFile, saveTextFile, copyText,
  type TranscriptDto, type TranscriptWord,
} from "../lib/tauri";

/** Peaks for the waveform (computed from the file in the backend later;
 *  for now the UI derives them from word timings so seek still works). */
function peaksFromWords(words: TranscriptWord[], duration: number, bars = 160): number[] {
  if (words.length === 0 || duration <= 0) return new Array(bars).fill(0.08);
  const peaks = new Array(bars).fill(0);
  for (const w of words) {
    const a = Math.floor((w.start / duration) * bars);
    const b = Math.max(a + 1, Math.ceil((w.end / duration) * bars));
    for (let i = a; i < b && i < bars; i++) peaks[i] = Math.max(peaks[i], 0.25 + 0.5 * Math.random());
  }
  return peaks.map((p) => (p > 0 ? p : 0.06));
}

function fmtTime(s: number): string {
  const m = Math.floor(s / 60);
  const sec = Math.floor(s % 60);
  return `${m}:${String(sec).padStart(2, "0")}`;
}

export default function Studio() {
  const { t } = useTranslation();
  const settings = useSettings();
  const [path, setPath] = useState<string | null>(null);
  const [transcript, setTranscript] = useState<TranscriptDto | null>(null);
  const [progress, setProgress] = useState(0);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [position, setPosition] = useState(0);
  const exportRef = useRef<(() => Promise<void>) | null>(null);

  const duration = transcript?.words.at(-1)?.end ?? 0;

  const pick = async () => {
    const p = await pickMediaFile();
    if (p) { setPath(p); setTranscript(null); setError(null); }
  };

  const transcribe = async () => {
    if (!path) return;
    setBusy(true); setError(null); setProgress(0);
    try {
      const dto = await transcribeFile(
        { path, language: settings.engineLanguage(), beam: settings.beam, packId: settings.activePackId },
        (p) => { setProgress(p.progress); setPosition(p.position); },
      );
      setTranscript(dto);
    } catch (e) {
      setError(String(e));
    } finally {
      setBusy(false);
    }
  };

  const exportAs = (kind: "txt" | "srt" | "vtt" | "json") => {
    if (!transcript) return;
    const content = buildExport(transcript, kind);
    const name = (path?.split("/").pop() ?? "transcript").replace(/\.[^.]+$/, "") + "." + kind;
    void saveTextFile(name, content);
  };
  exportRef.current = async () => exportAs("txt");

  return (
    <div className="flex h-full flex-col gap-4 overflow-auto px-6 py-6">
      <div className="flex flex-wrap items-center justify-between gap-3">
        <h1 className="text-xl font-semibold">{t("studio.title")}</h1>
        <div className="flex items-center gap-2">
          <Button variant="secondary" onClick={pick}>{t("studio.importMedia")}</Button>
          <Button onClick={transcribe} disabled={!path || busy}>
            {busy ? t("studio.transcribing", { percent: Math.round(progress * 100) }) : t("common.finish")}
          </Button>
        </div>
      </div>

      {path && (
        <p className="truncate text-xs ltr-inline" style={{ color: "var(--text-faint)" }}>{path}</p>
      )}

      {transcript && (
        <>
          <StaticWaveform
            peaks={peaksFromWords(transcript.words, duration || 1)}
            progress={duration > 0 ? position / duration : 0}
            height={96}
            onSeek={(f) => setPosition(f * duration)}
          />
          <div className="flex items-center gap-3">
            <Slider value={duration > 0 ? (position / duration) * 100 : 0} min={0} max={100} step={0.1}
              onChange={(v) => setPosition((v / 100) * duration)}
              format={() => `${fmtTime(position)} / ${fmtTime(duration)}`} />
          </div>
          <div className="flex flex-wrap gap-2">
            {(["txt", "srt", "vtt", "json"] as const).map((k) => (
              <Button key={k} size="sm" variant="secondary" onClick={() => exportAs(k)}>
                {t("common.export")} .{k.toUpperCase()}
              </Button>
            ))}
            <Button size="sm" variant="ghost" onClick={() => void copyText(transcript.words.map((w) => w.text).join(" "))}>
              {t("common.copy")}
            </Button>
          </div>
          <div dir="auto" className="rounded-[var(--radius-lg)] border border-[var(--border)] bg-[var(--surface)] p-4">
            {transcript.words.map((w, i) => (
              <span
                key={i}
                onClick={() => setPosition(w.start)}
                title={fmtTime(w.start)}
                className="cursor-pointer text-[15px] leading-7 transition-colors hover:text-[var(--accent)]"
                style={{ color: position >= w.start && position < w.end ? "var(--accent)" : undefined }}
              >
                {(w.join || i === 0 || transcript.words[i - 1]?.join) ? "" : " "}{w.text}
              </span>
            ))}
          </div>
        </>
      )}

      {!transcript && !busy && (
        <div className="flex flex-1 flex-col items-center justify-center gap-3 text-center">
          <p className="text-sm" style={{ color: "var(--text-faint)" }}>
            {path ? t("studio.clickWordToSeek") : t("studio.noMedia")}
          </p>
          <Badge tone="neutral">{t("studio.supportedFormats")}</Badge>
        </div>
      )}

      {error && <p className="text-sm" style={{ color: "var(--danger)" }}>{error}</p>}
    </div>
  );
}

/** Minimal client-side export (matches crates/post-process formats). */
function buildExport(dto: TranscriptDto, kind: "txt" | "srt" | "vtt" | "json"): string {
  const words = dto.words;
  const dur = words.at(-1)?.end ?? 0;
  const text = words.map((w) => w.text).join(" ");
  if (kind === "txt") return text + "\n";
  if (kind === "json") {
    return JSON.stringify({ language: dto.language, duration: dur, text, words }, null, 2);
  }
  const tc = (v: number, dec: string) => {
    const ms = Math.round(v * 1000);
    const h = String(Math.floor(ms / 3_600_000)).padStart(2, "0");
    const m = String(Math.floor((ms % 3_600_000) / 60_000)).padStart(2, "0");
    const s = String(Math.floor((ms % 60_000) / 1000)).padStart(2, "0");
    const r = String(ms % 1000).padStart(3, "0");
    return `${h}:${m}:${s}${dec}${r}`;
  };
  const cues: string[] = [];
  let chunk: TranscriptWord[] = [];
  for (const w of words) {
    chunk.push(w);
    if (/[.!?۔؟。]$/.test(w.text) || chunk.length >= 12) {
      cues.push(cue(chunk, tc)); chunk = [];
    }
  }
  if (chunk.length) cues.push(cue(chunk, tc));
  const head = kind === "vtt" ? "WEBVTT\n\n" : "";
  return head + cues.join("\n") + "\n";

  function cue(chunk: TranscriptWord[], tc: (v: number, d: string) => string): string {
    const a = chunk[0]!;
    const b = chunk.at(-1)!;
    const dec = kind === "vtt" ? "." : ",";
    return `${tc(a.start, dec)} --> ${tc(b.end, dec)}\n${chunk.map((w) => w.text).join(" ")}`;
  }
}
