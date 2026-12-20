#![forbid(unsafe_code)]

//! The standalone, offline Borno engine. Pure functions and independent
//! sessions; no dictionaries, OS calls, global settings or I/O.

mod avro;
mod fixed;
mod khipro;
mod phonetics;

/// Raw-key cap per interactive composition. The bulk API has no word cap.
pub const MAX_TOKENS: usize = 256;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Profile {
    /// Punctuation/digits belong to the host, as in the M1 Swift ABI path.
    #[default]
    HostKeys,
    /// Standalone Borno profile: punctuation, digits and literal escape are live.
    Borno,
    /// Avro phonetic rules from the original author's pinned MIT source; no dictionary.
    Avro,
    /// Pinned desktop Khipro Classic state machine.
    KhiproClassic,
    /// XKB National/Jatiya UTF-8 positional layers (not a BDS-2018 certification).
    National,
    /// XKB Probhat UTF-8 positional layers.
    Probhat,
    /// Pass through host text and editing keys. No composition.
    Latin,
}

impl Profile {
    pub fn is_fixed(self) -> bool {
        matches!(self, Self::National | Self::Probhat)
    }

    fn accepts(self, byte: u8) -> bool {
        match self {
            Self::HostKeys | Self::Borno => phonetics::accepts(byte, self),
            Self::Avro => avro::accepts(byte),
            Self::KhiproClassic => khipro::accepts(byte),
            Self::National | Self::Probhat | Self::Latin => false,
        }
    }

    fn append(self, raw: &[u8], output: &mut String) {
        if raw.is_empty() {
            return;
        }
        match self {
            Self::HostKeys | Self::Borno => phonetics::append(raw, self, output),
            Self::Avro => avro::append(raw, output),
            Self::KhiproClassic => khipro::append(raw, output),
            Self::National | Self::Probhat | Self::Latin => {}
        }
    }

    fn fixed_key(self, key: u8, shifted: bool, alt: bool) -> Option<&'static str> {
        match self {
            Self::National | Self::Probhat => fixed::map(key, shifted, alt, self == Self::Probhat),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Script {
    #[default]
    Bangla,
    Latin,
}

/// Convert complete UTF-8 text with the standalone core rules. Unsupported
/// scalars, spaces and existing Bangla/foreign text are kept byte for byte.
/// This is a deterministic converter, not language detection or spelling correction.
pub fn transliterate(text: &str) -> String {
    transliterate_with_profile(text, Profile::Borno)
}

pub fn transliterate_with_profile(text: &str, profile: Profile) -> String {
    if profile == Profile::Latin {
        return text.to_owned();
    }
    let mut result = String::with_capacity(text.len());
    if profile.is_fixed() {
        // Terminal convenience only. The native IME uses PhysicalKey to
        // distinguish the actual ANSI position from the OS character.
        for ch in text.chars() {
            let mapped = ch
                .is_ascii()
                .then(|| ansi_from_printable(ch as u8))
                .and_then(|(key, shifted)| profile.fixed_key(key, shifted, false));
            if let Some(mapped) = mapped {
                result.push_str(mapped);
            } else {
                result.push(ch);
            }
        }
        return result;
    }
    let mut start = 0;
    for (at, ch) in text.char_indices() {
        if !ch.is_ascii() || !profile.accepts(ch as u8) {
            profile.append(&text.as_bytes()[start..at], &mut result);
            result.push(ch);
            start = at + ch.len_utf8();
        }
    }
    profile.append(&text.as_bytes()[start..], &mut result);
    result
}

fn ansi_from_printable(byte: u8) -> (u8, bool) {
    if byte.is_ascii_uppercase() {
        return (byte.to_ascii_lowercase(), true);
    }
    let shifted = b"~!@#$%^&*()_+{}|:\"<>?";
    let base = [
        96, b'1', b'2', b'3', b'4', b'5', b'6', b'7', b'8', b'9', b'0', b'-', b'=', b'[', b']', 92,
        b';', 39, b',', b'.', b'/',
    ];
    match shifted.iter().position(|&known| known == byte) {
        Some(index) => (base[index], true),
        None => (byte, false),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event<'a> {
    Text(&'a str),
    /// Unshifted identity of a physical ANSI key plus modifier layer.
    PhysicalKey {
        key: u8,
        shifted: bool,
        alt: bool,
    },
    Backspace,
    Escape,
    Enter,
    Finalize,
    Reset,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Operation {
    None,
    Mark,
    ClearMark,
    Insert,
}

/// At most one edit per event. If not consumed, the host still handles the
/// original event; an Insert in that case contains only the prior mark.
/// The rich profile can have buffered raw keys without a visible mark, e.g.
/// a single backtick. A key can be consumed without a document mutation.
#[derive(Debug, PartialEq, Eq)]
pub struct Edit {
    pub operation: Operation,
    pub consumed: bool,
    pub revision: u64,
    pub text: String,
}

#[derive(Default)]
pub struct Session {
    raw: Vec<u8>,
    display: String,
    revision: u64,
    profile: Profile,
    script: Script,
}

impl Session {
    pub fn new(profile: Profile) -> Self {
        Self {
            profile,
            ..Self::default()
        }
    }

    /// True even for a pending phonetic operator with no visible mark.
    pub fn has_pending_input(&self) -> bool {
        !self.raw.is_empty()
    }

    /// Read only the active, displayed composition at the exact revision.
    /// The optional dictionary decides which readings it can support.
    pub fn suggestion_input(&self, expected: u64) -> Option<(&str, &str)> {
        if self.revision != expected || self.display.is_empty() || self.script != Script::Bangla {
            return None;
        }
        Some((std::str::from_utf8(&self.raw).ok()?, &self.display))
    }

    pub fn script(&self) -> Script {
        self.script
    }

    pub fn profile(&self) -> Profile {
        self.profile
    }

    /// Explicit script choice. Callers must apply the returned one-time edit
    /// to the same client before sending another key. Latin keys thereafter
    /// pass through without entering the transliterator or an input buffer.
    pub fn set_script(&mut self, script: Script) -> Edit {
        if self.script == script {
            return self.edit(Operation::None, false, String::new());
        }
        self.script = script;
        if self.raw.is_empty() {
            self.advance();
            self.edit(Operation::None, false, String::new())
        } else {
            self.finish(Operation::Insert, false, "")
        }
    }

    pub fn step(&mut self, event: Event<'_>) -> Edit {
        match event {
            Event::Text(text) if self.script == Script::Bangla => self.text(text),
            Event::PhysicalKey { key, shifted, alt } if self.script == Script::Bangla => {
                if let Some(text) = self.profile.fixed_key(key, shifted, alt) {
                    debug_assert!(self.raw.is_empty());
                    self.advance();
                    self.edit(Operation::Insert, true, text.to_owned())
                } else {
                    self.edit(Operation::None, false, String::new())
                }
            }
            Event::Backspace if !self.raw.is_empty() => {
                self.raw.pop();
                if self.raw.is_empty() {
                    self.finish(Operation::ClearMark, true, "")
                } else {
                    self.mark()
                }
            }
            Event::Escape if !self.raw.is_empty() => self.finish(Operation::ClearMark, true, ""),
            Event::Enter if !self.raw.is_empty() => self.finish(Operation::Insert, true, ""),
            Event::Finalize if !self.raw.is_empty() => self.finish(Operation::Insert, false, ""),
            Event::Reset if !self.raw.is_empty() => self.finish(Operation::None, false, ""),
            _ => self.edit(Operation::None, false, String::new()),
        }
    }

    fn text(&mut self, text: &str) -> Edit {
        if let [key] = text.as_bytes() {
            if self.profile.accepts(*key) {
                if self.raw.len() < MAX_TOKENS {
                    self.raw.push(*key);
                    return self.mark();
                }
                // One bounded host mutation: finish the old buffer and include
                // the new key as a fresh, independent transliteration.
                let mut fresh = String::new();
                self.profile.append(&[*key], &mut fresh);
                return self.finish(Operation::Insert, true, &fresh);
            }
        }
        if self.raw.is_empty() {
            return self.edit(Operation::None, false, String::new());
        }
        match text.as_bytes() {
            [b' ' | b'.' | b',' | b'?' | b'!' | b':' | b';'] => {
                self.finish(Operation::Insert, true, text)
            }
            // Never paste back host-supplied Unicode or multi-character input.
            _ => self.finish(Operation::Insert, false, ""),
        }
    }

    fn mark(&mut self) -> Edit {
        let was_visible = !self.display.is_empty();
        self.display.clear();
        self.profile.append(&self.raw, &mut self.display);
        let kind = match (was_visible, self.display.is_empty()) {
            (_, false) => Operation::Mark,
            (true, true) => Operation::ClearMark,
            (false, true) => Operation::None,
        };
        self.advance();
        self.edit(kind, true, self.display.clone())
    }

    fn finish(&mut self, wanted: Operation, consumed: bool, delimiter: &str) -> Edit {
        let (operation, output) = match wanted {
            Operation::Insert => {
                self.display.push_str(delimiter);
                let output = std::mem::take(&mut self.display);
                (
                    if output.is_empty() {
                        Operation::None
                    } else {
                        wanted
                    },
                    output,
                )
            }
            Operation::ClearMark if self.display.is_empty() => (Operation::None, String::new()),
            _ => {
                self.display.clear();
                (wanted, String::new())
            }
        };
        self.raw.clear();
        self.advance();
        self.edit(operation, consumed, output)
    }

    fn advance(&mut self) {
        self.revision = self.revision.saturating_add(1);
    }

    fn edit(&self, operation: Operation, consumed: bool, text: String) -> Edit {
        Edit {
            operation,
            consumed,
            revision: self.revision,
            text,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn type_word(session: &mut Session, raw: &str) -> String {
        raw.bytes()
            .map(|b| {
                session
                    .step(Event::Text(std::str::from_utf8(&[b]).unwrap()))
                    .text
            })
            .last()
            .unwrap_or_default()
    }

    #[test]
    fn supported_spellings_and_case() {
        let examples = [
            ("ami", "আমি"),
            ("amar", "আমার"),
            ("bangla", "বাংলা"),
            ("bhalO", "ভালো"),
            ("bhalo", "ভাল"),
            ("akash", "আকাশ"),
            ("machi", "মাছি"),
            ("nodI", "নদী"),
            ("kemon", "কেমন"),
            ("kolom", "কলম"),
            ("baRi", "বাড়ি"),
            ("shanti", "শান্তি"),
            ("kkhoma", "ক্ষমা"),
            ("jNGan", "জ্ঞান"),
            ("sthan", "স্থান"),
            ("paA", "পাঁ"),
            ("Ada", "আদা"),
            ("rriShi", "ঋষি"),
            ("OI", "ঐ"),
            ("OU", "ঔ"),
            ("jO", "জো"),
            ("da", "দা"),
            ("Dhol", "ঢল"),
            ("boi", "বই"),
        ];
        for (raw, expected) in examples {
            let mut session = Session::default();
            assert_eq!(type_word(&mut session, raw), expected, "{raw}");
            let commit = session.step(Event::Enter);
            assert_eq!(
                (commit.operation, commit.consumed),
                (Operation::Insert, true)
            );
            assert_eq!(commit.text, expected);
            assert!(!session.step(Event::Enter).consumed);
        }
    }

    #[test]
    fn raw_backspace_reverses_a_digraph_and_clears_only_at_empty() {
        let mut session = Session::default();
        assert_eq!(type_word(&mut session, "khi"), "খি");
        assert_eq!(session.step(Event::Backspace).text, "খ");
        assert_eq!(session.step(Event::Backspace).text, "ক");
        assert_eq!(
            session.step(Event::Backspace).operation,
            Operation::ClearMark
        );
        assert!(!session.step(Event::Backspace).consumed);
    }

    #[test]
    fn delimiter_and_finalize_never_double_insert() {
        let mut session = Session::default();
        type_word(&mut session, "ami");
        let commit = session.step(Event::Text(" "));
        assert_eq!(
            (commit.operation, commit.consumed, commit.text.as_str()),
            (Operation::Insert, true, "আমি ")
        );
        assert!(!session.step(Event::Text(" ")).consumed);
        type_word(&mut session, "kh");
        assert_eq!(session.step(Event::Text("!")).text, "খ!");
        type_word(&mut session, "ma");
        let finish = session.step(Event::Finalize);
        assert_eq!(
            (finish.operation, finish.consumed, finish.text.as_str()),
            (Operation::Insert, false, "মা")
        );
        assert_eq!(session.step(Event::Finalize).operation, Operation::None);
    }

    #[test]
    fn escape_and_reset_are_not_commits() {
        let mut session = Session::default();
        type_word(&mut session, "tomar");
        let cancel = session.step(Event::Escape);
        assert_eq!(
            (cancel.operation, cancel.consumed, cancel.text.as_str()),
            (Operation::ClearMark, true, "")
        );
        assert!(!session.step(Event::Escape).consumed);
        type_word(&mut session, "ami");
        let reset = session.step(Event::Reset);
        assert_eq!(reset.operation, Operation::None);
        assert!(reset.revision > cancel.revision);
        assert!(!session.step(Event::Enter).consumed);
    }

    #[test]
    fn independent_sessions_and_literal_events() {
        let mut a = Session::default();
        let mut b = Session::default();
        assert_eq!(type_word(&mut a, "ma"), "মা");
        assert_eq!(type_word(&mut b, "bari"), "বারি");
        let literal = b.step(Event::Text("ñ🙂"));
        assert_eq!(
            (literal.operation, literal.consumed, literal.text.as_str()),
            (Operation::Insert, false, "বারি")
        );
        assert_eq!(a.step(Event::Enter).text, "মা");
        for raw in ["x", "5", "🙂", "ক", "\\", "", "abc"] {
            assert_eq!(b.step(Event::Text(raw)).operation, Operation::None);
        }
    }

    #[test]
    fn capacity_commits_the_old_mark_and_the_fresh_key_once() {
        let mut session = Session::default();
        for _ in 0..MAX_TOKENS {
            let edit = session.step(Event::Text("h"));
            assert_eq!(edit.operation, Operation::Mark);
            assert!(edit.text.len() <= MAX_TOKENS * 3);
        }
        let overflow = session.step(Event::Text("a"));
        assert_eq!(overflow.operation, Operation::Insert);
        assert!(overflow.consumed);
        assert_eq!(overflow.text, "হ".repeat(MAX_TOKENS) + "আ");
        assert_eq!(session.step(Event::Text("k")).text, "ক");
    }

    #[test]
    fn deterministic_edits_replay_generated_prefixes() {
        let keys = b"akShOINgmbhricyD";
        let mut seed = 41u32;
        for len in 1..=72 {
            let mut input = String::new();
            for _ in 0..len {
                seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                input.push(char::from(keys[(seed >> 16) as usize % keys.len()]));
            }
            let mut edited = Session::default();
            type_word(&mut edited, &input);
            let undone = edited.step(Event::Backspace);
            let mut fresh = Session::default();
            assert_eq!(undone.text, type_word(&mut fresh, &input[..len - 1]));
            assert_eq!(
                edited.step(Event::Enter).text,
                fresh.step(Event::Enter).text
            );
        }
    }
}
