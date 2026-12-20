//! Khipro Classic desktop rule-table executor. The separately licensed map
//! and its reproducible compiler are in data/khipro. No m17n library is used.
#[derive(Clone, Copy)]
enum Val {
    Number(i16),
    Register(usize),
}
enum Test {
    True,
    Equal(Val, Val),
    And(&'static [Test]),
    Or(&'static [Test]),
}
enum Op {
    Add(&'static str),
    Cut(usize),
    Backward(usize),
    End,
    Store(usize, Val),
    State(usize),
    JoinOutput,
    If(&'static [(Test, &'static [Op])]),
}
struct Rule {
    key: &'static [u8],
    map: &'static [Op],
    branch: &'static [Op],
}
struct State {
    enter: &'static [Op],
    offsets: &'static [usize; 97],
    rules: &'static [Rule],
}
include!("khipro/tables.rs");

struct Composition {
    registers: [i16; REGISTERS],
    state: usize,
    cursor: usize,
    chars: Vec<char>,
}
impl Composition {
    fn new(capacity: usize) -> Self {
        let mut result = Self {
            registers: [0; REGISTERS],
            state: 0,
            cursor: 0,
            chars: Vec::with_capacity(capacity),
        };
        result.change_state(0);
        result
    }

    fn change_state(&mut self, state: usize) {
        self.state = state;
        self.execute(STATES[state].enter);
    }

    fn value(&self, val: Val) -> i16 {
        match val {
            Val::Number(n) => n,
            Val::Register(r) => self.registers[r],
        }
    }

    fn condition(&self, test: &Test) -> bool {
        match test {
            Test::True => true,
            Test::Equal(a, b) => self.value(*a) == self.value(*b),
            Test::And(xs) => xs.iter().all(|x| self.condition(x)),
            Test::Or(xs) => xs.iter().any(|x| self.condition(x)),
        }
    }

    fn execute(&mut self, program: &[Op]) {
        for action in program {
            match action {
                Op::Add(text) if self.cursor == self.chars.len() => {
                    self.chars.extend(text.chars());
                    self.cursor = self.chars.len();
                }
                Op::Add(text) => {
                    self.chars.splice(self.cursor..self.cursor, text.chars());
                    self.cursor += text.chars().count();
                }
                Op::Cut(count) => {
                    let from = self.cursor.saturating_sub(*count);
                    self.chars.drain(from..self.cursor);
                    self.cursor = from;
                }
                Op::Backward(n) => self.cursor = self.cursor.saturating_sub(*n),
                Op::End => self.cursor = self.chars.len(),
                Op::Store(r, x) => self.registers[*r] = self.value(*x),
                Op::State(n) => self.change_state(*n),
                // Borno owns the single native mark and its undo boundaries.
                // A map-level commit only joins output within this replay.
                Op::JoinOutput => (),
                Op::If(branches) => {
                    if let Some((_, actions)) = branches.iter().find(|(p, _)| self.condition(p)) {
                        self.execute(actions);
                    }
                }
            }
        }
    }
}

/// Uppercase and punctuation must reach the engine too: the backslash
/// blinder preserves ASCII, while slash, semicolon, and dot alter the draft.
pub(crate) fn accepts(key: u8) -> bool {
    key.is_ascii_graphic()
}

pub(crate) fn append(raw: &[u8], output: &mut String) {
    if raw.is_empty() {
        return;
    }
    let input = String::from_utf8_lossy(raw);
    let mut rest = input.as_ref();
    let mut word = Composition::new(raw.len());
    while let Some(&byte) = rest.as_bytes().first() {
        let current = &STATES[word.state];
        let rule = accepts(byte)
            .then(|| {
                let i = usize::from(byte - 32);
                current.rules[current.offsets[i]..current.offsets[i + 1]]
                    .iter()
                    .find(|candidate| rest.as_bytes().starts_with(candidate.key))
            })
            .flatten();
        if let Some(rule) = rule {
            word.execute(rule.map);
            word.execute(rule.branch);
            rest = &rest[rule.key.len()..];
        } else if let Some(c) = rest.chars().next() {
            word.chars.insert(word.cursor, c);
            word.cursor += 1;
            rest = &rest[c.len_utf8()..];
            word.change_state(0);
        }
    }
    output.extend(word.chars);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn compose(raw: &str) -> String {
        let mut out = String::new();
        append(raw.as_bytes(), &mut out);
        out
    }

    #[test]
    fn classic_examples_are_not_borno_aliases() {
        for (reading, spelling) in [
            ("ami", "আমি"),
            ("baxla", "বাংলা"),
            ("bangali", "বাঙালি"),
            ("khipro", "খিপ্র"),
            ("nombor", "নম্বর"),
            ("n;mb;r", "নম্বর"),
            ("kh/", "কহ"),
            ("ma/", "মাঁ"),
            ("t/", "ৎ"),
            ("rrk", "র্ক"),
            ("nff", "ঞ"),
            // Exercise late arguments in the original multi-way slicer predicate.
            ("png/", "প্নগ"),
            ("nng/", "ন্নগ"),
            ("qq", "্"),
            ("xx", "্\u{200c}"),
            ("1.23", "১.২৩"),
            ("1..", "১।"),
            ("$f", "₹"),
            ("+f", "×"),
            ("-f", "÷"),
            ("=f", "≠"),
            ("\\Hello,;ami", "Hello,আমি"),
        ] {
            assert_eq!(compose(reading), spelling, "{reading:?}");
        }
    }

    #[test]
    fn replay_only_edits_its_own_run() {
        let mut out = "🧪 পূর্বে যে লেখা ছিল".to_owned();
        append(b"kh/", &mut out);
        append(b"ma/", &mut out);
        assert_eq!(out, "🧪 পূর্বে যে লেখা ছিলকহমাঁ");
        assert_eq!(compose("খ🙂baxla كيف"), "খ🙂বাংলা كيف");
        assert_eq!(compose(""), "");
        assert!(!accepts(b' '));
        assert!(!accepts(127));
        assert!(accepts(b'/') && accepts(b';') && accepts(b'\\'));
    }

    #[test]
    fn independent_runs_have_no_remanent_state() {
        let cases = ["rr", "kh/", "baxla", "\\Hello", "n;mb;r", "ma/", "1.."];
        for _ in 0..50 {
            for s in cases {
                let expected = compose(s);
                let _ = compose("xz\\Ab7;rrk.;");
                assert_eq!(compose(s), expected);
            }
        }
    }
}
