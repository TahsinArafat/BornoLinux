//! Original Borno matcher over the pinned classic rules published by Mehdi Hasan Khan (MIT).
//! The Rust engine neither loads files nor queries a dictionary during typing.
use std::borrow::Cow;

#[rustfmt::skip]
mod table;

#[derive(Clone, Copy)]
enum Side {
    Before,
    After,
}

#[derive(Clone, Copy)]
enum Scope {
    Vowel,
    Consonant,
    Boundary,
    Exact(&'static [u8]),
}

struct Condition {
    side: Side,
    scope: Scope,
    invert: bool,
}

struct Contextual {
    text: &'static str,
    checks: &'static [Condition],
}

struct Pattern {
    key: &'static [u8],
    text: &'static str,
    contexts: &'static [Contextual],
}

/// Manual key rules, not the optional dictionary-enabled Windows mode.
pub(crate) fn accepts(key: u8) -> bool {
    key.is_ascii_alphanumeric() || matches!(key, 36 | 44 | 46 | 58 | 94 | 96)
}

fn folded(key: u8) -> u8 {
    if b"oiudgjnrstyz".contains(&key.to_ascii_lowercase()) {
        key
    } else {
        key.to_ascii_lowercase()
    }
}

fn vowel(key: u8) -> bool {
    b"aeiou".contains(&key.to_ascii_lowercase())
}

fn consonant(key: u8) -> bool {
    key.is_ascii_alphabetic() && !vowel(key)
}

fn test(rule: &Condition, text: &[u8], start: usize, end: usize) -> bool {
    let (adjacent, before) = match rule.side {
        Side::Before => (
            start.checked_sub(1).and_then(|i| text.get(i)).copied(),
            true,
        ),
        Side::After => (text.get(end).copied(), false),
    };
    let matched = match rule.scope {
        Scope::Vowel => adjacent.is_some_and(vowel),
        Scope::Consonant => adjacent.is_some_and(consonant),
        Scope::Boundary => adjacent.is_none_or(|byte| !byte.is_ascii_alphabetic()),
        Scope::Exact(needle) => {
            if before {
                text[..start].ends_with(needle)
            } else {
                text[end..].starts_with(needle)
            }
        }
    };
    matched != rule.invert
}

pub(crate) fn append(raw: &[u8], output: &mut String) {
    // Public input is split into ASCII transliteration runs by the caller.
    // Keep the Linux boundary safe for future callers and preserve Unicode.
    if !raw.is_ascii() {
        output.push_str(&String::from_utf8_lossy(raw));
        return;
    }
    // Interactive compositions never exceed this stack buffer; the bulk CLI
    // can handle longer words without extending an untrusted stack frame.
    let mut short = [0u8; crate::MAX_TOKENS];
    let normalized: Cow<'_, [u8]> = if raw.iter().all(|&key| folded(key) == key) {
        Cow::Borrowed(raw)
    } else if let Some(storage) = short.get_mut(..raw.len()) {
        for (cell, key) in storage.iter_mut().zip(raw.iter().copied()) {
            *cell = folded(key);
        }
        Cow::Borrowed(storage)
    } else {
        Cow::Owned(raw.iter().copied().map(folded).collect())
    };

    let mut at = 0;
    while at < normalized.len() {
        let rest = &normalized[at..];
        let Some(hit) = table::bucket(rest[0])
            .iter()
            .find(|item| rest.starts_with(item.key))
        else {
            output.push(char::from(rest[0]));
            at += 1;
            continue;
        };
        let end = at + hit.key.len();
        // Borno retains decimal, time and ratio punctuation from previous betas.
        if matches!(hit.key, b":" | b".") && normalized.get(end).is_some_and(u8::is_ascii_digit) {
            output.push(char::from(hit.key[0]));
            at = end;
            continue;
        }
        let text = hit
            .contexts
            .iter()
            .find(|variant| {
                variant
                    .checks
                    .iter()
                    .all(|rule| test(rule, &normalized, at, end))
            })
            .map_or(hit.text, |variant| variant.text);
        output.push_str(text);
        at = end;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn convert(raw: &str) -> String {
        let mut output = String::new();
        append(raw.as_bytes(), &mut output);
        output
    }

    #[test]
    fn classic_vowels_conjuncts_marks_and_distinguishing_examples() {
        for (input, expected) in [
            ("ami", "আমি"),
            ("bangla", "বাংলা"),
            ("onek", "অনেক"),
            ("boi", "বই"),
            ("grriho", "গৃহ"),
            ("OIrabot", "ঐরাবত"),
            ("eegol", "ঈগল"),
            ("eki", "একি"),
            ("ek\u{60}i", "একই"),
            ("kI", "কী"),
            ("t\u{60}\u{60}", "ৎ"),
            ("ngO", "ঙ্গো"),
            ("skl", "স্ক্ল"),
            ("rrk", "র্ক"),
            ("rZ", "র\u{200D}্য"),
            ("12.3", "১২.৩"),
            (".5", ".৫"),
            ("12:30", "১২:৩০"),
            ("1::2 k:", "১ঃ:২ কঃ"),
            ("o\u{60}", ""),
            ("k:", "কঃ"),
            ("J", "জ"),
        ] {
            assert_eq!(convert(input), expected, "{input}");
        }
    }

    #[test]
    fn mixed_utf8_is_kept_and_invalid_raw_bytes_cannot_panic() {
        use crate::{transliterate_with_profile, Profile};
        assert_eq!(
            transliterate_with_profile("ami🙂 বাংলা naïve মর্যাদা", Profile::Avro),
            "আমি🙂 বাংলা নাïভে মর্যাদা"
        );
        let mut output = String::new();
        append("ভালো♬".as_bytes(), &mut output);
        append(&[0xff], &mut output);
        assert_eq!(output, "ভালো♬�");
    }

    #[test]
    fn context_boundaries_and_long_input_are_deterministic() {
        assert_eq!(convert(&"aka".repeat(2048)), "আকা".repeat(2048));
        // Single-key ASCII without a matching pattern is retained.
        assert_eq!(convert("@"), "@");
        assert!(accepts(b'.'));
        assert!(!accepts(b' '));
    }
}
