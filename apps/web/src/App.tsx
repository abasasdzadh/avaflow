import { useState } from "react";
import { useTranslation } from "react-i18next";
import { Button, Badge, LiveWaveform, StaticWaveform } from "@avaflow/ui";

/**
 * AvaFlow Web (Phase 1 scaffold).
 *
 * Phase 6 wires the tinyasr WASM module (single-threaded SIMD128 — no
 * SharedArrayBuffer needed, so GitHub Pages works without COOP/COEP),
 * IndexedDB model caching, mic dictation and SRT/VTT export.
 * This scaffold establishes the design system + PWA shell.
 */
export default function App() {
  const { t } = useTranslation();
  const [level, setLevel] = useState(0);
  const [listening, setListening] = useState(false);
  const [filePeaks, setFilePeaks] = useState<number[] | null>(null);
  const [fileName, setFileName] = useState<string | null>(null);
  const [note, setNote] = useState<string | null>(null);

  const toggleMic = async () => {
    if (listening) {
      setListening(false);
      return;
    }
    try {
      const stream = await navigator.mediaDevices.getUserMedia({ audio: true });
      const ctx = new AudioContext();
      const analyser = ctx.createAnalyser();
      analyser.fftSize = 512;
      ctx.createMediaStreamSource(stream).connect(analyser);
      const buf = new Float32Array(analyser.fftSize);
      const raf = setInterval(() => {
        analyser.getFloatTimeDomainData(buf);
        const rms = Math.sqrt(buf.reduce((a, b) => a + b * b, 0) / buf.length);
        setLevel(Math.min(1, rms * 6));
      }, 50);
      setListening(true);
      // auto stop after a short level demo; real dictation lands in Phase 6
      setTimeout(() => {
        clearInterval(raf);
        stream.getTracks().forEach((tr) => tr.stop());
        void ctx.close();
        setListening(false);
        setNote(t("web.micOk"));
      }, 3000);
    } catch {
      setNote(t("web.micDenied"));
    }
  };

  const pickFile = (ev: React.ChangeEvent<HTMLInputElement>) => {
    const f = ev.target.files?.[0];
    if (!f) return;
    setFileName(f.name);
    // fake peaks for the scaffold; Phase 6 computes real peaks from decoded PCM
    setFilePeaks(Array.from({ length: 200 }, (_, i) => 0.15 + 0.5 * Math.abs(Math.sin(i / 7))));
    setNote(t("web.fileReady", { name: f.name }));
  };

  return (
    <div className="mx-auto flex min-h-dvh max-w-3xl flex-col gap-6 px-6 py-10">
      <header className="flex flex-wrap items-center gap-3">
        <h1 className="text-2xl font-bold">{t("common.appName")}</h1>
        <Badge tone="success">{t("common.offline")}</Badge>
        <Badge tone="neutral" dir="ltr">WASM · SIMD128</Badge>
      </header>
      <p className="text-sm" style={{ color: "var(--text-secondary)" }}>{t("web.scaffoldNote")}</p>

      <section className="rounded-[var(--radius-lg)] border border-[var(--border)] bg-[var(--surface)] p-6 shadow-[var(--shadow-card)]">
        <h2 className="mb-4 text-lg font-semibold">{t("dictate.title")}</h2>
        <LiveWaveform level={level} active={listening} height={80} />
        <div className="mt-4">
          <Button size="lg" onClick={toggleMic}>
            {listening ? `■ ${t("common.finish")}` : `● ${t("dictate.tapToRecord")}`}
          </Button>
        </div>
      </section>

      <section className="rounded-[var(--radius-lg)] border border-[var(--border)] bg-[var(--surface)] p-6 shadow-[var(--shadow-card)]">
        <h2 className="mb-4 text-lg font-semibold">{t("studio.title")}</h2>
        <label className="inline-block cursor-pointer rounded-[var(--radius-md)] border border-[var(--border)] bg-[var(--surface-2)] px-4 py-2 text-sm">
          {t("studio.importMedia")}
          <input className="hidden" type="file" accept="audio/*,video/*" onChange={pickFile} />
        </label>
        {filePeaks && (
          <div className="mt-4">
            <StaticWaveform peaks={filePeaks} progress={0} height={80} />
            <p className="mt-2 text-xs ltr-inline" style={{ color: "var(--text-faint)" }}>{fileName}</p>
          </div>
        )}
      </section>

      {note && <p className="text-sm" style={{ color: "var(--accent)" }}>{note}</p>}

      <footer className="pt-6 text-center text-xs" style={{ color: "var(--text-faint)" }}>
        {t("common.tagline")} · Apache-2.0
      </footer>
    </div>
  );
}
