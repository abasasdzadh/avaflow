import { useEffect, useRef } from "react";

interface LiveWaveformProps {
  /** Current audio level 0..1 (RMS from the capture pipeline). */
  level: number;
  /** Rolling history of levels; the component appends internally at 60 fps. */
  active: boolean;
  height?: number;
  /** Colors default to tokens. */
  color?: string;
  bg?: string;
}

/**
 * Live dictation waveform: smooth 60 fps bars scrolling with the speech.
 * Cheap on CPU: one canvas, no per-bar DOM.
 */
export function LiveWaveform({ level, active, height = 64, color, bg }: LiveWaveformProps) {
  const canvasRef = useRef<HTMLCanvasElement>(null);
  const historyRef = useRef<Float32Array>(new Float32Array(240));
  const levelRef = useRef(level);
  levelRef.current = level;
  const rafRef = useRef(0);

  useEffect(() => {
    const canvas = canvasRef.current;
    if (!canvas) return;
    const ctx = canvas.getContext("2d");
    if (!ctx) return;

    const draw = () => {
      const dpr = window.devicePixelRatio || 1;
      const w = canvas.clientWidth;
      const h = height;
      if (canvas.width !== w * dpr || canvas.height !== h * dpr) {
        canvas.width = w * dpr;
        canvas.height = h * dpr;
      }
      ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
      ctx.clearRect(0, 0, w, h);

      if (active) {
        const hist = historyRef.current;
        hist.copyWithin(0, 1);
        hist[hist.length - 1] = Math.min(1, levelRef.current);
      }

      // bars
      const barW = 3;
      const gap = 2;
      const count = Math.floor(w / (barW + gap));
      const hist = historyRef.current;
      const stroke = color ?? (getComputedStyle(canvas).getPropertyValue("--waveform") || "#3d8bfd");
      ctx.fillStyle = stroke;
      const mid = h / 2;
      for (let i = 0; i < count; i++) {
        const idx = hist.length - count + i;
        const v = Math.max(0.04, hist[Math.max(0, idx)] ?? 0);
        const barH = Math.max(2, v * (h - 10));
        const x = i * (barW + gap);
        ctx.beginPath();
        ctx.roundRect(x, mid - barH / 2, barW, barH, 2);
        ctx.fill();
      }
      rafRef.current = requestAnimationFrame(draw);
    };
    rafRef.current = requestAnimationFrame(draw);
    return () => cancelAnimationFrame(rafRef.current);
  }, [active, height, color]);

  return (
    <canvas
      ref={canvasRef}
      style={{
        width: "100%",
        height,
        display: "block",
        borderRadius: "var(--radius-md)",
        background: bg ?? "var(--waveform-bg)",
      }}
      aria-hidden="true"
    />
  );
}

interface StaticWaveformProps {
  /** Precomputed peaks 0..1, one per rendered bar. */
  peaks: number[];
  /** Playback position 0..1 for the progress fill. */
  progress?: number;
  height?: number;
  onSeek?: (fraction: number) => void;
}

/** Static waveform for imported files: peaks + click-to-seek. */
export function StaticWaveform({ peaks, progress = 0, height = 96, onSeek }: StaticWaveformProps) {
  const canvasRef = useRef<HTMLCanvasElement>(null);

  useEffect(() => {
    const canvas = canvasRef.current;
    if (!canvas) return;
    const ctx = canvas.getContext("2d");
    if (!ctx) return;
    const dpr = window.devicePixelRatio || 1;
    const w = canvas.clientWidth;
    canvas.width = w * dpr;
    canvas.height = height * dpr;
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    ctx.clearRect(0, 0, w, height);

    const style = getComputedStyle(canvas);
    const played = style.getPropertyValue("--waveform").trim() || "#3d8bfd";
    const rest = style.getPropertyValue("--waveform-bg").trim() || "#1c2733";
    const mid = height / 2;
    const barW = 2;
    const gap = 1;
    const count = Math.min(peaks.length, Math.floor(w / (barW + gap)));
    for (let i = 0; i < count; i++) {
      const v = peaks[Math.floor((i / count) * peaks.length)] ?? 0;
      const barH = Math.max(2, v * (height - 8));
      const x = i * (barW + gap);
      ctx.fillStyle = i / count <= progress ? played : rest;
      ctx.fillRect(x, mid - barH / 2, barW, barH);
    }
  }, [peaks, progress, height]);

  return (
    <canvas
      ref={canvasRef}
      style={{ width: "100%", height, display: "block", borderRadius: "var(--radius-md)", cursor: onSeek ? "pointer" : "default" }}
      onClick={(e) => {
        if (!onSeek) return;
        const rect = e.currentTarget.getBoundingClientRect();
        const rtl = getComputedStyle(e.currentTarget).direction === "rtl";
        let f = (e.clientX - rect.left) / rect.width;
        if (rtl) f = 1 - f;
        onSeek(Math.min(1, Math.max(0, f)));
      }}
    />
  );
}
