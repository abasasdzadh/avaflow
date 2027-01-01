//! Typed bridge to the Rust backend. All commands live in src-tauri/src/commands.rs.
//! Every wrapper degrades gracefully when running in a plain browser (dev).

export const isTauri = (): boolean =>
  typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;

async function invoke<T>(cmd: string, args?: Record<string, unknown>): Promise<T> {
  if (!isTauri()) throw new Error(`not in Tauri (${cmd})`);
  const { invoke } = await import("@tauri-apps/api/core");
  return invoke<T>(cmd, args);
}

// ── catalog & models ──────────────────────────────────────────────────

export interface PackInfo {
  id: string;
  kind: "language-pack" | "vad" | "lid" | "paragrapher";
  file: string;
  languages: string[];
  displayName: string;
  architecture: string;
  rtl: boolean;
  sizeBytes: number;
  sha256: string;
  url: string;
  license: string;
  optional: boolean;
  recommended: boolean;
  tier: string;
  notes: { en: string; fa: string };
  installed: boolean;
}

export interface CatalogSummary {
  generatedAt: string;
  engineRepo: string;
  packs: PackInfo[];
}

export const catalogList = () => invoke<CatalogSummary>("catalog_list");
export const catalogRefresh = () => invoke<CatalogSummary>("catalog_refresh");

export interface DownloadProgress {
  packId: string;
  downloadedBytes: number;
  totalBytes: number;
  done: boolean;
  error?: string;
}

export function modelDownload(
  packId: string,
  onProgress: (p: DownloadProgress) => void,
): () => void {
  if (!isTauri()) {
    onProgress({ packId, downloadedBytes: 0, totalBytes: 0, done: false, error: "not in Tauri" });
    return () => {};
  }
  let unlisten: (() => void) | null = null;
  let cancelled = false;
  (async () => {
    const { listen } = await eventApi();
    const un = await listen<DownloadProgress>(`model-progress:${packId}`, (e) => {
      if (!cancelled) onProgress(e.payload);
    });
    unlisten = un;
    try {
      await invoke("model_download", { packId });
    } catch (err) {
      if (!cancelled) {
        onProgress({ packId, downloadedBytes: 0, totalBytes: 0, done: true, error: String(err) });
      }
    }
  })();
  return () => {
    cancelled = true;
    unlisten?.();
  };
}

// lazy import keeps the static top-level imports plugin-free
type UnlistenFn = () => void;
interface TauriEvent<T> {
  payload: T;
}
type ListenFn = <T>(event: string, handler: (e: TauriEvent<T>) => void) => Promise<UnlistenFn>;

async function eventApi(): Promise<{ listen: ListenFn }> {
  const mod = await import("@tauri-apps/api/event");
  return { listen: mod.listen as ListenFn };
}

export const modelDelete = (packId: string) => invoke<void>("model_delete", { packId });
export const modelVerify = (packId: string) => invoke<boolean>("model_verify", { packId });
export const modelImport = (packId: string) =>
  invoke<{ ok: boolean; sha256?: string; error?: string }>("model_import_local", { packId });

// ── transcription ─────────────────────────────────────────────────────

export interface TranscriptWord {
  text: string;
  start: number;
  end: number;
  join: boolean;
}

export interface TranscriptDto {
  language: string | null;
  words: TranscriptWord[];
  segments: { words: TranscriptWord[]; punctuated: boolean }[];
}

export interface TranscribeOpts {
  path: string;
  language: string | null;
  beam?: number;
  hotwords?: string[];
  packId?: string | null;
}

export function transcribeFile(
  opts: TranscribeOpts,
  onProgress: (p: { progress: number; position: number }) => void,
): Promise<TranscriptDto> {
  if (!isTauri()) return Promise.reject(new Error("not in Tauri"));
  return (async () => {
    const { listen } = await eventApi();
    const un = await listen<{ jobId: string; progress: number; position: number }>(
      "transcribe-progress",
      (e) => onProgress({ progress: e.payload.progress, position: e.payload.position }),
    );
    try {
      return await invoke<TranscriptDto>("transcribe_file", {
        opts: {
          path: opts.path,
          language: opts.language,
          beam: opts.beam ?? 4,
          hotwords: opts.hotwords ?? [],
          packId: opts.packId ?? null,
        },
      });
    } finally {
      un();
    }
  })();
}

// ── history ───────────────────────────────────────────────────────────

export interface HistoryItem {
  id: number;
  text: string;
  language: string | null;
  packId: string | null;
  durationS: number;
  createdAt: number;
  source: string;
}

export const historyList = (search?: string, limit = 100, offset = 0) =>
  invoke<HistoryItem[]>("history_list", { search: search ?? null, limit, offset });
export const historyAdd = (text: string, language: string | null, packId: string | null, durationS: number, source: string) =>
  invoke<number | null>("history_add", { text, language, packId, durationS, source });
export const historyDelete = (id: number) => invoke<boolean>("history_delete", { id });
export const historyClear = () => invoke<void>("history_clear");

// ── settings & hotwords ───────────────────────────────────────────────

export const hotwordsList = () => invoke<{ id: number; phrase: string; weight: number; enabled: boolean }[]>("hotwords_list");
export const hotwordAdd = (phrase: string, weight = 1.0) => invoke<number>("hotword_add", { phrase, weight });
export const hotwordDelete = (id: number) => invoke<boolean>("hotword_delete", { id });
export const hotwordToggle = (id: number, enabled: boolean) => invoke<boolean>("hotword_toggle", { id, enabled });

// ── dictation (live) ──────────────────────────────────────────────────

export const dictateStart = (
  language: string | null,
  beam?: number,
  hotwords?: string[],
  packId?: string | null,
) =>
  invoke<void>("dictate_start", {
    language,
    beam: beam ?? 4,
    hotwords: hotwords ?? [],
    packId: packId ?? null,
  });
export const dictateStop = () => invoke<string>("dictate_stop");
export const dictateCancel = () => invoke<void>("dictate_cancel");

// ── dialogs & export (Tauri plugins) ──────────────────────────────────

export async function pickMediaFile(): Promise<string | null> {
  if (!isTauri()) return null;
  const { open } = await import("@tauri-apps/plugin-dialog");
  const res = await open({
    multiple: false,
    filters: [
      { name: "Audio/Video", extensions: ["mp3", "wav", "flac", "ogg", "opus", "m4a", "aac", "mp4", "mkv", "webm"] },
    ],
  });
  return typeof res === "string" ? res : null;
}

export async function pickModelFile(): Promise<string | null> {
  if (!isTauri()) return null;
  const { open } = await import("@tauri-apps/plugin-dialog");
  const res = await open({
    multiple: false,
    filters: [{ name: "TinyASR packs", extensions: ["tzf", "gz", "onnx", "bin", "tpar"] }],
  });
  return typeof res === "string" ? res : null;
}

export async function saveTextFile(defaultName: string, content: string): Promise<string | null> {
  if (!isTauri()) return null;
  const { save } = await import("@tauri-apps/plugin-dialog");
  const path = await save({ defaultPath: defaultName });
  if (!path) return null;
  const { writeTextFile } = await import("@tauri-apps/plugin-fs");
  await writeTextFile(path, content);
  return path;
}

export async function copyText(text: string): Promise<void> {
  if (isTauri()) {
    const { writeText } = await import("@tauri-apps/plugin-clipboard-manager");
    await writeText(text);
  } else if (typeof navigator !== "undefined" && navigator.clipboard) {
    await navigator.clipboard.writeText(text);
  }
}
