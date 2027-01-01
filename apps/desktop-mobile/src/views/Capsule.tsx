import { useEffect, useRef, useState } from "react";
import { LiveWaveform } from "@avaflow/ui";

/**
 * Floating translucent dictation capsule (system-wide mode).
 * Rendered only in the "capsule" webview window; draggable by its body,
 * shows the live level + streaming partial text.
 */
export default function Capsule() {
  const [level, setLevel] = useState(0);
  const [partial, setPartial] = useState("");
  const [finalText, setFinalText] = useState("");
  const [closed, setClosed] = useState(false);
  const winRef = useRef<{ close: () => Promise<void>; hide: () => Promise<void> } | null>(null);

  useEffect(() => {
    let un: (() => void) | null = null;
    void (async () => {
      const { listen } = await import("@tauri-apps/api/event");
      const { getCurrentWebviewWindow } = await import("@tauri-apps/api/webviewWindow");
      winRef.current = getCurrentWebviewWindow();
      un = await listen<{
        type: string;
        text?: string;
        level?: number;
      }>("dictate-event", (e) => {
        if (e.payload.level !== undefined) setLevel(e.payload.level);
        if (e.payload.type === "partial" && e.payload.text !== undefined) setPartial(e.payload.text);
        if (e.payload.type === "final") setFinalText(e.payload.text ?? "");
        if (e.payload.type === "cancelled" || e.payload.type === "empty") {
          setClosed(true);
          setTimeout(() => void winRef.current?.close(), 250);
        }
        if (e.payload.type === "final") {
          setTimeout(() => void winRef.current?.close(), 700);
        }
      });
    })();
    return () => { un?.(); };
  }, []);

  if (closed) return null;

  return (
    <div
      data-tauri-drag-region
      className="flex h-screen w-screen flex-col justify-center gap-1.5 px-4"
      style={{
        background: "color-mix(in srgb, var(--surface) 88%, transparent)",
        borderRadius: 22,
        border: "1px solid var(--border)",
        backdropFilter: "blur(18px)",
      }}
    >
      <LiveWaveform level={level} active height={26} />
      <p
        data-tauri-drag-region
        dir="auto"
        className="truncate text-[13px] leading-5"
        style={{ color: finalText ? "var(--text)" : "var(--text-secondary)" }}
      >
        {finalText || partial || "…"}
      </p>
    </div>
  );
}
