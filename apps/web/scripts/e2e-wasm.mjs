// E2E: real Persian TTS audio → 16 kHz mono → WASM full-context pass → text.
import { readFileSync } from "node:fs";
import { gunzipSync } from "node:zlib";

const pack = gunzipSync(readFileSync("/tmp/smoke/fa.tzf.gz"));
const vad = gunzipSync(readFileSync("/tmp/smoke/silero_vad.onnx.gz"));

// minimal WAV parser (PCM 16-bit)
function parseWav(buf) {
  const view = new DataView(buf.buffer, buf.byteOffset, buf.byteLength);
  let pos = 12;
  let format = 1, sampleRate = 24000, channels = 1, bits = 16;
  let data = null;
  while (pos + 8 <= buf.length) {
    const id = buf.subarray(pos, pos + 4).toString("ascii");
    const size = view.getUint32(pos + 4, true);
    if (id === "fmt ") {
      format = view.getUint16(pos + 8, true);
      channels = view.getUint16(pos + 10, true);
      sampleRate = view.getUint32(pos + 12, true);
      bits = view.getUint16(pos + 22, true);
    } else if (id === "data") {
      data = buf.subarray(pos + 8, pos + 8 + size);
    }
    pos += 8 + size + (size % 2);
  }
  if (format !== 1 || bits !== 16) throw new Error(`unsupported wav fmt=${format} bits=${bits}`);
  const n = Math.floor(data.length / 2);
  const samples = new Float32Array(n);
  for (let i = 0; i < n; i++) samples[i] = view.getInt16(data.byteOffset + i * 2, true) / 32768;
  return { samples, sampleRate, channels };
}

const wav = parseWav(readFileSync("/tmp/smoke/tts-fa.wav"));
console.log(`wav: ${wav.sampleRate} Hz, ${wav.channels} ch, ${(wav.samples.length / wav.sampleRate).toFixed(2)} s`);

// mono fold + linear resample to 16 kHz
let mono = wav.samples;
if (wav.channels > 1) {
  const k = wav.channels;
  mono = new Float32Array(Math.floor(mono.length / k));
  for (let i = 0; i < mono.length; i++) {
    let s = 0;
    for (let c = 0; c < k; c++) s += wav.samples[i * k + c];
    mono[i] = s / k;
  }
}
const ratio = wav.sampleRate / 16000;
const outLen = Math.floor(mono.length / ratio);
const pcm = new Float32Array(outLen);
for (let i = 0; i < outLen; i++) {
  const t = i * ratio;
  const i0 = Math.floor(t);
  const a = mono[i0] ?? 0;
  const b = mono[i0 + 1] ?? a;
  pcm[i] = a + (b - a) * (t - i0);
}

const wasm = await import("../src/wasm/asr_wasm.js");
await wasm.default(readFileSync(new URL("../src/wasm/asr_wasm_bg.wasm", import.meta.url)));
const models = new wasm.AsrModels(pack, vad, null);

// streaming pass first (what live dictation would see)
const session = new wasm.AsrSession(models, "fa", 4);
for (let i = 0; i < pcm.length; i += 3200) {
  const events = session.push(pcm.subarray(i, Math.min(i + 3200, pcm.length)));
  for (const ev of events) {
    if (ev.type === "partial") console.log("  partial:", ev.text);
  }
}
for (const ev of session.finish()) {
  if (ev.type === "finalized") console.log("streaming final:", ev.words.map((w) => w.text).join(" "));
}

// high-accuracy full-context pass
const job = new wasm.AsrFileJob(models, "fa", 4, pcm.length / 16000);
job.push_audio(pcm);
while (job.poll() != null) { /* progress ticks (undefined == null → done) */ }
const words = job.result_json();
console.log("high-accuracy:", JSON.stringify(words));
const text = words.map((w, i) => (i === 0 || w.join || words[i - 1].join ? "" : " ") + w.text).join("");
console.log("FINAL TEXT:", text);
