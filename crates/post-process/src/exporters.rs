//! Exporters: `.txt`, `.srt`, `.vtt`, `.json` — all offline, word-timestamp aware.

use crate::normalizer::{is_persian_dominant, to_ascii_digits};
use asr_core::{Transcript, Word};
use serde::{Deserialize, Serialize};
use std::fmt::Write as _;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ExportFormat {
    Txt,
    Srt,
    Vtt,
    Json,
}

/// Timecode for SRT: `00:00:01,400`
fn srt_time(t: f32) -> String {
    let total_ms = (t.max(0.0) * 1000.0).round() as u64;
    let h = total_ms / 3_600_000;
    let m = (total_ms % 3_600_000) / 60_000;
    let s = (total_ms % 60_000) / 1000;
    let ms = total_ms % 1000;
    format!("{h:02}:{m:02}:{s:02},{ms:03}")
}

/// Timecode for VTT: `00:00:01.400`
fn vtt_time(t: f32) -> String {
    srt_time(t).replace(',', ".")
}

fn chunk_words(words: &[Word], max_chars: usize) -> Vec<&[Word]> {
    let mut chunks = Vec::new();
    let mut start = 0usize;
    let mut chars = 0usize;
    for (i, w) in words.iter().enumerate() {
        chars += w.text.chars().count() + 1;
        let ends_sentence = w
            .text
            .ends_with(['.', '!', '?', '۔', '؟', '！', '？', '。']);
        let big_gap = i + 1 < words.len() && words[i + 1].start - w.end >= 0.6;
        if (ends_sentence || big_gap || chars > max_chars) && i + 1 < words.len() {
            chunks.push(&words[start..=i]);
            start = i + 1;
            chars = 0;
        }
    }
    if start < words.len() {
        chunks.push(&words[start..]);
    }
    chunks
}

/// Export a transcript in the given format.
pub fn export(t: &Transcript, format: ExportFormat) -> String {
    match format {
        ExportFormat::Txt => export_txt(t),
        ExportFormat::Srt => export_srt(t),
        ExportFormat::Vtt => export_vtt(t),
        ExportFormat::Json => export_json(t),
    }
}

/// Plain text: one paragraph per segment, preserving explicit newlines.
pub fn export_txt(t: &Transcript) -> String {
    let mut out = String::new();
    for seg in &t.segments {
        let mut line = seg
            .words
            .iter()
            .map(|w| w.text.as_str())
            .collect::<Vec<_>>()
            .join(" ");
        if is_persian_dominant(&line) {
            line = to_ascii_digits(&line);
        }
        let _ = writeln!(out, "{line}");
    }
    if t.segments.is_empty() {
        out.push_str(&t.text());
        out.push('\n');
    }
    out
}

/// SRT with ~7-word cue chunks respecting sentence boundaries.
pub fn export_srt(t: &Transcript) -> String {
    let mut out = String::new();
    for (i, chunk) in chunk_words(&t.words, 60).into_iter().enumerate() {
        let start = chunk[0].start;
        let end = chunk[chunk.len() - 1].end;
        let _ = writeln!(out, "{}", i + 1);
        let _ = writeln!(out, "{} --> {}", srt_time(start), srt_time(end));
        let _ = writeln!(out, "{}", join_cue(chunk));
        out.push('\n');
    }
    out
}

/// WebVTT (WEBVTT header, dot timecodes).
pub fn export_vtt(t: &Transcript) -> String {
    let mut out = String::from("WEBVTT\n\n");
    for (i, chunk) in chunk_words(&t.words, 60).into_iter().enumerate() {
        let start = chunk[0].start;
        let end = chunk[chunk.len() - 1].end;
        let _ = writeln!(out, "{}", i + 1);
        let _ = writeln!(out, "{} --> {}", vtt_time(start), vtt_time(end));
        let _ = writeln!(out, "{}", join_cue(chunk));
        out.push('\n');
    }
    out
}

#[derive(Serialize, Deserialize)]
struct JsonWord<'a> {
    text: &'a str,
    start: f32,
    end: f32,
}

#[derive(Serialize, Deserialize)]
struct JsonOut<'a> {
    language: Option<&'a str>,
    duration: f32,
    text: String,
    words: Vec<JsonWord<'a>>,
}

fn export_json(t: &Transcript) -> String {
    let out = JsonOut {
        language: t.language.as_deref(),
        duration: t.duration(),
        text: t.text(),
        words: t
            .words
            .iter()
            .map(|w| JsonWord {
                text: &w.text,
                start: w.start,
                end: w.end,
            })
            .collect(),
    };
    serde_json::to_string_pretty(&out).unwrap_or_else(|_| "{}".into())
}

fn join_cue(chunk: &[Word]) -> String {
    let mut s = chunk
        .iter()
        .map(|w| w.text.as_str())
        .collect::<Vec<_>>()
        .join(" ");
    while s.contains(" \n") {
        s = s.replace(" \n", "\n");
    }
    while s.contains("\n ") {
        s = s.replace("\n ", "\n");
    }
    s.trim().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use asr_core::Word;

    fn sample() -> Transcript {
        Transcript::from_words(
            Some("en"),
            vec![
                Word::new("hello", 0.0, 0.3),
                Word::new("world", 0.4, 0.8),
                Word::new("second", 1.6, 2.0),
                Word::new("line", 2.1, 2.5),
            ],
        )
    }

    #[test]
    fn srt_format() {
        let s = export(&sample(), ExportFormat::Srt);
        assert!(s.starts_with("1\n"));
        assert!(s.contains("00:00:00,000 --> 00:00:00,800"));
        assert!(s.contains("hello world"));
        assert!(s.contains("00:00:01,600 --> 00:00:02,500"));
    }

    #[test]
    fn vtt_format() {
        let v = export(&sample(), ExportFormat::Vtt);
        assert!(v.starts_with("WEBVTT"));
        assert!(v.contains("00:00:00.000 --> 00:00:00.800"));
    }

    #[test]
    fn txt_two_paragraphs() {
        let x = export(&sample(), ExportFormat::Txt);
        assert_eq!(x, "hello world\nsecond line\n");
    }

    #[test]
    fn json_has_words() {
        let j = export(&sample(), ExportFormat::Json);
        let v: serde_json::Value = serde_json::from_str(&j).unwrap();
        assert_eq!(v["language"], "en");
        assert_eq!(v["words"].as_array().unwrap().len(), 4);
        assert!((v["duration"].as_f64().unwrap() - 2.5).abs() < 1e-4);
    }

    #[test]
    fn empty_transcript_exports() {
        let t = Transcript::default();
        assert_eq!(export(&t, ExportFormat::Srt), "");
        assert_eq!(export(&t, ExportFormat::Vtt), "WEBVTT\n\n");
        assert_eq!(export(&t, ExportFormat::Txt), "\n");
    }

    #[test]
    fn srt_time_formatting() {
        assert_eq!(srt_time(1.4), "00:00:01,400");
        assert_eq!(vtt_time(1.4), "00:00:01.400");
        assert_eq!(srt_time(3661.25), "01:01:01,250");
    }
}
