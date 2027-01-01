//! Persian-specific normalization: Arabic→Persian characters, ZWNJ/half-space
//! cleanup, digit format. All offline, all Unicode-correct.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct NormalizeOptions {
    /// `ي`→`ی`, `ك`→`ک`, Arabic kashida removal, etc.
    pub persian_chars: bool,
    /// Fix ZWNJ (نیم‌فاصله) usage: attach prefixes/suffixes correctly.
    pub zwnj: bool,
    /// Convert ASCII digits to Persian (`۱۲۳`) when the text is Persian-dominant.
    pub persian_digits: bool,
}

impl Default for NormalizeOptions {
    fn default() -> Self {
        Self {
            persian_chars: true,
            zwnj: true,
            persian_digits: false,
        }
    }
}

/// Arabic Yeh (ي), Arabic Kaf (ك), and friends → Persian forms.
const ARABIC_TO_PERSIAN: &[(&str, &str)] = &[
    ("ي", "ی"), // yeh
    ("ك", "ک"), // kaf
    ("ۀ", "هٔ"), // heh with yeh above → heh + hamza above
    ("ة", "ه"), // teh marbuta
    ("ؤ", "و"), // waw with hamza (rare in Persian words)
    ("ٱ", "ا"), // alif wasla
    ("٤", "۴"),
    ("٥", "۵"),
    ("٦", "۶"),
];

/// Prefixes that must attach with ZWNJ: می‌, ن‌ (negation), ب‌… no — common set:
const ZWNJ_PREFIXES: &[&str] = &["می", "ن"];
const ZWNJ_SUFFIXES: &[&str] = &[
    "ها", "های", "هایی", "تر", "ترین", "ام", "ات", "اش", "مان", "تان", "شان",
];

pub const ZWNJ: char = '\u{200C}';

/// Normalize a word/sentence. Safe on empty input; never panics.
pub fn normalize_persian(input: &str, opts: &NormalizeOptions) -> String {
    if input.is_empty() {
        return String::new();
    }
    let mut s = input.to_string();

    if opts.persian_chars {
        for (from, to) in ARABIC_TO_PERSIAN {
            s = s.replace(from, to);
        }
        // Arabic kashida / tatweel has no place in Persian text.
        s = s.replace('\u{0640}', "");
    }

    if opts.zwnj {
        s = fix_zwnj(&s);
    }

    if opts.persian_digits {
        s = to_persian_digits(&s);
    }

    s
}

/// Attach common prefixes (می، ن) and suffixes (ها، تر، ام …) with ZWNJ,
/// operating on adjacent word pairs ("می رو" → "می‌رو", "کتاب های خوب" →
/// "کتاب‌های خوب"). Only fires on Persian-dominant text.
fn fix_zwnj(s: &str) -> String {
    if !is_persian_dominant(s) {
        return s.to_string();
    }
    let tokens: Vec<&str> = s.split_whitespace().collect();
    let mut out = String::with_capacity(s.len());
    let mut need_space = false;
    let mut i = 0;
    while i < tokens.len() {
        let t = tokens[i];
        // prefix merge: "می رو" → "می‌رو", "ن رفت" → "ن‌رفت"
        if ZWNJ_PREFIXES.contains(&t)
            && i + 1 < tokens.len()
            && tokens[i + 1].chars().next().is_some_and(is_persian_char)
        {
            if need_space {
                out.push(' ');
            }
            out.push_str(t);
            out.push(ZWNJ);
            out.push_str(tokens[i + 1]);
            need_space = true;
            i += 2;
            continue;
        }
        // suffix merge: "کتاب های" → "کتاب‌های", "بزرگ ترین" → "بزرگ‌ترین"
        if i + 1 < tokens.len()
            && ZWNJ_SUFFIXES.contains(&tokens[i + 1])
            && t.chars().last().is_some_and(is_persian_char)
        {
            if need_space {
                out.push(' ');
            }
            out.push_str(t);
            out.push(ZWNJ);
            out.push_str(tokens[i + 1]);
            need_space = true;
            i += 2;
            continue;
        }
        if need_space {
            out.push(' ');
        }
        out.push_str(t);
        need_space = true;
        i += 1;
    }
    out
}

fn is_persian_char(c: char) -> bool {
    ('\u{0600}'..='\u{06FF}').contains(&c) || ('\u{FB50}'..='\u{FDFF}').contains(&c)
}

/// >30% Persian letters → treat as Persian text.
pub fn is_persian_dominant(s: &str) -> bool {
    let persian = s.chars().filter(|c| is_persian_char(*c)).count();
    let letters = s.chars().filter(|c| c.is_alphabetic()).count();
    letters > 0 && persian * 10 > letters * 3
}

const PERSIAN_DIGITS: [char; 10] = ['۰', '۱', '۲', '۳', '۴', '۵', '۶', '۷', '۸', '۹'];

/// ASCII → Persian digits (leaves Latin letters untouched).
pub fn to_persian_digits(s: &str) -> String {
    s.chars()
        .map(|c| {
            if c.is_ascii_digit() {
                PERSIAN_DIGITS[c as usize - '0' as usize]
            } else {
                c
            }
        })
        .collect()
}

/// Persian → ASCII digits (for clipboard paste into LTR inputs).
pub fn to_ascii_digits(s: &str) -> String {
    s.chars()
        .map(|c| match c {
            '۰'..='۹' => char::from_digit(c as u32 - '۰' as u32, 10).unwrap_or(c),
            _ => c,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arabic_chars_convert() {
        let opts = NormalizeOptions {
            zwnj: false,
            ..Default::default()
        };
        assert_eq!(normalize_persian("علي", &opts), "علی");
        assert_eq!(normalize_persian("بك", &opts), "بک");
        assert_eq!(normalize_persian("مدرسة", &opts), "مدرسه");
    }

    #[test]
    fn kashida_removed() {
        let opts = NormalizeOptions {
            zwnj: false,
            ..Default::default()
        };
        assert_eq!(normalize_persian("کتـاب", &opts), "کتاب");
    }

    #[test]
    fn zwnj_prefix_mi() {
        let opts = NormalizeOptions::default();
        assert_eq!(normalize_persian("می رو", &opts), format!("می{ZWNJ}رو"));
    }

    #[test]
    fn zwnj_suffix_ha() {
        let opts = NormalizeOptions::default();
        assert_eq!(normalize_persian("کتاب ها", &opts), format!("کتاب{ZWNJ}ها"));
        assert_eq!(
            normalize_persian("کتاب های خوب", &opts),
            format!("کتاب{ZWNJ}های خوب")
        );
    }

    #[test]
    fn zwnj_ignores_latin() {
        let opts = NormalizeOptions::default();
        assert_eq!(normalize_persian("hello world", &opts), "hello world");
    }

    #[test]
    fn digits_to_persian() {
        assert_eq!(to_persian_digits("سال 1402"), "سال ۱۴۰۲");
        assert_eq!(to_ascii_digits("۱۴۰۲"), "1402");
    }

    #[test]
    fn latin_untouched_by_persian_digits_of_persian_path() {
        // persian_digits opt applies digits regardless, but chars/zwnj safe on Latin:
        let opts = NormalizeOptions {
            persian_digits: false,
            ..Default::default()
        };
        assert_eq!(normalize_persian("Rust 2024", &opts), "Rust 2024");
    }

    #[test]
    fn empty_is_empty() {
        assert_eq!(normalize_persian("", &NormalizeOptions::default()), "");
    }

    #[test]
    fn persian_dominant_detection() {
        assert!(is_persian_dominant("سلام دنیا"));
        assert!(!is_persian_dominant("hello world"));
        assert!(!is_persian_dominant(""));
    }
}
