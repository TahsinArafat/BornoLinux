use borno_core::{transliterate, Event, Operation, Profile, Session};
use std::{hint::black_box, time::Instant};

fn main() {
    let corpus = [
        ("ami", "আমি"),
        ("bhalO", "ভালো"),
        ("bangla", "বাংলা"),
        ("shikkha", "শিক্ষা"),
        ("dhonyobad", "ধন্যবাদ"),
        ("korrmo", "কর্ম"),
        ("muktizuddho", "মুক্তিযুদ্ধ"),
        ("12.34", "১২.৩৪"),
        ("k,..r", "ক্\u{200D}র"),
        (r"hello\\", "hello"),
        ("prrithibI", "পৃথিবী"),
        ("khyati", "খ্যাতি"),
        ("raShTro", "রাষ্ট্র"),
    ];
    let expected: Vec<_> = corpus.iter().map(|(_, result)| result.len()).collect();
    for (input, result) in corpus {
        assert_eq!(transliterate(input), result);
        assert!(input.is_ascii());
    }
    let warmup = 100;
    let rounds = 3_000;
    let trials = 5;
    let keys_per_round: usize = corpus.iter().map(|(raw, _)| raw.len() + 1).sum();
    let batch = |repeats| {
        let mut bytes = 0;
        for _ in 0..repeats {
            for (raw, _) in corpus {
                bytes += black_box(transliterate(black_box(raw))).len();
            }
        }
        bytes
    };
    let stream = |repeats| {
        let mut session = Session::new(Profile::Borno);
        let mut bytes = 0;
        for _ in 0..repeats {
            for (raw, _) in corpus {
                for byte in raw.bytes() {
                    let mut holder = [0; 4];
                    let key = char::from(byte).encode_utf8(&mut holder);
                    let _ = black_box(session.step(Event::Text(black_box(key))));
                }
                let result = session.step(Event::Enter);
                assert_eq!(result.operation, Operation::Insert);
                bytes += black_box(result.text).len();
            }
        }
        bytes
    };
    black_box(batch(warmup));
    black_box(stream(warmup));
    let bytes_per_round = expected.iter().sum::<usize>();
    let mut batch_ns = Vec::new();
    let mut stream_ns = Vec::new();
    for trial in 1..=trials {
        let start = Instant::now();
        let count = batch(rounds);
        let bulk = start.elapsed().as_secs_f64() * 1e9 / (corpus.len() * rounds) as f64;
        assert_eq!(count, bytes_per_round * rounds);
        let start = Instant::now();
        let count = stream(rounds);
        let streaming = start.elapsed().as_secs_f64() * 1e9 / (keys_per_round * rounds) as f64;
        assert_eq!(count, bytes_per_round * rounds);
        batch_ns.push(bulk);
        stream_ns.push(streaming);
        println!("trial {trial}: {bulk:.1} ns/word bulk, {streaming:.1} ns/key streamed including commit");
    }
    batch_ns.sort_by(f64::total_cmp);
    stream_ns.sort_by(f64::total_cmp);
    println!(
        "Median trial means: {:.1} ns/word and {:.1} ns/key; {} words and {} keys total",
        batch_ns[trials / 2],
        stream_ns[trials / 2],
        corpus.len() * rounds * trials,
        keys_per_round * rounds * trials
    );
    println!("Rust-only synthetic warm result; no host IPC, drawing, dictionary, or mobile/macOS integration measured.");
}
