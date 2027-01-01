//! `post-process` — lightweight, 100% local text cleanup + subtitle/text exporters.
//!
//! Everything here is pure text manipulation: no ML, no network, no cloud.

pub mod exporters;
pub mod normalizer;
pub mod spoken;

pub use exporters::{export, ExportFormat};
pub use normalizer::{normalize_persian, NormalizeOptions};
pub use spoken::{apply_spoken_punctuation, SpokenPunctuation};

use asr_core::Transcript;

/// Convenience one-shot: normalize + optional spoken punctuation over a transcript's words.
pub fn cleanup_transcript(
    t: &Transcript,
    opts: &NormalizeOptions,
    spoken: Option<SpokenPunctuation>,
) -> Transcript {
    let mut out = t.clone();
    for w in &mut out.words {
        w.text = normalize_persian(&w.text, opts);
    }
    if let Some(sp) = spoken {
        out.words = apply_spoken_punctuation(&out.words, sp);
    }
    out.segments = asr_core::split_segments(&out.words);
    for seg in &mut out.segments {
        seg.punctuated = spoken.is_some()
            || seg
                .words
                .iter()
                .any(|w| w.text.ends_with(['.', '،', '!', '؟']));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use asr_core::Word;

    #[test]
    fn cleanup_applies_everything() {
        let t = Transcript::from_words(
            Some("fa"),
            vec![
                Word::new("سلام", 0.0, 0.3),
                Word::new("نقطه", 0.4, 0.6),
                Word::new("2", 0.7, 0.9),
            ],
        );
        let out = cleanup_transcript(
            &t,
            &NormalizeOptions {
                persian_digits: true,
                ..Default::default()
            },
            Some(SpokenPunctuation::Persian),
        );
        assert_eq!(out.words[0].text, "سلام.");
        assert_eq!(out.words[1].text, "۲");
    }
}
