//! Model acquisition for the web app: catalog fetch (GitHub Pages serves the
//! repo, so catalog/models.json is available relative to the app base),
//! streaming downloads with progress, IndexedDB caching, gzip decompress.

import type { AsrFileJob, AsrModels, AsrSession } from "../wasm/asr_wasm.js";

/** Minimal shape of the generated wasm-bindgen module (see src/wasm/). */
interface WasmModule {
  AsrModels: typeof AsrModels;
  AsrSession: typeof AsrSession;
  AsrFileJob: typeof AsrFileJob;
  default: (input?: never) => Promise<unknown>;
}

export interface PackEntry {
  id: string;
  kind: string;
  languages: string[];
  displayNames: { en: string; fa: string };
  sizeBytes: number;
  sha256: string;
  url: string;
  license: string;
  optional: boolean;
  recommended: boolean;
  tier: string;
  file: string;
}

export interface Catalog {
  generatedAt: string;
  packs: PackEntry[];
}

/** The catalog file is snake_case (Rust generator); normalize to our TS shape. */
function normalizePack(raw: Record<string, unknown>): PackEntry {
  const names = (raw.display_names ?? raw.displayNames ?? {}) as { en?: string; fa?: string };
  return {
    id: String(raw.id ?? ""),
    kind: String(raw.kind ?? ""),
    languages: Array.isArray(raw.languages) ? (raw.languages as string[]) : [],
    displayNames: { en: names.en ?? "", fa: names.fa ?? names.en ?? "" },
    sizeBytes: Number(raw.size_bytes ?? raw.sizeBytes ?? 0),
    sha256: String(raw.sha256 ?? ""),
    url: String(raw.url ?? ""),
    license: String(raw.license ?? ""),
    optional: Boolean(raw.optional ?? false),
    recommended: Boolean(raw.recommended ?? false),
    tier: String(raw.tier ?? "standard"),
    file: String(raw.file ?? ""),
  };
}

export async function loadCatalog(): Promise<Catalog> {
  // relative to the Pages base (e.g. /avaflow/catalog/models.json)
  const res = await fetch("catalog/models.json");
  if (!res.ok) throw new Error(`catalog fetch ${res.status}`);
  const raw = (await res.json()) as { generated_at?: string; packs?: Record<string, unknown>[] };
  return {
    generatedAt: String(raw.generated_at ?? ""),
    packs: (raw.packs ?? []).map(normalizePack).filter((p) => p.id !== ""),
  };
}

// ── IndexedDB cache ───────────────────────────────────────────────────

const DB_NAME = "avaflow-models";
const STORE = "packs";

function openDb(): Promise<IDBDatabase> {
  return new Promise((resolve, reject) => {
    const req = indexedDB.open(DB_NAME, 1);
    req.onupgradeneeded = () => {
      req.result.createObjectStore(STORE);
    };
    req.onsuccess = () => resolve(req.result);
    req.onerror = () => reject(req.error);
  });
}

async function idbGet(key: string): Promise<ArrayBuffer | undefined> {
  const db = await openDb();
  return new Promise((resolve, reject) => {
    const tx = db.transaction(STORE, "readonly");
    const r = tx.objectStore(STORE).get(key);
    r.onsuccess = () => resolve(r.result as ArrayBuffer | undefined);
    r.onerror = () => reject(r.error);
  });
}

async function idbPut(key: string, value: ArrayBuffer): Promise<void> {
  const db = await openDb();
  return new Promise((resolve, reject) => {
    const tx = db.transaction(STORE, "readwrite");
    tx.objectStore(STORE).put(value, key);
    tx.oncomplete = () => resolve();
    tx.onerror = () => reject(tx.error);
  });
}

export async function cachedPack(id: string): Promise<ArrayBuffer | null> {
  const v = await idbGet(id);
  return v ?? null;
}

export function cacheSize(bytes: ArrayBuffer): string {
  return `${(bytes.byteLength / 1e6).toFixed(1)} MB`;
}

// ── download + decompress ─────────────────────────────────────────────

/** Stream-decompress gzip in the browser (native DecompressionStream). */
async function gunzip(data: ArrayBuffer): Promise<Uint8Array> {
  const ds = new DecompressionStream("gzip");
  const stream = new Blob([data]).stream().pipeThrough(ds);
  return new Uint8Array(await new Response(stream).arrayBuffer());
}

export interface DownloadHandle {
  promise: Promise<void>;
  cancel: () => void;
}

/**
 * Fetch a pack into IndexedDB with progress. `onProgress` gets 0..1.
 * Skips the network when a cache entry with the same byte length exists.
 */
export function downloadPack(
  entry: PackEntry,
  onProgress: (fraction: number) => void,
): DownloadHandle {
  const controller = new AbortController();
  const promise = (async () => {
    const existing = await cachedPack(entry.id);
    const expectedLen = entry.file.endsWith(".gz") ? undefined : entry.sizeBytes;
    if (existing && expectedLen !== undefined && existing.byteLength === expectedLen) {
      onProgress(1);
      return;
    }
    const res = await fetch(entry.url, { signal: controller.signal });
    if (!res.ok || !res.body) throw new Error(`download ${res.status}`);
    const total = Number(res.headers.get("content-length") ?? entry.sizeBytes) || entry.sizeBytes;
    const reader = res.body.getReader();
    const chunks: Uint8Array[] = [];
    let received = 0;
    for (;;) {
      const { done, value } = await reader.read();
      if (done) break;
      chunks.push(value);
      received += value.byteLength;
      onProgress(Math.min(0.99, received / total));
    }
    const blob = new Blob(chunks as BlobPart[]);
    const buf = await blob.arrayBuffer();
    await idbPut(entry.id, buf);
    onProgress(1);
  })();
  return { promise, cancel: () => controller.abort() };
}

/** Decompress a cached pack (gzip → raw payload bytes). */
export async function decompressCached(entry: PackEntry): Promise<Uint8Array> {
  const raw = await cachedPack(entry.id);
  if (!raw) throw new Error(`pack ${entry.id} is not cached`);
  return entry.file.endsWith(".gz") ? gunzip(raw) : new Uint8Array(raw);
}

// ── model bundle assembly ─────────────────────────────────────────────

let wasmInit: Promise<WasmModule> | null = null;

export function loadWasm(): Promise<WasmModule> {
  wasmInit ??= (async () => {
    const mod = await import("../wasm/asr_wasm");
    // instantiate the engine before any constructor runs (web target glue
    // exposes an async default init; Vite resolves the .wasm asset URL)
    await mod.default();
    return mod;
  })();
  return wasmInit;
}

/**
 * Instantiate the engine bundle (pack + Silero VAD [+ tinypar][+ tinylid]).
 * Missing optional companions are skipped gracefully.
 */
export async function loadModels(
  pack: PackEntry,
  companions: PackEntry[],
): Promise<AsrModels> {
  const wasm = await loadWasm();
  const packBytes = await decompressCached(pack);
  const vad = companions.find((p) => p.id === "silero_vad");
  if (!vad) throw new Error("silero_vad companion is required");
  const vadBytes = await decompressCached(vad);
  const para = companions.find((p) => p.id === "tinypar");
  const paraBytes = para ? await decompressCached(para) : null;
  return new wasm.AsrModels(packBytes, vadBytes, paraBytes ?? null);
}
