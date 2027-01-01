/* tslint:disable */
/* eslint-disable */

/**
 * Full-context file transcription (high-accuracy second pass).
 */
export class AsrFileJob {
    free(): void;
    [Symbol.dispose](): void;
    lang(): string;
    constructor(models: AsrModels, lang: string, beam: number, duration_hint: number);
    /**
     * Progress 0..1 while running; returns null when done (check `result_json`).
     */
    poll(): number | undefined;
    /**
     * Append audio (16 kHz mono) — call any number of times before finish.
     */
    push_audio(pcm: Float32Array | number[]): void;
    /**
     * Final words as JSON array — available once `poll` returned null.
     */
    result_json(): any;
}

/**
 * Loaded model bundle (pack + VAD [+ tinypar][+ tinylid]).
 */
export class AsrModels {
    free(): void;
    [Symbol.dispose](): void;
    /**
     * Explicitly free the underlying models.
     */
    free(): void;
    /**
     * Languages the loaded pack supports.
     */
    languages(): any[];
    /**
     * `pack_bytes` = decompressed `.tzf` payload; `vad_bytes` = decompressed
     * Silero `.onnx` payload; `para_bytes` = optional decompressed `tinypar`
     * payload (applied before the models are frozen for shared use).
     */
    constructor(pack_bytes: Uint8Array | number[], vad_bytes: Uint8Array | number[], para_bytes?: Uint8Array | number[] | null);
}

/**
 * A live streaming session over a loaded pack.
 */
export class AsrSession {
    free(): void;
    [Symbol.dispose](): void;
    /**
     * All finalized words so far.
     */
    finalized_words(): any;
    /**
     * End-of-audio: flushes and finalizes everything.
     */
    finish(): any[];
    /**
     * The pack's code for the active language.
     */
    lang(): string | undefined;
    /**
     * Open a streaming session. `lang` must be one of the pack's
     * languages (tinylid auto-detect runs in JS if needed).
     */
    constructor(models: AsrModels, lang: string, beam: number);
    /**
     * Feed 16 kHz mono PCM; returns the events it produced.
     */
    push(pcm: Float32Array | number[]): any[];
}

export function start(): void;

export type InitInput = RequestInfo | URL | Response | BufferSource | WebAssembly.Module;

export interface InitOutput {
    readonly memory: WebAssembly.Memory;
    readonly __wbg_asrfilejob_free: (a: number, b: number) => void;
    readonly __wbg_asrmodels_free: (a: number, b: number) => void;
    readonly __wbg_asrsession_free: (a: number, b: number) => void;
    readonly asrfilejob_lang: (a: number, b: number) => void;
    readonly asrfilejob_new: (a: number, b: number, c: number, d: number, e: number, f: number) => void;
    readonly asrfilejob_poll: (a: number, b: number) => void;
    readonly asrfilejob_push_audio: (a: number, b: number, c: number) => void;
    readonly asrfilejob_result_json: (a: number, b: number) => void;
    readonly asrmodels_free: (a: number) => void;
    readonly asrmodels_languages: (a: number, b: number) => void;
    readonly asrmodels_new: (a: number, b: number, c: number, d: number, e: number, f: number, g: number) => void;
    readonly asrsession_finalized_words: (a: number, b: number) => void;
    readonly asrsession_finish: (a: number, b: number) => void;
    readonly asrsession_lang: (a: number, b: number) => void;
    readonly asrsession_new: (a: number, b: number, c: number, d: number, e: number) => void;
    readonly asrsession_push: (a: number, b: number, c: number, d: number) => void;
    readonly start: () => void;
    readonly __wbindgen_export: (a: number, b: number) => number;
    readonly __wbindgen_export2: (a: number, b: number, c: number, d: number) => number;
    readonly __wbindgen_export3: (a: number, b: number, c: number) => void;
    readonly __wbindgen_externrefs: WebAssembly.Table;
    readonly __wbindgen_add_to_stack_pointer: (a: number) => number;
    readonly __wbindgen_export4: (a: number) => void;
    readonly __wbindgen_export5: (a: number, b: number) => void;
    readonly __wbindgen_start: () => void;
}

export type SyncInitInput = BufferSource | WebAssembly.Module;

/**
 * Instantiates the given `module`, which can either be bytes or
 * a precompiled `WebAssembly.Module`.
 *
 * @param {{ module: SyncInitInput }} module - Passing `SyncInitInput` directly is deprecated.
 *
 * @returns {InitOutput}
 */
export function initSync(module: { module: SyncInitInput } | SyncInitInput): InitOutput;

/**
 * If `module_or_path` is {RequestInfo} or {URL}, makes a request and
 * for everything else, calls `WebAssembly.instantiate` directly.
 *
 * @param {{ module_or_path: InitInput | Promise<InitInput> }} module_or_path - Passing `InitInput` directly is deprecated.
 *
 * @returns {Promise<InitOutput>}
 */
export default function __wbg_init (module_or_path?: { module_or_path: InitInput | Promise<InitInput> } | InitInput | Promise<InitInput>): Promise<InitOutput>;
