//! Web audio: mic capture → 16 kHz mono f32 via AudioWorklet, and media-file
//! decode → 16 kHz mono f32 via the browser's native decoder
//! (AudioContext.decodeAudioData handles MP3/OGG/Opus/M4A/MP4/WEBM…).

/** Inline AudioWorklet: downsamples input to 16 kHz mono, posts Float32 chunks. */
const WORKLET_SRC = `
class Resample16k extends AudioWorkletProcessor {
  constructor() {
    super();
    this.ratio = sampleRate / 16000;
    this.carry = new Float32Array(0);
    this.pos = 0;
  }
  process(inputs) {
    const ch = inputs[0]?.[0];
    if (!ch) return true;
    // mono downmix + linear interpolation resample
    const out = new Float32Array(Math.ceil(ch.length / this.ratio));
    let idx = 0;
    for (let i = 0; i < out.length; i++) {
      const t = this.pos + i * this.ratio;
      const i0 = Math.floor(t);
      const frac = t - i0;
      const a = i0 < ch.length ? ch[i0]! : 0;
      const b = i0 + 1 < ch.length ? ch[i0 + 1]! : a;
      out[i] = a + (b - a) * frac;
    }
    this.pos += Math.floor(out.length * this.ratio);
    this.port.postMessage(out, [out.buffer]);
    return true;
  }
}
registerProcessor("resample16k", Resample16k);
`;

export interface MicCapture {
  stop: () => Promise<void>;
}

export async function startMic(
  onChunk: (pcm16k: Float32Array) => void,
  onLevel: (rms: number) => void,
): Promise<MicCapture> {
  const stream = await navigator.mediaDevices.getUserMedia({ audio: true });
  const ctx = new AudioContext();
  const blobUrl = URL.createObjectURL(new Blob([WORKLET_SRC], { type: "text/javascript" }));
  await ctx.audioWorklet.addModule(blobUrl);
  URL.revokeObjectURL(blobUrl);
  const node = new AudioWorkletNode(ctx, "resample16k");
  node.port.onmessage = (e) => {
    const pcm = e.data as Float32Array;
    onChunk(pcm);
    let sum = 0;
    for (let i = 0; i < pcm.length; i++) sum += pcm[i]! * pcm[i]!;
    onLevel(Math.sqrt(sum / Math.max(1, pcm.length)));
  };
  ctx.createMediaStreamSource(stream).connect(node);
  node.connect(ctx.destination); // keep processing alive (silent monitoring)

  return {
    stop: async () => {
      node.disconnect();
      stream.getTracks().forEach((t) => t.stop());
      await ctx.close();
    },
  };
}

/** Decode any browser-supported media file to 16 kHz mono f32. */
export async function decodeFileTo16k(file: File): Promise<Float32Array> {
  const arrayBuffer = await file.arrayBuffer();
  const tmpCtx = new AudioContext();
  const decoded = await tmpCtx.decodeAudioData(arrayBuffer.slice(0));
  await tmpCtx.close();
  const offline = new OfflineAudioContext(
    1,
    Math.ceil(decoded.duration * 16000),
    16000,
  );
  const src = offline.createBufferSource();
  src.buffer = decoded;
  src.connect(offline.destination);
  src.start();
  const rendered = await offline.startRendering();
  return rendered.getChannelData(0).slice();
}
