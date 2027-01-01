//! `asr-wasm` — the WASM facade compiled with `wasm-pack` for `apps/web`.
//!
//! Build (single-threaded — GitHub Pages cannot set COOP/COEP, so no
//! SharedArrayBuffer; SIMD128 comes free on wasm32-unknown-unknown):
//!
//! ```bash
//! wasm-pack build crates/asr-wasm --target web --features wasm --out-dir ../apps/web/src/wasm
//! ```
//!
//! The browser app downloads a verified pack + Silero VAD (IndexedDB cache),
//! decompresses gzip in JS, and feeds raw payloads to [`load_pack`] /
//! [`AsrSession::push`] — the same dual-pass pipeline as the desktop app.

#[cfg(not(all(target_arch = "wasm32", feature = "wasm")))]
pub fn stub_only() -> &'static str {
    "asr-wasm native stub — build with wasm-pack --features wasm"
}

#[cfg(all(target_arch = "wasm32", feature = "wasm"))]
pub mod facade {
    use serde::Serialize;
    use wasm_bindgen::prelude::*;

    #[wasm_bindgen(start)]
    fn start() {
        console_error_panic_hook::set_once();
    }

    /// A word with second-precision timestamps (mirrors asr_core::Word).
    #[derive(Serialize, Clone)]
    #[serde(rename_all = "camelCase")]
    pub struct WasmWord {
        pub text: String,
        pub start: f32,
        pub end: f32,
        pub join: bool,
    }

    /// What changed after a push — mirrors asr_core::StreamEvent.
    #[derive(Serialize)]
    #[serde(rename_all = "camelCase", tag = "type")]
    pub enum WasmEvent {
        Partial { text: String },
        Finalized { words: Vec<WasmWord> },
        LanguageChanged { language: String },
        EndOfTurn,
    }

    /// A live streaming session over a loaded pack.
    #[wasm_bindgen]
    pub struct AsrSession {
        inner: tinyasr::Session<'static>,
        finalized: Vec<WasmWord>,
        #[allow(dead_code)]
        keep_models_alive: Option<&'static tinyasr::Models>,
    }

    /// Loaded model bundle (pack + VAD [+ tinypar][+ tinylid]).
    #[wasm_bindgen]
    pub struct AsrModels {
        inner: Option<&'static tinyasr::Models>,
    }

    #[wasm_bindgen]
    impl AsrModels {
        /// `pack_bytes` = decompressed `.tzf` payload; `vad_bytes` = decompressed
        /// Silero `.onnx` payload; `para_bytes` = optional decompressed `tinypar`
        /// payload (applied before the models are frozen for shared use).
        #[wasm_bindgen(constructor)]
        pub fn new(
            pack_bytes: &[u8],
            vad_bytes: &[u8],
            para_bytes: Option<Box<[u8]>>,
        ) -> Result<AsrModels, JsValue> {
            let mut models = tinyasr::Models::load(tinyasr::Files {
                asr: pack_bytes,
                vad: vad_bytes,
            })
            .map_err(|e| JsValue::from_str(&format!("tinyasr load: {e}")))?;
            if let Some(para) = para_bytes {
                models
                    .set_para(Some(&para))
                    .map_err(|e| JsValue::from_str(&format!("set_para: {e}")))?;
            }
            // Leak into 'static so sessions can borrow the models. The object
            // is explicitly freed by `free()` (the only JS-visible owner), so
            // a page-lifetime leak equals the intended model lifetime.
            let leaked: &'static tinyasr::Models = Box::leak(Box::new(models));
            Ok(AsrModels {
                inner: Some(leaked),
            })
        }

        /// Languages the loaded pack supports.
        pub fn languages(&self) -> Vec<JsValue> {
            self.inner
                .as_ref()
                .map(|m| {
                    m.langs()
                        .into_iter()
                        .map(|l| JsValue::from_str(l))
                        .collect()
                })
                .unwrap_or_default()
        }

        /// Explicitly free the underlying models.
        pub fn free(self) {
            if let Some(m) = self.inner {
                // Safety: the only reference is the leaked Box we own.
                drop(unsafe { Box::from_raw(m as *const tinyasr::Models as *mut tinyasr::Models) });
            }
        }
    }

    #[wasm_bindgen]
    impl AsrSession {
        /// Open a streaming session. `lang` must be one of the pack's
        /// languages (tinylid auto-detect runs in JS if needed).
        #[wasm_bindgen(constructor)]
        pub fn new(models: &AsrModels, lang: &str, beam: usize) -> Result<AsrSession, JsValue> {
            let m = *models
                .inner
                .as_ref()
                .ok_or_else(|| JsValue::from_str("models freed"))?;
            let session = tinyasr::Session::new(
                m,
                lang,
                tinyasr::Options {
                    beam: beam.max(1),
                    ..Default::default()
                },
            )
            .map_err(|e| JsValue::from_str(&format!("session: {e}")))?;
            Ok(AsrSession {
                // SAFETY: `m` points into a leaked Box owned by AsrModels which
                // outlives the session (JS holds both).
                inner: unsafe {
                    std::mem::transmute::<tinyasr::Session<'_>, tinyasr::Session<'static>>(session)
                },
                finalized: Vec::new(),
                keep_models_alive: models.inner,
            })
        }

        /// Feed 16 kHz mono PCM; returns the events it produced.
        pub fn push(&mut self, pcm: &[f32]) -> Result<Vec<JsValue>, JsValue> {
            if pcm.is_empty() {
                return Ok(Vec::new());
            }
            let events = self.inner.push(pcm);
            let out = map_events(&events, &mut self.finalized);
            Ok(out
                .into_iter()
                .map(js_from)
                .collect::<Result<Vec<_>, _>>()?)
        }

        /// End-of-audio: flushes and finalizes everything.
        pub fn finish(&mut self) -> Result<Vec<JsValue>, JsValue> {
            let events = self.inner.finish();
            let mut out = map_events(&events, &mut self.finalized);
            out.push(WasmEvent::EndOfTurn);
            Ok(out
                .into_iter()
                .map(js_from)
                .collect::<Result<Vec<_>, _>>()?)
        }

        /// All finalized words so far.
        pub fn finalized_words(&self) -> Result<JsValue, JsValue> {
            serde_wasm_bindgen::to_value(&self.finalized)
                .map_err(|e| JsValue::from_str(&e.to_string()))
        }

        /// The pack's code for the active language.
        pub fn lang(&self) -> Option<String> {
            Some(self.inner.lang().to_owned())
        }
    }

    fn map_events(events: &[tinyasr::Event], finalized: &mut Vec<WasmWord>) -> Vec<WasmEvent> {
        use tinyasr::Event;
        let mut out = Vec::new();
        for ev in events {
            match ev {
                Event::Commit(ws) => {
                    finalized.extend(ws.iter().map(to_wasm_word));
                    out.push(WasmEvent::Finalized {
                        words: finalized.clone(),
                    });
                }
                Event::Replace(ws) => {
                    *finalized = ws.iter().map(to_wasm_word).collect();
                    out.push(WasmEvent::Finalized {
                        words: finalized.clone(),
                    });
                }
                Event::Partial { open, tail } => {
                    let mut text = String::new();
                    for w in open.iter().chain(tail.iter()) {
                        if !(w.join && !text.is_empty()) && !text.is_empty() {
                            text.push(' ');
                        }
                        text.push_str(&w.text);
                    }
                    if !text.is_empty() {
                        out.push(WasmEvent::Partial { text });
                    }
                }
                Event::Eou { .. } => out.push(WasmEvent::EndOfTurn),
            }
        }
        out
    }

    fn to_wasm_word(w: &tinyasr::Word) -> WasmWord {
        WasmWord {
            text: w.text.clone(),
            start: w.start,
            end: w.end,
            join: w.join,
        }
    }

    fn js_from(ev: WasmEvent) -> Result<JsValue, JsValue> {
        serde_wasm_bindgen::to_value(&ev).map_err(|e| JsValue::from_str(&e.to_string()))
    }
    /// Full-context file transcription (high-accuracy second pass).
    #[wasm_bindgen]
    pub struct AsrFileJob {
        inner: tinyasr::Transcription<'static>,
        audio: Vec<f32>,
        pos: usize,
        finished: bool,
        language: String,
        transcript: Option<Vec<WasmWord>>,
        duration_hint: f32,
    }

    #[wasm_bindgen]
    impl AsrFileJob {
        #[wasm_bindgen(constructor)]
        pub fn new(
            models: &AsrModels,
            lang: &str,
            beam: usize,
            duration_hint: f32,
        ) -> Result<AsrFileJob, JsValue> {
            let m = *models
                .inner
                .as_ref()
                .ok_or_else(|| JsValue::from_str("models freed"))?;
            let tr = tinyasr::Transcription::new(m, lang, beam.max(1))
                .map_err(|e| JsValue::from_str(&format!("transcription: {e}")))?;
            Ok(AsrFileJob {
                inner: unsafe {
                    std::mem::transmute::<tinyasr::Transcription<'_>, tinyasr::Transcription<'static>>(
                        tr,
                    )
                },
                audio: Vec::new(),
                pos: 0,
                finished: false,
                language: lang.to_owned(),
                transcript: None,
                duration_hint,
            })
        }

        /// Append audio (16 kHz mono) — call any number of times before finish.
        pub fn push_audio(&mut self, pcm: &[f32]) {
            self.audio.extend_from_slice(pcm);
        }

        /// Progress 0..1 while running; returns null when done (check `result_json`).
        pub fn poll(&mut self) -> Result<Option<f32>, JsValue> {
            if self.finished {
                return Ok(None);
            }
            const CHUNK: usize = 16_000;
            if self.pos < self.audio.len() {
                let end = (self.pos + CHUNK).min(self.audio.len());
                self.inner.push(&self.audio[self.pos..end]);
                self.pos = end;
                let total = self.inner.duration().max(self.duration_hint).max(0.01);
                return Ok(Some((self.inner.position() / total).clamp(0.0, 1.0)));
            }
            self.inner.finish();
            let mut words: Vec<WasmWord> = Vec::new();
            while let Some(run) = self.inner.next() {
                for w in run {
                    words.push(WasmWord {
                        text: w.text,
                        start: w.start,
                        end: w.end,
                        join: w.join,
                    });
                }
            }
            self.transcript = Some(words);
            self.finished = true;
            Ok(None)
        }

        /// Final words as JSON array — available once `poll` returned null.
        pub fn result_json(&self) -> Result<JsValue, JsValue> {
            serde_wasm_bindgen::to_value(&self.transcript)
                .map_err(|e| JsValue::from_str(&e.to_string()))
        }

        pub fn lang(&self) -> String {
            self.language.clone()
        }
    }
}
