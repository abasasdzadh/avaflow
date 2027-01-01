//! `tinyasr-adapter` — binds the upstream **tinyasr** engine (Apache-2.0,
//! git-pinned ≥ `ded454f`, including the latest Zapformer streaming fixes)
//! to AvaFlow's [`asr_core`] traits.
//!
//! AvaFlow never copies engine code: this crate is a thin, well-typed
//! translation layer (16 kHz mono f32 in → [`asr_core`] events out).
//!
//! Mapping notes (from upstream `src/`):
//! * `Models::load(Files { asr, vad })` ← `.tzf` payload + Silero VAD `.onnx`
//! * `Session::push` → `Vec<Event>` (`Commit`/`Replace`/`Partial`/`Eou`)
//! * auto language: upstream requires exactly one language — when the user
//!   has not pinned one, we run `lid::Model::detect` (tinylid) over the
//!   first ~2 s of speech, restricted to the pack's own languages.
//! * hotwords → `Session::set_context_phrases` (Context Biasing)
//! * full-context second pass → `Transcription` (Iterator of word runs)

use asr_core::{
    AsrEngine, EngineConfig, EngineError, FileTranscriber, StreamEvent, StreamingSession,
    Transcript, TranscriptProgress, Word,
};
use std::sync::Arc;
use tinyasr::Event;

pub use tinyasr;

/// Amount of audio (samples @16 kHz) buffered before tinylid decides.
const AUTO_DETECT_BUFFER: usize = 16_000 * 2;

/// A loaded model bundle (acoustic pack + Silero VAD, optional tinylid).
pub struct TinyAsrEngine {
    models: Arc<tinyasr::Models>,
    pack_id: String,
    languages: Vec<String>,
    lid: Option<Arc<tinyasr::lid::Model>>,
}

impl TinyAsrEngine {
    /// Load from pack bytes. `asr` is the decompressed `.tzf` payload,
    /// `vad` the decompressed Silero `.onnx` payload.
    pub fn from_bytes(pack_id: &str, asr: &[u8], vad: &[u8]) -> Result<Self, EngineError> {
        let models = tinyasr::Models::load(tinyasr::Files { asr, vad })
            .map_err(|e| EngineError::Engine(format!("tinyasr load: {e}")))?;
        Ok(Self::wrap(pack_id, models, None))
    }

    /// Load from decompressed files on disk (Model Manager verified files).
    pub fn from_files(
        pack_id: &str,
        asr_path: &std::path::Path,
        vad_path: &std::path::Path,
    ) -> Result<Self, EngineError> {
        let models = tinyasr::Models::load_file(asr_path, vad_path)
            .map_err(|e| EngineError::Engine(format!("tinyasr load_file: {e}")))?;
        Ok(Self::wrap(pack_id, models, None))
    }

    /// Attach tinylid for the Auto-Detect preset. `lid` bytes = decompressed
    /// `tinylid.bin` payload.
    pub fn with_lid(mut self, lid_bytes: &[u8]) -> Result<Self, EngineError> {
        let lid = tinyasr::lid::Model::from_bytes(lid_bytes)
            .map_err(|e| EngineError::Engine(format!("tinylid load: {e}")))?;
        self.lid = Some(Arc::new(lid));
        Ok(self)
    }

    /// Attach the optional paragrapher (tinypar) for automatic paragraphs.
    /// Must be called before the engine is shared across threads.
    pub fn set_paragrapher(&mut self, para_bytes: &[u8]) -> Result<(), EngineError> {
        let models = Arc::get_mut(&mut self.models)
            .ok_or_else(|| EngineError::Engine("engine already shared".into()))?;
        models
            .set_para(Some(para_bytes))
            .map_err(|e| EngineError::Engine(format!("tinyasr set_para: {e}")))
    }

    fn wrap(
        pack_id: &str,
        mut models: tinyasr::Models,
        lid: Option<Arc<tinyasr::lid::Model>>,
    ) -> Self {
        let threads = std::thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(2);
        models.set_threads(threads.max(1));
        let languages = models.langs().into_iter().map(str::to_owned).collect();
        Self {
            models: Arc::new(models),
            pack_id: pack_id.to_owned(),
            languages,
            lid,
        }
    }

    fn opts(cfg: &EngineConfig) -> tinyasr::Options {
        tinyasr::Options {
            beam: cfg.beam.max(1),
            ..Default::default()
        }
    }

    fn hotwords(cfg: &EngineConfig) -> Vec<String> {
        cfg.hotwords
            .iter()
            .filter(|h| !h.trim().is_empty())
            .cloned()
            .collect()
    }
}

impl AsrEngine for TinyAsrEngine {
    fn languages(&self) -> Vec<String> {
        self.languages.clone()
    }

    fn pack_id(&self) -> &str {
        &self.pack_id
    }

    fn open_session(
        &self,
        cfg: &EngineConfig,
    ) -> Result<Box<dyn StreamingSession + '_>, EngineError> {
        let candidates: Vec<String> = self.languages.clone();
        let hotwords = Self::hotwords(cfg);
        match &cfg.language {
            Some(lang) => {
                if !self.languages.iter().any(|l| {
                    l.eq_ignore_ascii_case(lang)
                        || l.split(['-', '_']).next() == Some(lang.as_str())
                }) {
                    return Err(EngineError::UnsupportedLanguage {
                        lang: lang.clone(),
                        pack: self.pack_id.clone(),
                    });
                }
                let mut session = tinyasr::Session::new(&self.models, lang, Self::opts(cfg))
                    .map_err(|e| EngineError::Engine(format!("session: {e}")))?;
                if !hotwords.is_empty() {
                    session.set_context_phrases(
                        &hotwords.iter().map(String::as_str).collect::<Vec<_>>(),
                        0.0,
                    );
                }
                Ok(Box::new(TinySession::live(
                    session,
                    cfg.beam.max(1),
                    hotwords,
                    cfg.language.clone(),
                )))
            }
            None => {
                // Auto-detect: buffer ~2 s, then tinylid over the pack's languages.
                let lid = self.lid.clone().ok_or_else(|| {
                    EngineError::Engine(
                        "auto-detect requires tinylid (install the TinyLID module)".into(),
                    )
                })?;
                Ok(Box::new(TinySession::auto_detect(
                    &self.models,
                    lid,
                    candidates,
                    cfg.beam.max(1),
                    hotwords,
                )))
            }
        }
    }

    fn open_file_job(
        &self,
        cfg: &EngineConfig,
        audio: Vec<f32>,
    ) -> Result<Box<dyn FileTranscriber + '_>, EngineError> {
        // Full-context pass: language required (streaming pass already chose one,
        // or the UI pins it). Auto here = first language of the pack.
        let lang = match &cfg.language {
            Some(l) => l.clone(),
            None => self
                .languages
                .first()
                .cloned()
                .unwrap_or_else(|| "en".into()),
        };
        let mut tr = tinyasr::Transcription::new(&self.models, &lang, cfg.beam.max(1))
            .map_err(|e| EngineError::Engine(format!("transcription: {e}")))?;
        let hotwords = Self::hotwords(cfg);
        if !hotwords.is_empty() {
            tr.set_context_phrases(
                &hotwords.iter().map(String::as_str).collect::<Vec<_>>(),
                0.0,
            );
        }
        Ok(Box::new(TinyFile {
            tr,
            audio,
            pos: 0,
            finished: false,
            transcript: None,
            language: lang,
        }))
    }
}

/// Live streaming session (possibly with lazy tinylid auto-detect).
pub struct TinySession<'m> {
    state: SessionState<'m>,
    beam: usize,
    hotwords: Vec<String>,
    lang_hint: Option<String>,
    finalized: Vec<Word>,
}

#[allow(clippy::large_enum_variant)]
enum SessionState<'m> {
    /// Auto-detect pending: buffering audio.
    Detecting {
        models: &'m tinyasr::Models,
        lid: Arc<tinyasr::lid::Model>,
        candidates: Vec<String>,
        buffer: Vec<f32>,
    },
    /// Decoding live.
    Live(tinyasr::Session<'m>),
}

impl<'m> TinySession<'m> {
    fn live(
        session: tinyasr::Session<'m>,
        beam: usize,
        hotwords: Vec<String>,
        lang_hint: Option<String>,
    ) -> Self {
        Self {
            state: SessionState::Live(session),
            beam,
            hotwords,
            lang_hint,
            finalized: Vec::new(),
        }
    }

    fn auto_detect(
        models: &'m tinyasr::Models,
        lid: Arc<tinyasr::lid::Model>,
        candidates: Vec<String>,
        beam: usize,
        hotwords: Vec<String>,
    ) -> Self {
        Self {
            state: SessionState::Detecting {
                models,
                lid,
                candidates,
                buffer: Vec::with_capacity(AUTO_DETECT_BUFFER + 1024),
            },
            beam,
            hotwords,
            lang_hint: None,
            finalized: Vec::new(),
        }
    }

    fn map_events(events: &[Event], words_out: &mut Vec<Word>) -> Vec<StreamEvent> {
        let mut out = Vec::new();
        for ev in events {
            match ev {
                Event::Commit(ws) => {
                    words_out.extend(ws.iter().map(|w| Word {
                        text: w.text.clone(),
                        start: w.start,
                        end: w.end,
                        join: w.join,
                    }));
                    out.push(StreamEvent::Finalized {
                        words: words_out.clone(),
                    });
                }
                Event::Replace(ws) => {
                    // tinypar refined everything: restart the finalized list.
                    *words_out = ws
                        .iter()
                        .map(|w| Word {
                            text: w.text.clone(),
                            start: w.start,
                            end: w.end,
                            join: w.join,
                        })
                        .collect();
                    out.push(StreamEvent::Finalized {
                        words: words_out.clone(),
                    });
                }
                Event::Partial { open, tail } => {
                    let mut text = String::new();
                    for w in open.iter().chain(tail.iter()) {
                        if w.join && !text.is_empty() {
                        } else if !text.is_empty() {
                            text.push(' ');
                        }
                        text.push_str(&w.text);
                    }
                    if !text.is_empty() {
                        out.push(StreamEvent::Partial { text });
                    }
                }
                Event::Eou { .. } => out.push(StreamEvent::EndOfTurn),
            }
        }
        out
    }
}

impl StreamingSession for TinySession<'_> {
    fn push(&mut self, pcm: &[f32]) -> Vec<StreamEvent> {
        if pcm.is_empty() {
            return Vec::new();
        }
        match &mut self.state {
            SessionState::Live(s) => Self::map_events(&s.push(pcm), &mut self.finalized),
            SessionState::Detecting {
                models,
                lid,
                candidates,
                buffer,
            } => {
                buffer.extend_from_slice(pcm);
                if buffer.len() < AUTO_DETECT_BUFFER {
                    return Vec::new();
                }
                let langs: Vec<&str> = candidates.iter().map(String::as_str).collect();
                let detected = lid
                    .detect(&*buffer, &langs)
                    .unwrap_or_else(|| (langs.first().copied().unwrap_or("en").to_string(), 0.0));
                let mut session = tinyasr::Session::new(
                    models,
                    &detected.0,
                    tinyasr::Options {
                        beam: self.beam,
                        ..Default::default()
                    },
                )
                .map_err(|e| EngineError::Engine(format!("session: {e}")))
                .expect("session with detected language");
                if !self.hotwords.is_empty() {
                    session.set_context_phrases(
                        &self.hotwords.iter().map(String::as_str).collect::<Vec<_>>(),
                        0.0,
                    );
                }
                let buffered = std::mem::take(buffer);
                self.lang_hint = Some(detected.0.to_owned());
                let mut events = vec![StreamEvent::LanguageChanged {
                    language: detected.0.to_owned(),
                }];
                self.state = SessionState::Live(session);
                if let SessionState::Live(s) = &mut self.state {
                    events.extend(Self::map_events(&s.push(&buffered), &mut self.finalized));
                }
                events
            }
        }
    }

    fn finish(&mut self) -> Vec<StreamEvent> {
        match &mut self.state {
            SessionState::Live(s) => {
                let mut ev = Self::map_events(&s.finish(), &mut self.finalized);
                ev.push(StreamEvent::EndOfTurn);
                ev
            }
            SessionState::Detecting { .. } => {
                // Never got enough speech to detect — nothing finalized.
                vec![StreamEvent::EndOfTurn]
            }
        }
    }

    fn finalized_words(&self) -> &[Word] {
        &self.finalized
    }
}

/// Full-context transcription of a complete audio buffer (second pass).
pub struct TinyFile<'m> {
    tr: tinyasr::Transcription<'m>,
    audio: Vec<f32>,
    pos: usize,
    finished: bool,
    transcript: Option<Transcript>,
    language: String,
}

const FILE_CHUNK: usize = 16_000; // 1 s per poll

impl FileTranscriber for TinyFile<'_> {
    fn poll(&mut self) -> Option<Result<TranscriptProgress, EngineError>> {
        if self.finished {
            return None;
        }
        if self.pos < self.audio.len() {
            let end = (self.pos + FILE_CHUNK).min(self.audio.len());
            self.tr.push(&self.audio[self.pos..end]);
            self.pos = end;
            let duration = self.tr.duration();
            let position = self.tr.position();
            let progress = if duration > 0.0 {
                (position / duration).clamp(0.0, 1.0)
            } else {
                0.0
            };
            return Some(Ok(TranscriptProgress {
                progress,
                position_seconds: position,
            }));
        }
        // Audio fully pushed → finalize + collect.
        self.tr.finish();
        let mut words: Vec<Word> = Vec::new();
        for run in self.tr.by_ref() {
            for w in run {
                words.push(Word {
                    text: w.text,
                    start: w.start,
                    end: w.end,
                    join: w.join,
                });
            }
        }
        self.transcript = Some(Transcript::from_words(Some(&self.language.clone()), words));
        self.finished = true;
        None
    }

    fn transcript(&self) -> Transcript {
        self.transcript.clone().unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn garbage_pack_bytes_fail_cleanly() {
        let err = TinyAsrEngine::from_bytes("fake", b"not a model", b"not vad");
        assert!(err.is_err());
    }

    #[test]
    fn map_events_commit_to_finalized() {
        let mut words = Vec::new();
        let evs = vec![Event::Commit(vec![tinyasr::Word {
            text: "سلام".into(),
            start: 0.0,
            end: 0.3,
            join: false,
        }])];
        let out = TinySession::map_events(&evs, &mut words);
        assert_eq!(words.len(), 1);
        assert!(matches!(out[0], StreamEvent::Finalized { .. }));
    }

    #[test]
    fn map_events_partial_text() {
        let evs = vec![Event::Partial {
            open: vec![tinyasr::Word {
                text: "hello".into(),
                start: 0.0,
                end: 0.2,
                join: false,
            }],
            tail: vec![tinyasr::Word {
                text: "wor".into(),
                start: 0.3,
                end: 0.4,
                join: false,
            }],
        }];
        let mut words = Vec::new();
        let out = TinySession::map_events(&evs, &mut words);
        match &out[0] {
            StreamEvent::Partial { text } => assert_eq!(text, "hello wor"),
            other => panic!("expected partial, got {other:?}"),
        }
    }

    #[test]
    fn map_events_cjk_join() {
        let evs = vec![Event::Partial {
            open: vec![
                tinyasr::Word {
                    text: "你".into(),
                    start: 0.0,
                    end: 0.1,
                    join: false,
                },
                tinyasr::Word {
                    text: "好".into(),
                    start: 0.1,
                    end: 0.2,
                    join: true,
                },
            ],
            tail: vec![],
        }];
        let mut words = Vec::new();
        let out = TinySession::map_events(&evs, &mut words);
        match &out[0] {
            StreamEvent::Partial { text } => assert_eq!(text, "你好"),
            other => panic!("expected partial, got {other:?}"),
        }
    }

    #[test]
    fn map_events_eou() {
        let mut words = Vec::new();
        let out = TinySession::map_events(&[Event::Eou { at: 1.0, p: 0.9 }], &mut words);
        assert!(matches!(out[0], StreamEvent::EndOfTurn));
    }
}
