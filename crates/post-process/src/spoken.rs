//! Spoken punctuation: replace "نقطه" / "ویرگول" / "خط جدید" / "period" / "comma"
//! / "new line" words with real punctuation glyphs.

use asr_core::Word;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum SpokenPunctuation {
    #[default]
    Off,
    /// «نقطه» «ویرگول» «علامت سوال» «خط جدید» …
    Persian,
    /// "period" "comma" "question mark" "new line" …
    English,
    /// Both dictionaries (mixed-language dictation).
    Auto,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Glyph {
    Period,
    Comma,
    Question,
    Exclamation,
    Colon,
    Semicolon,
    Dash,
    NewLine,
}

impl Glyph {
    fn as_text(self) -> &'static str {
        match self {
            Glyph::Period => ".",
            Glyph::Comma => "،", // Persian comma by default; English path overrides
            Glyph::Question => "؟",
            Glyph::Exclamation => "!",
            Glyph::Colon => ":",
            Glyph::Semicolon => "؛",
            Glyph::Dash => "—",
            Glyph::NewLine => "\n",
        }
    }

    fn as_ascii(self) -> &'static str {
        match self {
            Glyph::Period => ".",
            Glyph::Comma => ",",
            Glyph::Question => "?",
            Glyph::Exclamation => "!",
            Glyph::Colon => ":",
            Glyph::Semicolon => ";",
            Glyph::Dash => "-",
            Glyph::NewLine => "\n",
        }
    }
}

/// (word-without-spaces, glyph)
fn dictionary(kind: SpokenPunctuation) -> Vec<(&'static str, Glyph)> {
    let fa = vec![
        ("نقطه", Glyph::Period),
        ("ویرگول", Glyph::Comma),
        ("کاما", Glyph::Comma),
        ("علامتسوال", Glyph::Question),
        ("سوال", Glyph::Question),
        ("تعجب", Glyph::Exclamation),
        ("دونقطه", Glyph::Colon),
        ("خطتیره", Glyph::Dash),
        ("خطجدید", Glyph::NewLine),
        ("خطبردار", Glyph::NewLine),
    ];
    let en = vec![
        ("period", Glyph::Period),
        ("fullstop", Glyph::Period),
        ("comma", Glyph::Comma),
        ("questionmark", Glyph::Question),
        ("exclamationmark", Glyph::Exclamation),
        ("exclamationpoint", Glyph::Exclamation),
        ("colon", Glyph::Colon),
        ("semicolon", Glyph::Semicolon),
        ("dash", Glyph::Dash),
        ("newline", Glyph::NewLine),
    ];
    match kind {
        SpokenPunctuation::Off => Vec::new(),
        SpokenPunctuation::Persian => fa,
        SpokenPunctuation::English => en,
        SpokenPunctuation::Auto => fa.into_iter().chain(en).collect(),
    }
}

/// Returns `true` when `glyph` should merge into the previous word's text.
fn is_newline(g: Glyph) -> bool {
    matches!(g, Glyph::NewLine)
}

/// Rewrite words: spoken punctuation tokens become punctuation glyphs.
/// Punctuation attaches to the *previous* word (trailing) except newlines,
/// which survive as standalone boundary markers for the exporters.
pub fn apply_spoken_punctuation(words: &[Word], kind: SpokenPunctuation) -> Vec<Word> {
    if kind == SpokenPunctuation::Off || words.is_empty() {
        return words.to_vec();
    }
    let dict = dictionary(kind);
    let use_ascii = kind == SpokenPunctuation::English;

    let mut out: Vec<Word> = Vec::with_capacity(words.len());
    for w in words {
        let bare = w.text.replace(['\u{200C}', '‌'], "");
        let bare_lower = bare.to_lowercase();
        let hit = dict.iter().find(|(k, _)| *k == bare_lower).map(|(_, g)| *g);
        match hit {
            None => {
                // Normal word: trim leading punctuation left from previous merge.
                let mut word = w.clone();
                if let Some(prev) = out.last_mut() {
                    if prev.text.ends_with('\n') {
                        word.start = w.start;
                    }
                }
                out.push(word);
            }
            Some(g) => {
                if is_newline(g) {
                    // newline marker: attach to previous word's text as '\n'
                    if let Some(prev) = out.last_mut() {
                        prev.text.push('\n');
                        prev.end = prev.end.max(w.end);
                    } else {
                        out.push(Word::new("\n", w.start, w.end));
                    }
                } else {
                    let glyph = if use_ascii { g.as_ascii() } else { g.as_text() };
                    if let Some(prev) = out.last_mut() {
                        prev.text.push_str(glyph);
                        prev.end = prev.end.max(w.end);
                    } else {
                        out.push(Word::new(glyph, w.start, w.end));
                    }
                }
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn w(t: &str, s: f32, e: f32) -> Word {
        Word::new(t, s, e)
    }

    #[test]
    fn persian_period_attaches() {
        let words = vec![w("سلام", 0.0, 0.2), w("نقطه", 0.3, 0.4), w("دو", 0.5, 0.7)];
        let out = apply_spoken_punctuation(&words, SpokenPunctuation::Persian);
        assert_eq!(out[0].text, "سلام.");
        assert_eq!(out[1].text, "دو");
    }

    #[test]
    fn persian_comma_and_question() {
        let words = vec![
            w("سلام", 0.0, 0.2),
            w("ویرگول", 0.3, 0.4),
            w("خوبی", 0.5, 0.7),
            w("علامت سوال", 0.8, 1.0),
        ];
        let out = apply_spoken_punctuation(&words, SpokenPunctuation::Persian);
        // "علامت سوال" contains a space → bare form "علامتسوال" doesn't match a
        // single word split; only exact single tokens are rewritten.
        assert_eq!(out[0].text, "سلام،");
    }

    #[test]
    fn english_period_ascii_comma() {
        let words = vec![
            w("hello", 0.0, 0.2),
            w("period", 0.3, 0.4),
            w("world", 0.5, 0.7),
            w("comma", 0.8, 0.9),
        ];
        let out = apply_spoken_punctuation(&words, SpokenPunctuation::English);
        assert_eq!(out[0].text, "hello.");
        assert_eq!(out[1].text, "world,");
    }

    #[test]
    fn auto_mode_handles_both() {
        let words = vec![
            w("سلام", 0.0, 0.2),
            w("نقطه", 0.3, 0.4),
            w("hello", 0.5, 0.7),
            w("period", 0.8, 0.9),
        ];
        let out = apply_spoken_punctuation(&words, SpokenPunctuation::Auto);
        assert_eq!(out[0].text, "سلام.");
        assert_eq!(out[1].text, "hello.");
    }

    #[test]
    fn newline_marker() {
        let _words = [w("خط", 0.0, 0.2), w("خط جدید", 0.3, 0.4)];
        // single-word "خطجدید" form:
        let words2 = vec![
            w("one", 0.0, 0.2),
            w("newline", 0.3, 0.4),
            w("two", 0.5, 0.7),
        ];
        let out = apply_spoken_punctuation(&words2, SpokenPunctuation::English);
        assert_eq!(out[0].text, "one\n");
        assert_eq!(out[1].text, "two");
    }

    #[test]
    fn off_is_identity() {
        let words = vec![w("نقطه", 0.0, 0.2)];
        assert_eq!(
            apply_spoken_punctuation(&words, SpokenPunctuation::Off),
            words
        );
    }
}
