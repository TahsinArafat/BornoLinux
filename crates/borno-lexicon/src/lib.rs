#![forbid(unsafe_code)]

//! Borno's optional offline suggestion index. No dependency on the reducer,
//! native text clients, networking or keyboard preferences. The optional pack
//! reader is confined to the suggestion worker thread.

use std::{borrow::Cow, cmp::Reverse, collections::BTreeMap, fmt};

mod emoji;
mod worker;
pub use emoji::emoji_for;
pub use worker::{Submit, SuggestionWorker};

/// Independently authored seed and the fallback if a pack is unavailable.
pub const SEED_TSV: &str = include_str!("../data/seed.tsv");
pub const SEED_REVISION: u64 = 1;
/// A worker uses a single immutable index (or the seed fallback) until exit.
pub const PACK_REVISION: u64 = 2;

/// The raw candidate is option one; this is the total number including it.
pub const MAX_OPTIONS: usize = 5;
pub const MAX_READING_BYTES: usize = 48;
pub const MAX_WORD_BYTES: usize = 192;
pub const MAX_LEXICON_BYTES: usize = 8 * 1024 * 1024;
pub const MAX_ROWS: usize = 100_000;

const MISSING: u32 = u32::MAX;
type Top = [u32; MAX_OPTIONS];
const EMPTY_TOP: Top = [MISSING; MAX_OPTIONS];

/// Versions are set by the owner that receives the native lifecycle events.
/// Do not reuse an identity for a new controller, activation, or composition.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct QueryId {
    pub session: u64,
    pub activation: u64,
    pub composition: u64,
    pub lexicon: u64,
    pub settings: u64,
}

pub struct Query {
    id: QueryId,
    reading: Option<Box<str>>,
    literal: Box<str>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum QueryError {
    Reading,
    Literal,
}

impl Query {
    /// Snapshot the current Borno ASCII-letter word and its already rendered
    /// Bengali text. Operators, mixed scripts, and overlong words do not issue
    /// a query. This does not read the index or retain a host/session object.
    pub fn new(id: QueryId, reading: &str, literal: &str) -> Result<Self, QueryError> {
        if !valid_reading(reading) {
            return Err(QueryError::Reading);
        }
        if !valid_word(literal) {
            return Err(QueryError::Literal);
        }
        Ok(Self {
            id,
            reading: Some(reading.into()),
            literal: literal.into(),
        })
    }

    /// Snapshot of a composed Bengali spelling without reinterpreting the
    /// raw keys as Borno phonetics (Avro/Khipro and explicit operators).
    pub fn written(id: QueryId, literal: &str) -> Result<Self, QueryError> {
        if !valid_word(literal) {
            return Err(QueryError::Literal);
        }
        Ok(Self {
            id,
            reading: None,
            literal: literal.into(),
        })
    }

    pub fn id(&self) -> QueryId {
        self.id
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MatchKind {
    Literal,
    ExactReading,
    Completion,
    WrittenPrefix,
}

/// Unique within a lexicon revision. Not a persistent cross-version learning ID.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CandidateId(u32);

impl CandidateId {
    pub fn get(self) -> u32 {
        self.0
    }
}

pub struct Candidate {
    pub kind: MatchKind,
    pub id: Option<CandidateId>,
    pub text: Box<str>,
}

pub struct Suggestions {
    id: QueryId,
    options: Vec<Candidate>,
}

impl Suggestions {
    pub fn id(&self) -> QueryId {
        self.id
    }

    pub fn options(&self) -> &[Candidate] {
        &self.options
    }
}

/// Owner-side guard: use only after rechecking the active client and mark.
/// Invalidate before cancel, commit, focus/activation change, or reconfiguration.
#[derive(Default)]
pub struct QueryGate {
    expected: Option<QueryId>,
}

impl QueryGate {
    pub fn expect(&mut self, id: QueryId) {
        self.expected = Some(id);
    }

    pub fn invalidate(&mut self) {
        self.expected = None;
    }

    pub fn accepts(&self, result: &Suggestions) -> bool {
        self.expected == Some(result.id())
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BuildErrorKind {
    TooLarge,
    RowLimit,
    Fields,
    Reading,
    Word,
    Weight,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct BuildError {
    pub kind: BuildErrorKind,
    /// 1-based TSV line, or None for a whole-file limit.
    pub line: Option<usize>,
}

impl fmt::Display for BuildError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "lexicon {:?}", self.kind)?;
        if let Some(line) = self.line {
            write!(f, " at line {line}")?;
        }
        Ok(())
    }
}
impl std::error::Error for BuildError {}

struct Entry {
    reading: Box<str>,
    word: u32,
    weight: u16,
}

/// Immutable, case-sensitive ASCII readings and optionally Bengali spelling
/// prefixes. A single range tree shares the same output strings and ranks
/// the best five distinct spellings per node, without scanning broad buckets.
pub struct Lexicon {
    revision: u64,
    words: Vec<Box<str>>,
    entries: Vec<Entry>,
    reading_count: usize,
    has_written: bool,
    base: usize,
    ranks: Vec<Top>,
}

impl Lexicon {
    /// TSV columns: Borno ASCII reading, Bengali spelling, nonzero u16 weight.
    /// Empty lines and # comments are ignored. Duplicate readings for the same
    /// spelling combine by maximum weight, independent of file order.
    pub fn from_tsv(revision: u64, tsv: &str) -> Result<Self, BuildError> {
        Self::build(revision, tsv, false)
    }

    /// Also index each accepted spelling under its canonical Bengali prefix.
    /// This is a prefix, not a phonetic equivalence or error-correction claim.
    pub fn from_tsv_with_written(revision: u64, tsv: &str) -> Result<Self, BuildError> {
        Self::build(revision, tsv, true)
    }

    fn build(revision: u64, tsv: &str, has_written: bool) -> Result<Self, BuildError> {
        if tsv.len() > MAX_LEXICON_BYTES {
            return Err(BuildError {
                kind: BuildErrorKind::TooLarge,
                line: None,
            });
        }

        let mut word_map = BTreeMap::<String, (&str, u32, u16)>::new();
        let mut rows = Vec::new();
        for (at, line) in tsv.lines().enumerate() {
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let error = |kind| BuildError {
                kind,
                line: Some(at + 1),
            };
            if rows.len() >= MAX_ROWS {
                return Err(error(BuildErrorKind::RowLimit));
            }
            let mut fields = line.split('\t');
            let (Some(reading), Some(word), Some(weight_text), None) =
                (fields.next(), fields.next(), fields.next(), fields.next())
            else {
                return Err(error(BuildErrorKind::Fields));
            };
            if !valid_reading(reading) {
                return Err(error(BuildErrorKind::Reading));
            }
            if !valid_word(word) {
                return Err(error(BuildErrorKind::Word));
            }
            let weight = weight_text
                .parse::<u16>()
                .ok()
                .filter(|value| *value > 0 && weight_text.bytes().all(|b| b.is_ascii_digit()))
                .ok_or_else(|| error(BuildErrorKind::Weight))?;
            let key = lookup_key(word).into_owned();
            // Use a deterministic authored spelling if canonically-equivalent
            // spellings differ. Never normalize text returned to the caller.
            let (preferred, _, max_weight) = word_map.entry(key.clone()).or_insert((word, 0, 0));
            *preferred = (*preferred).min(word);
            *max_weight = (*max_weight).max(weight);
            rows.push((reading, key, weight));
        }
        let mut words = Vec::with_capacity(word_map.len());
        for (preferred, id, _) in word_map.values_mut() {
            *id = u32::try_from(words.len()).expect("bounded by MAX_ROWS");
            words.push(Box::from(*preferred));
        }
        let mut entries: Vec<_> = rows
            .into_iter()
            .map(|(reading, key, weight)| Entry {
                reading: reading.into(),
                word: word_map[&key].1,
                weight,
            })
            .collect();
        if has_written {
            entries.reserve(word_map.len());
            entries.extend(word_map.into_iter().map(|(key, (_, word, weight))| Entry {
                reading: key.into(),
                word,
                weight,
            }));
        }
        entries.sort_unstable_by(|a, b| {
            (a.reading.as_ref(), a.word, Reverse(a.weight)).cmp(&(
                b.reading.as_ref(),
                b.word,
                Reverse(b.weight),
            ))
        });
        entries.dedup_by(|a, b| a.reading == b.reading && a.word == b.word);
        let reading_count = entries.partition_point(|entry| entry.reading.is_ascii());
        let base = entries.len().max(1).next_power_of_two();
        let mut index = Self {
            revision,
            words,
            entries,
            reading_count,
            has_written,
            base,
            ranks: vec![EMPTY_TOP; base * 2],
        };
        for i in 0..index.entries.len() {
            index.ranks[base + i][0] = u32::try_from(i).expect("bounded by MAX_ROWS");
        }
        for i in (1..base).rev() {
            index.ranks[i] = index.merge(&index.ranks[i * 2], &index.ranks[i * 2 + 1]);
        }
        Ok(index)
    }

    pub fn revision(&self) -> u64 {
        self.revision
    }

    pub fn word_count(&self) -> usize {
        self.words.len()
    }

    pub fn reading_count(&self) -> usize {
        self.reading_count
    }

    /// This is the worker-side operation. An index revision mismatch yields no
    /// result. No match is a valid result with the unchanged literal only.
    pub fn suggest(&self, query: &Query) -> Option<Suggestions> {
        self.suggest_while(query, || true)
    }

    fn suggest_while(&self, query: &Query, current: impl Fn() -> bool) -> Option<Suggestions> {
        if query.id.lexicon != self.revision || !current() {
            return None;
        }
        let literal_key = lookup_key(&query.literal);
        let mut options = Vec::with_capacity(MAX_OPTIONS);
        options.push(Candidate {
            kind: MatchKind::Literal,
            id: None,
            text: query.literal.clone(),
        });
        if let Some(reading) = &query.reading {
            let (low, exact_end, end) = self.bounds(reading);
            for (start, end, kind) in [
                (low, exact_end, MatchKind::ExactReading),
                (exact_end, end, MatchKind::Completion),
            ] {
                let ranks = self.best(start, end, &current)?;
                self.add(ranks, kind, &literal_key, &mut options);
                if options.len() == MAX_OPTIONS {
                    break;
                }
            }
        }
        if self.has_written && options.len() < MAX_OPTIONS {
            let (_, exact_end, end) = self.bounds(&literal_key);
            self.add(
                self.best(exact_end, end, &current)?,
                MatchKind::WrittenPrefix,
                &literal_key,
                &mut options,
            );
        }
        current().then_some(Suggestions {
            id: query.id,
            options,
        })
    }

    fn bounds(&self, prefix: &str) -> (usize, usize, usize) {
        let low = self
            .entries
            .partition_point(|entry| entry.reading.as_ref() < prefix);
        let exact_end =
            low + self.entries[low..].partition_point(|entry| entry.reading.as_ref() == prefix);
        let end = exact_end
            + self.entries[exact_end..].partition_point(|entry| entry.reading.starts_with(prefix));
        (low, exact_end, end)
    }

    fn add(&self, ranks: Top, kind: MatchKind, literal: &str, options: &mut Vec<Candidate>) {
        for row in ranks.into_iter().take_while(|row| *row != MISSING) {
            if options.len() == MAX_OPTIONS {
                return;
            }
            let word = self.entries[row as usize].word;
            let text = &self.words[word as usize];
            let id = CandidateId(word);
            if lookup_key(text) != literal && !options.iter().any(|option| option.id == Some(id)) {
                options.push(Candidate {
                    kind,
                    id: Some(id),
                    text: text.clone(),
                });
            }
        }
    }

    fn best(&self, low: usize, high: usize, current: &impl Fn() -> bool) -> Option<Top> {
        let mut l = low + self.base;
        let mut r = high + self.base;
        let mut selected = EMPTY_TOP;
        while l < r {
            if !current() {
                return None;
            }
            if l & 1 == 1 {
                selected = self.merge(&selected, &self.ranks[l]);
                l += 1;
            }
            if r & 1 == 1 {
                r -= 1;
                selected = self.merge(&selected, &self.ranks[r]);
            }
            l /= 2;
            r /= 2;
        }
        Some(selected)
    }

    fn rank(&self, row: u32) -> (Reverse<u16>, usize, u32, u32) {
        let entry = &self.entries[row as usize];
        (Reverse(entry.weight), entry.reading.len(), entry.word, row)
    }

    fn merge(&self, a: &Top, b: &Top) -> Top {
        let (mut i, mut j, mut k) = (0, 0, 0);
        let mut result = EMPTY_TOP;
        while k < MAX_OPTIONS {
            let l = *a.get(i).unwrap_or(&MISSING);
            let r = *b.get(j).unwrap_or(&MISSING);
            if l == MISSING && r == MISSING {
                break;
            }
            let row = if r == MISSING || (l != MISSING && self.rank(l) <= self.rank(r)) {
                i += 1;
                l
            } else {
                j += 1;
                r
            };
            let word = self.entries[row as usize].word;
            if !result[..k]
                .iter()
                .any(|&old| self.entries[old as usize].word == word)
            {
                result[k] = row;
                k += 1;
            }
        }
        result
    }
}

fn valid_reading(reading: &str) -> bool {
    !reading.is_empty()
        && reading.len() <= MAX_READING_BYTES
        && reading.bytes().all(|b| b.is_ascii_alphabetic())
}

fn is_bengali_base(c: char) -> bool {
    matches!(c, '\u{0985}'..='\u{098C}' | '\u{098F}'..='\u{0990}' |
        '\u{0993}'..='\u{09A8}' | '\u{09AA}'..='\u{09B0}' | '\u{09B2}' |
        '\u{09B6}'..='\u{09B9}' | '\u{09CE}' | '\u{09DC}'..='\u{09DD}' |
        '\u{09DF}'..='\u{09E1}' | '\u{09F0}'..='\u{09F1}')
}

fn valid_word(word: &str) -> bool {
    let mut chars = word.chars();
    word.len() <= MAX_WORD_BYTES
        && chars.next().is_some_and(is_bengali_base)
        && chars.all(|c| {
            is_bengali_base(c)
                || matches!(c, '\u{0981}'..='\u{0983}' | '\u{09BC}' | '\u{09BE}'..='\u{09C4}' |
                    '\u{09C7}'..='\u{09C8}' | '\u{09CB}'..='\u{09CD}' |
                    '\u{09D7}' | '\u{09E2}'..='\u{09E3}' | '\u{200C}'..='\u{200D}')
        })
}

// Explicit Bengali canonical decomposition equivalents only. Not a
// whole-Unicode normalizer: does not reorder marks or discard join controls.
fn lookup_key(text: &str) -> Cow<'_, str> {
    fn expansion(c: char) -> Option<&'static str> {
        match c {
            '\u{09CB}' => Some("\u{09C7}\u{09BE}"),
            '\u{09CC}' => Some("\u{09C7}\u{09D7}"),
            '\u{09DC}' => Some("\u{09A1}\u{09BC}"),
            '\u{09DD}' => Some("\u{09A2}\u{09BC}"),
            '\u{09DF}' => Some("\u{09AF}\u{09BC}"),
            _ => None,
        }
    }
    let Some(first) = text.find(|c| expansion(c).is_some()) else {
        return Cow::Borrowed(text);
    };
    let mut key = String::with_capacity(text.len() + 3);
    key.push_str(&text[..first]);
    for c in text[first..].chars() {
        if let Some(pair) = expansion(c) {
            key.push_str(pair);
        } else {
            key.push(c);
        }
    }
    Cow::Owned(key)
}
