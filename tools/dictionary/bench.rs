//! Standalone M4 and development host audit of the real Borno Rust index.
use borno_core::{transliterate_with_profile, Profile};
use borno_lexicon::{Lexicon, Query, QueryId, SEED_TSV};
use std::{collections::BTreeMap, env, fs, hint::black_box, time::Instant};

fn id() -> QueryId {
    QueryId {
        session: 11,
        activation: 1,
        composition: 1,
        lexicon: 1,
        settings: 1,
    }
}

fn query(reading: &str) -> Option<Query> {
    let literal = transliterate_with_profile(reading, Profile::Borno);
    Query::new(id(), reading, &literal).ok()
}

fn canonical(word: &str) -> String {
    word.replace("ড়", "ড়")
        .replace("ঢ়", "ঢ়")
        .replace("য়", "য়")
        .replace("ো", "ো")
        .replace("ৌ", "ৌ")
}

#[derive(Default)]
struct Score {
    count: usize,
    literal: usize,
    seed: usize,
    seed_only: usize,
    pack: usize,
    pack_only: usize,
}

fn score(pack: &Lexicon, probes: &str) {
    let seed = Lexicon::from_tsv(1, SEED_TSV).expect("curated seed is valid");
    let mut domains = BTreeMap::<String, Score>::new();
    for row in probes
        .lines()
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
    {
        let mut fields = row.split('\t');
        let (Some(domain), Some(reading), Some(target), None) =
            (fields.next(), fields.next(), fields.next(), fields.next())
        else {
            panic!("malformed authored probe: {row}");
        };
        let target = canonical(target);
        let literal_correct =
            canonical(&transliterate_with_profile(reading, Profile::Borno)) == target;
        let q = query(reading);
        let seed_result = q.as_ref().and_then(|q| seed.suggest(q));
        let pack_result = q.as_ref().and_then(|q| pack.suggest(q));
        let seed_correct = literal_correct
            || seed_result.as_ref().is_some_and(|r| {
                r.options()
                    .iter()
                    .any(|candidate| canonical(&candidate.text) == target)
            });
        let pack_correct = literal_correct
            || pack_result.as_ref().is_some_and(|r| {
                r.options()
                    .iter()
                    .any(|candidate| canonical(&candidate.text) == target)
            });
        for label in ["overall", domain] {
            let d = domains.entry(label.to_owned()).or_default();
            d.count += 1;
            d.literal += usize::from(literal_correct);
            d.seed += usize::from(seed_correct);
            d.seed_only += usize::from(seed_correct && !literal_correct);
            d.pack += usize::from(pack_correct);
            d.pack_only += usize::from(pack_correct && !literal_correct);
        }
        if !pack_correct {
            println!("miss {domain} {reading} {target}");
        }
    }
    for (domain, s) in domains {
        println!(
            "probe {domain}: literal={}/{}, literal+seed={}/{}, literal+pack={}/{}, seed_added={}, pack_added={}",
            s.literal, s.count, s.seed, s.count, s.pack, s.count, s.seed_only, s.pack_only
        );
    }
}

fn timed(index: &Lexicon, queries: &[Query], label: &str) {
    assert!(!queries.is_empty(), "empty benchmark");
    for q in queries {
        black_box(index.suggest(black_box(q)));
    }
    let mut ns = Vec::with_capacity(queries.len() * 6);
    for _ in 0..6 {
        for q in queries {
            let start = Instant::now();
            black_box(index.suggest(black_box(q)));
            ns.push(start.elapsed().as_nanos());
        }
    }
    ns.sort_unstable();
    let pctl = |p| ns[(ns.len() - 1) * p / 100];
    println!(
        "warm {label}: {} runs, p50={} ns, p95={} ns, p99={} ns",
        ns.len(),
        pctl(50),
        pctl(95),
        pctl(99)
    );
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = env::args().skip(1);
    let mut tsv = fs::read_to_string(args.next().ok_or("missing pack path")?)?;
    let pack_bytes = tsv.len();
    let input = fs::read_to_string(args.next().ok_or("missing probe path")?)?;
    let combined = env::var_os("BORNO_PACK_RAW_ONLY").is_none();
    if combined {
        tsv.push('\n');
        tsv.push_str(SEED_TSV);
    }
    let start = Instant::now();
    let pack = if combined {
        Lexicon::from_tsv_with_written(1, &tsv)?
    } else {
        Lexicon::from_tsv(1, &tsv)?
    };
    let elapsed = start.elapsed();
    println!(
        "loaded ({}) {} bytes, {} words, {} reading rows, build={} us",
        if combined {
            "reading, spelling and seed"
        } else {
            "reading only"
        },
        pack_bytes,
        pack.word_count(),
        pack.reading_count(),
        elapsed.as_micros()
    );
    score(&pack, &input);
    let source_keys = tsv
        .lines()
        .filter(|l| !l.starts_with('#'))
        .filter_map(|s| s.split_once('\t').map(|(r, _)| r))
        .step_by(11)
        .collect::<Vec<_>>();
    let actual = source_keys
        .iter()
        .filter_map(|reading| query(reading))
        .collect::<Vec<_>>();
    let prefixes = source_keys
        .iter()
        .filter_map(|r| query(&r[..r.len().min(2)]))
        .collect::<Vec<_>>();
    timed(&pack, &actual, "full");
    timed(&pack, &prefixes, "2-key-prefix");
    if combined {
        let written = tsv
            .lines()
            .filter(|l| !l.starts_with('#'))
            .filter_map(|s| s.split('\t').nth(1))
            .step_by(11)
            .filter_map(|word| Query::written(id(), &word.chars().take(3).collect::<String>()).ok())
            .collect::<Vec<_>>();
        timed(&pack, &written, "written-prefix");
    }
    Ok(())
}
