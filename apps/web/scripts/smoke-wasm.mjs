// Node smoke test: load the real fa pack + Silero VAD into the WASM engine,
// run a session over synthetic audio, verify events + no crashes.
import { readFileSync } from "node:fs";
import { gunzipSync } from "node:zlib";
import { createRequire } from "node:module";

const require = createRequire(import.meta.url);

const packGz = readFileSync("/tmp/smoke/fa.tzf.gz");
const vadGz = readFileSync("/tmp/smoke/silero_vad.onnx.gz");
const pack = gunzipSync(packGz);
const vad = gunzipSync(vadGz);
console.log("pack bytes:", pack.length, "vad bytes:", vad.length);

const wasm = await import("../src/wasm/asr_wasm.js");
await wasm.default(readFileSync(new URL("../src/wasm/asr_wasm_bg.wasm", import.meta.url)));
console.log("models...");
const models = new wasm.AsrModels(pack, vad, null);
console.log("languages:", models.languages());

const session = new wasm.AsrSession(models, "fa", 4);
// 2 s of 16 kHz audio: silence + a soft tone burst (not real speech — smoke only)
const pcm = new Float32Array(32_000);
for (let i = 8_000; i < 16_000; i++) pcm[i] = 0.1 * Math.sin((2 * Math.PI * 220 * i) / 16_000);
const events1 = session.push(pcm);
console.log("push events:", JSON.stringify(events1));
const events2 = session.finish();
console.log("finish events:", JSON.stringify(events2));
console.log("finalized words:", JSON.stringify(session.finalized_words()));
console.log("session lang:", session.lang());
console.log("SMOKE OK");
