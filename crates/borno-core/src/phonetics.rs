//! Original deterministic phonetic rules. See CORE.md for verified scope and gaps.
use crate::Profile;

const HASANTA: char = '\u{09CD}';
const ZWNJ: char = '\u{200C}';
const ZWJ: char = '\u{200D}';

/// The only input admitted to the bounded raw-key buffer. Foreign text,
/// controls and paste-like multi-character host events never enter it.
pub(crate) fn accepts(byte: u8, profile: Profile) -> bool {
    match profile {
        Profile::HostKeys => {
            byte.is_ascii_alphabetic() && !matches!(byte.to_ascii_lowercase(), b'q' | b'w' | b'x')
        }
        Profile::Borno => {
            byte.is_ascii_alphanumeric()
                || matches!(
                    byte,
                    b'.' | b',' | b':' | b'^' | b'`' | b'\\' | b'/' | b'$' | b'%'
                )
        }
        _ => false,
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Vowel {
    A,
    I,
    LongI,
    U,
    LongU,
    E,
    O,
    OpenO,
    Oi,
    Ou,
    Ri,
}

impl Vowel {
    fn letters(self) -> (char, Option<char>) {
        match self {
            Self::A => ('আ', Some('া')),
            Self::I => ('ই', Some('ি')),
            Self::LongI => ('ঈ', Some('ী')),
            Self::U => ('উ', Some('ু')),
            Self::LongU => ('ঊ', Some('ূ')),
            Self::E => ('এ', Some('ে')),
            Self::O => ('অ', None),
            Self::OpenO => ('ও', Some('ো')),
            Self::Oi => ('ঐ', Some('ৈ')),
            Self::Ou => ('ঔ', Some('ৌ')),
            Self::Ri => ('ঋ', Some('ৃ')),
        }
    }
}

#[derive(Clone, Copy)]
enum Unit {
    Vowel(Vowel),
    Stem(char),
    Joint(char, char),
    SeparateJoint {
        standalone: char,
        first: char,
        last: char,
    },
    InitialYa,
    ShorthandShaBeforeTa,
    Ra,
    Ya {
        hard: bool,
    },
    Wa {
        trailing: Option<Vowel>,
    },
    Reph,
    Nasal,
    X,
    Accent(char),
    Link(Option<char>),
    Sign(Vowel),
    Symbol(char),
    Ellipsis,
    Literal(u8),
}

fn canonical(byte: u8) -> u8 {
    if matches!(
        byte,
        b'A' | b'D' | b'H' | b'I' | b'N' | b'O' | b'R' | b'S' | b'T' | b'U' | b'X' | b'Z'
    ) {
        byte
    } else {
        byte.to_ascii_lowercase()
    }
}

fn vowel(bytes: &[u8], profile: Profile) -> Option<(Vowel, usize)> {
    vowel_key(
        canonical(*bytes.first()?),
        bytes.get(1).copied().map(canonical),
        bytes.get(2).copied().map(canonical),
        profile,
    )
}

fn vowel_key(a: u8, b: Option<u8>, c: Option<u8>, profile: Profile) -> Option<(Vowel, usize)> {
    use Vowel::*;
    let rich = profile == Profile::Borno;
    Some(match (a, b) {
        (b'r', Some(b'r')) if c == Some(b'i') => (Ri, 3),
        (b'O', Some(b'I')) => (Oi, 2),
        (b'O', Some(b'U')) => (Ou, 2),
        (b'e', Some(b'e')) if rich => (LongI, 2),
        (b'o', Some(b'o')) if rich => (U, 2),
        (b'a', _) => (A, 1),
        (b'i', _) => (I, 1),
        (b'I', _) => (LongI, 1),
        (b'u', _) => (U, 1),
        (b'U', _) => (LongU, 1),
        (b'e', _) => (E, 1),
        (b'o', _) => (O, 1),
        (b'O', _) => (OpenO, 1),
        _ => return None,
    })
}

fn stem(key: u8) -> Option<char> {
    Some(match key {
        b'k' | b'q' => 'ক',
        b'g' => 'গ',
        b'c' => 'চ',
        b'j' => 'জ',
        b't' => 'ত',
        b'T' => 'ট',
        b'd' => 'দ',
        b'D' => 'ড',
        b'n' => 'ন',
        b'N' => 'ণ',
        b'p' => 'প',
        b'f' => 'ফ',
        b'b' => 'ব',
        b'v' => 'ভ',
        b'm' => 'ম',
        b'R' => 'ড়',
        b'l' => 'ল',
        b's' => 'স',
        b'S' => 'শ',
        b'h' | b'H' => 'হ',
        b'X' => 'ৎ',
        _ => return None,
    })
}

fn aspirated(key: u8) -> Option<char> {
    Some(match key {
        b'k' => 'খ',
        b'g' => 'ঘ',
        b'c' => 'ছ',
        b'j' => 'ঝ',
        b't' => 'থ',
        b'T' => 'ঠ',
        b'd' => 'ধ',
        b'D' => 'ঢ',
        b'p' => 'ফ',
        b'b' => 'ভ',
        b'S' => 'ষ',
        b's' => 'শ',
        b'R' => 'ঢ়',
        _ => return None,
    })
}

fn rich_symbols(bytes: &[u8]) -> Option<(Unit, usize)> {
    use Unit::{Accent, Link, Symbol};
    Some(match bytes {
        [b',', b'.', b'.', ..] => (Link(Some(ZWJ)), 3),
        [b',', b'.', ..] => (Link(Some(ZWNJ)), 2),
        [b',', b',', ..] => (Link(None), 2),
        [b'.', b'/', ..] => (Accent('়'), 2),
        [b'.', b'.', b'.', ..] => (Unit::Ellipsis, 3),
        [b'.', digit, ..] if digit.is_ascii_digit() => (Symbol('.'), 1),
        [b'.', ..] => (Symbol('।'), 1),
        [b':', b':', ..] | [b'f', b'f', ..] => (Accent('ঃ'), 2),
        [b'^', b'`', ..] => (Symbol('^'), 2),
        [b':', b'`', ..] => (Symbol(':'), 2),
        [b'^', ..] | [b'x', b'x', ..] => (Accent('ঁ'), if bytes[0] == b'^' { 1 } else { 2 }),
        [b'$', b'$', ..] => (Symbol('$'), 2),
        [b'$', b'%', ..] => (Symbol('₹'), 2),
        [b'$', ..] => (Symbol('৳'), 1),
        [b'`', b'`', ..] => (Symbol('`'), 2),
        [b'T', b'H', ..] | [b't', b'`', b'`', ..] => {
            (Unit::Stem('ৎ'), if bytes[0] == b't' { 3 } else { 2 })
        }
        // Kiebord's explicit ASCII hasanta alias; the documented one is ,,.
        [b'h', b's', ..] => (Link(None), 2),
        [digit, ..] if digit.is_ascii_digit() => (
            Symbol(char::from_u32(0x09E6 + u32::from(digit - b'0')).unwrap_or('০')),
            1,
        ),
        _ => return None,
    })
}

fn token(bytes: &[u8], profile: Profile) -> (Unit, usize) {
    use Unit::*;
    let a = canonical(bytes[0]);
    let b = bytes.get(1).copied().map(canonical);
    let c = bytes.get(2).copied().map(canonical);

    if profile == Profile::Borno
        && (!a.is_ascii_alphabetic() || matches!(a, b'f' | b'x' | b'T' | b't' | b'h'))
    {
        if let Some(symbol) = rich_symbols(bytes) {
            return symbol;
        }
    }
    if a == b'o' && b == Some(b'Z') {
        return (InitialYa, 2);
    }
    if let Some((v, width)) = vowel_key(a, b, c, profile) {
        if profile == Profile::Borno && bytes.get(width) == Some(&b'`') {
            return (Sign(v), width + 1);
        }
        return (Vowel(v), width);
    }
    if bytes.starts_with(b"NG") {
        return (Stem('ঞ'), 2);
    }
    // On desktop these explicit two-key conjuncts win before a following
    // h can turn the second letter into a different, aspirated consonant.
    // Do not apply this to nTh, NTh, NDh or plain Dh/Th.
    if c == Some(b'h') {
        let explicit = match (a, b) {
            (b'l', Some(b'D')) => Some(('ল', 'ড')),
            (b'n', Some(b'D')) => Some(('ন', 'ড')),
            (b'l', Some(b'T')) => Some(('ল', 'ট')),
            (b's', Some(b'T')) => Some(('স', 'ট')),
            (b'T', Some(b'T')) => Some(('ট', 'ট')),
            (b'D', Some(b'D')) => Some(('ড', 'ড')),
            _ => None,
        };
        if let Some((first, last)) = explicit {
            return (Joint(first, last), 2);
        }
    }
    match (a, b, c) {
        (b'S', Some(b't'), rest) if rest != Some(b'h') => (ShorthandShaBeforeTa, 1),
        (b'A', _, _) => (Accent('ঁ'), 1),
        (b'k', Some(b'k'), Some(b'h')) => (Joint('ক', 'ষ'), 3),
        (b'k', Some(b'x'), _) => (Joint('ক', 'ষ'), 2),
        (b'm', Some(b'p'), Some(b'l')) => (
            SeparateJoint {
                standalone: 'ম',
                first: 'প',
                last: 'ল',
            },
            3,
        ),
        (b'N', Some(b'n'), _) => (Joint('ণ', 'ণ'), 2),
        (b'N', Some(b'g'), _) => (Stem('ঙ'), 2),
        (b'n', Some(b'g'), Some(b'h')) => (Joint('ঙ', 'ঘ'), 3),
        (b'n', Some(b'g'), _) => (Nasal, 2),
        (b'r', Some(b'r'), _) => (Reph, 2),
        (_, Some(b'h'), _) if aspirated(a).is_some() => (Stem(aspirated(a).unwrap_or('হ')), 2),
        (b'r', _, _) => (Ra, 1),
        (b'y', _, _) => (Ya { hard: false }, 1),
        (b'z' | b'Z', _, _) => (Ya { hard: true }, 1),
        (b'w', Some(b'a'), _) => (
            Wa {
                trailing: Some(self::Vowel::A),
            },
            2,
        ),
        (b'w', Some(b'e'), _) => (
            Wa {
                trailing: Some(self::Vowel::E),
            },
            2,
        ),
        (b'w', _, _) => (Wa { trailing: None }, 1),
        (b'x', _, _) => (X, 1),
        _ => (stem(a).map_or(Literal(bytes[0]), Stem), 1),
    }
}

#[derive(Clone, Copy)]
enum Tail {
    Boundary,
    Stem(char),
    Cluster { first: char, last: char },
    DottedStem,
    Vowels { last: Vowel, before: Option<Vowel> },
    Link,
    Accent,
}

/// Join only a reviewed set of Bengali consonant families. This is driven by
/// orthography rather than copying a Latin-to-conjunct lookup table.
fn linked_head(previous: char, next: char) -> Option<char> {
    match (previous, next) {
        ('ন', 'ক' | 'খ' | 'গ' | 'ঘ') => Some('ঙ'),
        ('ন', 'চ' | 'ছ' | 'জ' | 'ঝ') => Some('ঞ'),
        ('ক', 'ত' | 'ল' | 'ম' | 'শ' | 'ষ' | 'স' | 'ট')
        | ('খ', 'য' | 'র')
        | ('গ', 'ধ' | 'ন' | 'ম' | 'ল')
        | ('ঙ', 'ক' | 'খ' | 'গ' | 'ঘ' | 'ম')
        | ('চ', 'ছ' | 'ঞ')
        | ('জ', 'ঝ' | 'ঞ')
        | ('ঞ', 'চ' | 'ছ' | 'জ' | 'ঝ')
        | ('ণ', 'ট' | 'ঠ' | 'ড' | 'ঢ' | 'ম')
        | ('ট', 'ম')
        | ('ত', 'থ' | 'ন' | 'ম')
        | ('দ', 'ধ' | 'ব' | 'ভ' | 'ম' | 'গ' | 'ঘ')
        | ('ধ', 'ন' | 'ম')
        | ('ন', 'ত' | 'থ' | 'দ' | 'ধ' | 'ম' | 'ট' | 'ঠ' | 'ড' | 'স')
        | ('প', 'ট' | 'ত' | 'ন' | 'ল' | 'স')
        | ('ফ', 'ল')
        | ('ব', 'ধ' | 'দ' | 'জ' | 'ল')
        | ('ম', 'থ' | 'ন' | 'প' | 'ফ' | 'ব' | 'ভ' | 'ল')
        | ('ল', 'ক' | 'খ' | 'গ' | 'ঘ' | 'ট' | 'ড' | 'ধ' | 'প' | 'ফ' | 'ব' | 'ভ' | 'ম')
        | ('শ', 'চ' | 'ছ' | 'ত' | 'ন' | 'ম' | 'ল')
        | ('ষ', 'ক' | 'ট' | 'ঠ' | 'ণ' | 'প' | 'ফ' | 'ম')
        | ('স', 'ক' | 'খ' | 'ট' | 'ত' | 'থ' | 'ন' | 'প' | 'ফ' | 'ম' | 'ল')
        | ('হ', 'ণ' | 'ন' | 'ম' | 'ল') => Some(previous),
        (a, b)
            if a == b
                && matches!(
                    a,
                    'ক' | 'চ'
                        | 'জ'
                        | 'ট'
                        | 'ড'
                        | 'ণ'
                        | 'ত'
                        | 'দ'
                        | 'ন'
                        | 'প'
                        | 'ব'
                        | 'ম'
                        | 'ল'
                ) =>
        {
            Some(a)
        }
        _ => None,
    }
}

struct Writer<'a> {
    tail: Tail,
    out: &'a mut String,
}

impl Writer<'_> {
    fn put_vowel(&mut self, vowel: Vowel, forced: bool) {
        let (letter, sign) = vowel.letters();
        let before = match self.tail {
            Tail::Vowels { last, .. } => Some(last),
            _ => None,
        };
        if forced
            || matches!(
                self.tail,
                Tail::Stem(_) | Tail::Cluster { .. } | Tail::DottedStem
            )
        {
            self.out.extend(sign);
        } else {
            match (vowel, self.tail) {
                (Vowel::O, Tail::Vowels { .. }) => self.out.push('ও'),
                (
                    Vowel::A,
                    Tail::Vowels {
                        last: Vowel::I | Vowel::LongI,
                        before: Some(Vowel::A),
                    },
                ) => {
                    self.out.push_str("য়া");
                }
                _ => self.out.push(letter),
            }
        }
        self.tail = Tail::Vowels {
            last: vowel,
            before,
        };
    }

    fn write_cluster(&mut self, first: char, last: char) {
        self.out.push(first);
        self.out.push(HASANTA);
        self.out.push(last);
        self.tail = Tail::Cluster { first, last };
    }

    fn stem(&mut self, letter: char) {
        match self.tail {
            Tail::Stem(previous) if previous == 'গ' && letter == 'গ' => {
                self.out.pop();
                self.write_cluster('জ', 'ঞ');
            }
            Tail::Stem(previous) => {
                if let Some(head) = linked_head(previous, letter) {
                    self.out.pop();
                    self.write_cluster(head, letter);
                } else {
                    self.out.push(letter);
                    self.tail = Tail::Stem(letter);
                }
            }
            Tail::Cluster { first, last }
                if matches!(
                    (first, last, letter),
                    ('ক', 'ষ', 'ণ' | 'ম') | ('স', 'ক' | 'প', 'ল')
                ) =>
            {
                self.out.push(HASANTA);
                self.out.push(letter);
                self.tail = Tail::Cluster {
                    first,
                    last: letter,
                };
            }
            _ => {
                // Do not join every valid pair recursively across a completed
                // conjunct: the desktop parser normally ends a matched unit.
                self.out.push(letter);
                self.tail = Tail::Stem(letter);
            }
        }
    }

    fn annex(&mut self, letter: char) {
        let consonant = match self.tail {
            Tail::Stem(previous) => Some((previous, previous)),
            Tail::Cluster { first, last } => Some((first, last)),
            _ => None,
        };
        if let Some((first, previous)) = consonant {
            // Native Unicode shaping distinguishes an initial র + য-ফলা
            // from reph; use an explicit joiner only for that combination.
            if previous == 'র' && letter == 'য' && !self.out.ends_with("্র") {
                self.out.push(ZWJ);
            }
            self.out.push(HASANTA);
            self.out.push(letter);
            self.tail = Tail::Cluster {
                first,
                last: letter,
            };
        } else {
            if matches!(self.tail, Tail::DottedStem) {
                self.out.push(HASANTA);
            }
            self.out.push(letter);
            self.tail = Tail::Stem(letter);
        }
    }

    fn write(&mut self, unit: Unit, rest: &[u8], profile: Profile) {
        match unit {
            Unit::Vowel(value) => self.put_vowel(value, false),
            Unit::Sign(value) => self.put_vowel(value, true),
            Unit::Stem(c) => self.stem(c),
            Unit::Joint(a, b) => self.write_cluster(a, b),
            Unit::SeparateJoint {
                standalone,
                first,
                last,
            } => {
                self.out.push(standalone);
                self.write_cluster(first, last);
            }
            Unit::InitialYa => self.write_cluster('অ', 'য'),
            Unit::ShorthandShaBeforeTa => {
                // Both S and sh write শ, but the desktop's sht spellout
                // joins the following ত; St leaves it independent.
                self.stem('শ');
                self.tail = Tail::Accent;
            }
            Unit::Ra => self.annex('র'),
            Unit::Ya { hard } => {
                if hard
                    || matches!(
                        self.tail,
                        Tail::Stem(_) | Tail::Cluster { .. } | Tail::DottedStem | Tail::Link
                    )
                {
                    self.annex('য');
                } else {
                    self.stem('য়');
                }
            }
            Unit::Wa { trailing }
                if matches!(
                    self.tail,
                    Tail::Stem(_) | Tail::Cluster { .. } | Tail::DottedStem | Tail::Link
                ) =>
            {
                self.annex('ব');
                if let Some(v) = trailing {
                    self.put_vowel(v, false);
                }
            }
            Unit::Wa { trailing } => {
                self.out.push('ও');
                self.tail = Tail::Vowels {
                    last: Vowel::OpenO,
                    before: None,
                };
                if let Some(v) = trailing {
                    self.out.push('য়');
                    self.tail = Tail::Stem('য়');
                    self.put_vowel(v, false);
                }
            }
            Unit::Reph => {
                let next_is_consonant = !rest.is_empty()
                    && matches!(
                        token(rest, profile).0,
                        Unit::Stem(_)
                            | Unit::Joint(_, _)
                            | Unit::SeparateJoint { .. }
                            | Unit::ShorthandShaBeforeTa
                            | Unit::Ya { .. }
                            | Unit::X
                    );
                match (self.tail, next_is_consonant) {
                    (Tail::Stem(_) | Tail::Cluster { .. } | Tail::DottedStem, _) => {
                        self.annex('র');
                        self.out.push('র');
                        self.tail = Tail::Stem('র');
                    }
                    (_, true) => {
                        self.out.push('র');
                        self.out.push(HASANTA);
                        self.tail = Tail::Link;
                    }
                    _ => {
                        self.out.push_str("রর");
                        self.tail = Tail::Stem('র');
                    }
                }
            }
            Unit::Nasal => {
                if !rest.is_empty() && vowel(rest, profile).is_some() {
                    self.write_cluster('ঙ', 'গ');
                } else {
                    self.out.push('ং');
                    self.tail = Tail::Accent;
                }
            }
            Unit::X => {
                if matches!(self.tail, Tail::Boundary) {
                    self.out.push('এ');
                }
                self.write_cluster('ক', 'স');
            }
            Unit::Accent('়') if matches!(self.tail, Tail::Stem(_) | Tail::Cluster { .. }) => {
                self.out.push('়');
                self.tail = Tail::DottedStem;
            }
            Unit::Accent(c) => {
                self.out.push(c);
                self.tail = Tail::Accent;
            }
            Unit::Link(joiner) => {
                self.out.push(HASANTA);
                self.out.extend(joiner);
                self.tail = Tail::Link;
            }
            Unit::Literal(b'`') if profile == Profile::Borno => {}
            Unit::Ellipsis => {
                self.out.push_str("...");
                self.tail = Tail::Boundary;
            }
            Unit::Symbol(c) => {
                self.out.push(c);
                self.tail = Tail::Boundary;
            }
            Unit::Literal(byte) => {
                self.out.push(char::from(byte));
                self.tail = Tail::Boundary;
            }
        }
    }
}

fn render_segment(mut remaining: &[u8], profile: Profile, out: &mut String) {
    let mut writer = Writer {
        tail: Tail::Boundary,
        out,
    };
    while !remaining.is_empty() {
        // Capital A at token start is a vowel; caret is the unambiguous
        // chandrabindu command even at the start in the standalone profile.
        if matches!(writer.tail, Tail::Boundary) && remaining[0] == b'A' {
            writer.put_vowel(Vowel::A, false);
            remaining = &remaining[1..];
        } else {
            let (unit, width) = token(remaining, profile);
            remaining = &remaining[width..];
            writer.write(unit, remaining, profile);
        }
    }
}

pub(crate) fn append(mut bytes: &[u8], profile: Profile, out: &mut String) {
    if profile == Profile::Borno {
        while let Some(pos) = bytes.iter().position(|&key| key == b'\\') {
            let (part, ends) = bytes.split_at(pos);
            let count = ends.iter().take_while(|&&key| key == b'\\').count();
            let literal = matches!(count, 2 | 3) || (count > 4 && count % 2 != 0);
            if literal {
                // Application-controlled ASCII, not bytes from a host document.
                out.extend(part.iter().copied().map(char::from));
            } else {
                render_segment(part, profile, out);
            }
            out.extend(std::iter::repeat_n(
                '\\',
                if count == 1 {
                    1
                } else if literal {
                    (count - 1) / 2
                } else {
                    count / 2
                },
            ));
            bytes = &ends[count..];
        }
    }
    render_segment(bytes, profile, out);
}
