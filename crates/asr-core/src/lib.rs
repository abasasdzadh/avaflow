//! `asr-core` — the engine-agnostic heart of AvaFlow.
//!
//! Defines the shared transcript model ([`Word`], [`Transcript`]), the
//! decoding modes, and the [`AsrEngine`] traits that every backend
//! (tinyasr native, tinyasr WASM, tests/fakes) implements.
//!
//! All audio handed to engines is **mono `f32` PCM at 16 kHz in [-1, 1]**
//! — see `audio-io` for the pipeline that guarantees this.

use serde::{Deserialize, Serialize};

/// The single sample rate every AvaFlow stage operates at.
pub const SAMPLE_RATE: u32 = 16_000;

/// How a transcription is decoded.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub enum DecodingMode {
    /// Live streaming preview — low latency, updates as the user speaks.
    #[default]
    Streaming,
    /// Full-context second pass — higher accuracy, adds punctuation &
    /// casing refinement; runs when audio completes (or on import).
    HighAccuracy,
}

/// A recognized word with second-precision timestamps.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Word {
    pub text: String,
    /// Start time in seconds from the beginning of the audio.
    pub start: f32,
    /// End time in seconds.
    pub end: f32,
    /// Written without a space before this word (Khmer syllables,
    /// Chinese characters). CJK-family display only.
    #[serde(default)]
    pub join: bool,
}

impl Word {
    pub fn new(text: impl Into<String>, start: f32, end: f32) -> Self {
        Self {
            text: text.into(),
            start,
            end,
            join: false,
        }
    }

    pub fn joined(text: impl Into<String>, start: f32, end: f32) -> Self {
        Self {
            text: text.into(),
            start,
            end,
            join: true,
        }
    }

    pub fn duration(&self) -> f32 {
        (self.end - self.start).max(0.0)
    }
}

/// Join words into display text, honoring the `join` (no-space-before) flag.
pub fn join_words(words: &[Word]) -> String {
    let mut out = String::new();
    for w in words {
        if !(w.join && !out.is_empty()) && !out.is_empty() {
            out.push(' ');
        }
        out.push_str(&w.text);
    }
    out
}

/// A paragraph-level segment: a run of words separated by an end-of-turn /
/// paragraph boundary.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Segment {
    pub words: Vec<Word>,
    /// Set when the paragrapher (tinypar) refined this segment's text.
    pub punctuated: bool,
}

impl Segment {
    pub fn text(&self) -> String {
        join_words(&self.words)
    }
}

/// A complete transcription result: words + derived paragraphs + language.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Transcript {
    /// BCP-47-ish language code of the dominant speech (`"fa"`, `"en"`, …).
    pub language: Option<String>,
    pub words: Vec<Word>,
    /// Paragraphs produced by splitting on end-of-turn / tinypar output.
    pub segments: Vec<Segment>,
}

impl Transcript {
    pub fn from_words(language: Option<&str>, words: Vec<Word>) -> Self {
        let language = language.map(str::to_owned);
        let segments = split_segments(&words);
        Self {
            language,
            words,
            segments,
        }
    }

    /// Display text honoring `join` (no-space-before) flags.
    pub fn text(&self) -> String {
        join_words(&self.words)
    }

    /// Total duration in seconds (0 for empty transcripts).
    pub fn duration(&self) -> f32 {
        self.words.last().map(|w| w.end).unwrap_or(0.0)
    }
}

/// Split words into segments at sentence-ending punctuation or gaps > 0.8 s.
pub fn split_segments(words: &[Word]) -> Vec<Segment> {
    let mut segments = Vec::new();
    let mut current: Vec<Word> = Vec::new();
    for w in words {
        if let Some(prev) = current.last() {
            let gap = w.start - prev.end;
            let ends_sentence = prev
                .text
                .ends_with(['.', '!', '?', '۔', '؟', '！', '？', '。']);
            if ends_sentence || gap >= 0.6 {
                segments.push(Segment {
                    words: std::mem::take(&mut current),
                    punctuated: false,
                });
            }
        }
        current.push(w.clone());
    }
    if !current.is_empty() {
        segments.push(Segment {
            words: current,
            punctuated: false,
        });
    }
    segments
}

/// Events emitted while a streaming session runs.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", tag = "type")]
pub enum StreamEvent {
    /// Interim hypothesis for the open sentence (unpunctuated, unstable).
    Partial { text: String },
    /// A sentence/turn finalized; words carry absolute timestamps.
    Finalized { words: Vec<Word> },
    /// Detected spoken-language changed mid-stream (tinylid).
    LanguageChanged { language: String },
    /// End-of-turn detected; silence confirmed the sentence boundary.
    EndOfTurn,
    /// Engine reported an error but the session may continue.
    Warning { message: String },
}

/// Fixed configuration for one engine instance.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct EngineConfig {
    /// Language hint (`"fa"`, `"en"`, …). `None` → auto-detect via tinylid.
    pub language: Option<String>,
    pub beam: usize,
    /// VAD speech probability threshold (0..1).
    pub vad_threshold: f32,
    /// Seconds of silence that finalize a turn.
    pub end_of_turn_silence: f32,
    /// Hotwords / custom vocabulary — biased toward during decoding.
    pub hotwords: Vec<String>,
    /// Maximum decode threads (0 = engine default).
    pub threads: usize,
}

impl Default for EngineConfig {
    fn default() -> Self {
        Self {
            language: None,
            beam: 4,
            vad_threshold: 0.5,
            end_of_turn_silence: 0.7,
            hotwords: Vec::new(),
            threads: 0,
        }
    }
}

/// A loaded, ready-to-use ASR model bundle.
///
/// Sessions and file jobs borrow the engine (models are heavyweight), so
/// callers keep the engine alive while streaming.
pub trait AsrEngine: Send + Sync {
    /// Languages this loaded pack supports (engine's own codes).
    fn languages(&self) -> Vec<String>;

    /// Open a streaming (live dictation) session.
    fn open_session(
        &self,
        cfg: &EngineConfig,
    ) -> Result<Box<dyn StreamingSession + '_>, EngineError>;

    /// Open a full-context file transcription (second pass).
    fn open_file_job(
        &self,
        cfg: &EngineConfig,
        audio: Vec<f32>,
    ) -> Result<Box<dyn FileTranscriber + '_>, EngineError>;

    /// Human-readable pack id, for the UI inspector.
    fn pack_id(&self) -> &str;
}

/// Live streaming recognition (dictation mode).
///
/// NOT `Send`: engines like tinyasr run their own internal worker pool and
/// expect all session calls from one thread — the caller (Tauri command or
/// dictation loop) owns the session on a dedicated thread.
pub trait StreamingSession {
    /// Push 16 kHz mono PCM; returns events produced by this chunk.
    fn push(&mut self, pcm: &[f32]) -> Vec<StreamEvent>;

    /// Finalize the session (flush remaining audio, end the last sentence).
    fn finish(&mut self) -> Vec<StreamEvent>;

    /// Words finalized so far, absolute timestamps.
    fn finalized_words(&self) -> &[Word];
}

/// Full-context transcription of a complete audio buffer.
/// Not `Send` — see [`StreamingSession`].
pub trait FileTranscriber {
    /// Decode the next chunk; returns `None` when finished.
    /// `progress` in 0..1, `position` = decoded seconds.
    fn poll(&mut self) -> Option<Result<TranscriptProgress, EngineError>>;

    /// The final transcript (available once `poll` returned `None`).
    fn transcript(&self) -> Transcript;
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TranscriptProgress {
    pub progress: f32,
    pub position_seconds: f32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TranscriptId(pub i64);

#[derive(Debug, thiserror::Error)]
pub enum EngineError {
    #[error("model pack not loaded: {0}")]
    PackNotLoaded(String),
    #[error("unsupported language {lang:?} for pack {pack:?}")]
    UnsupportedLanguage { lang: String, pack: String },
    #[error("audio format error: {0}")]
    Audio(String),
    #[error("engine error: {0}")]
    Engine(String),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn segments_split_on_sentence_end() {
        let words = vec![
            Word::new("سلام", 0.0, 0.2),
            Word::new("دنیا.", 0.3, 0.5),
            Word::new("خوبی", 1.6, 1.9),
        ];
        let t = Transcript::from_words(Some("fa"), words);
        assert_eq!(t.segments.len(), 2);
        assert_eq!(t.segments[0].text(), "سلام دنیا.");
        assert_eq!(t.language.as_deref(), Some("fa"));
    }

    #[test]
    fn segments_split_on_gap() {
        let words = vec![Word::new("one", 0.0, 0.3), Word::new("two", 2.0, 2.3)];
        let t = Transcript::from_words(None, words);
        assert_eq!(t.segments.len(), 2);
    }

    #[test]
    fn empty_transcript_is_safe() {
        let t = Transcript::default();
        assert_eq!(t.text(), "");
        assert_eq!(t.duration(), 0.0);
        assert!(t.segments.is_empty());
    }

    #[test]
    fn word_json_uses_camel_case() {
        let w = Word::new("hello", 0.5, 0.9);
        let j = serde_json::to_string(&w).unwrap();
        assert!(
            j.contains("\"start\":0.5") && j.contains("\"end\":0.9"),
            "{j}"
        );
    }

    #[test]
    fn segments_map_is_sorted() {
        use std::collections::BTreeMap;
        let mut m: BTreeMap<u32, &str> = BTreeMap::new();
        m.insert(2, "b");
        m.insert(1, "a");
        let vals: Vec<_> = m.values().copied().collect();
        assert_eq!(vals, ["a", "b"]);
    }
}
