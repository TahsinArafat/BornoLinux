use std::fmt::Write;

pub fn reading(i: usize) -> String {
    let current: String = [26usize.pow(3), 26usize.pow(2), 26, 1]
        .map(|power| char::from(b'a' + ((i / power) % 26) as u8))
        .into_iter()
        .collect();
    format!("qa{current}")
}

pub fn fixture(count: usize) -> String {
    let mut out = String::new();
    let alphabet: Vec<char> = "অআইঈউঊঋএঐওঔকখগঘঙচছজঝঞটঠডঢণ".chars().collect();
    assert_eq!(alphabet.len(), 26);
    for i in 0..count {
        let key = reading(i);
        let word: String = [26usize.pow(3), 26usize.pow(2), 26, 1]
            .map(|power| alphabet[(i / power) % 26])
            .into_iter()
            .collect();
        let weight = ((i * 7919 + 1021) % 97) + 1;
        writeln!(out, "{key}\t{word}\t{weight}").unwrap();
        if i % 11 == 0 {
            // Many aliases share the hot prefix, and some use larger weights
            // than their parent. Their result word still appears only once.
            writeln!(out, "qaz{key}\t{word}\t{}", weight + 15).unwrap();
        }
    }
    out
}
