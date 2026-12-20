//! Developer benchmark of the optional worker, not OS key-to-render time.
use borno_lexicon::{Lexicon, Query, QueryId, Submit, SuggestionWorker};
use std::{
    hint::black_box,
    thread,
    time::{Duration, Instant},
};

#[path = "../tests/support/mod.rs"]
mod support;

const WORDS: usize = 50_000;
const LOOKUPS: usize = 5_000;
const WORKER_LOOKUPS: usize = 2_000;

fn query(index: usize) -> Query {
    let reading = match index % 8 {
        0 => "q".to_owned(), // all rows match
        1 => "qa".to_owned(),
        2 => "qaa".to_owned(),
        3 => "qaz".to_owned(), // alias-heavy bucket
        4 => "qazqa".to_owned(),
        5 => format!("qaz{}", support::reading((index * 107) % WORDS)),
        6 => support::reading((index * 911) % WORDS),
        _ => "zz".to_owned(),
    };
    Query::new(
        QueryId {
            session: 1,
            activation: 1,
            composition: index as u64,
            lexicon: 1,
            settings: 1,
        },
        &reading,
        "ক",
    )
    .unwrap()
}

fn summarize(label: &str, times: &mut [Duration]) {
    times.sort_unstable();
    let t = |p: usize| times[(times.len() * p).div_ceil(100) - 1].as_secs_f64() * 1e6;
    println!(
        "{label}: n={} p50={:.2}µs p95={:.2}µs p99={:.2}µs max={:.2}µs",
        times.len(),
        t(50),
        t(95),
        t(99),
        t(100),
    );
}

fn worker_round_trip(worker: &mut SuggestionWorker, i: usize) -> (Duration, usize) {
    let mut request = query(i);
    let start = Instant::now();
    let deadline = start + Duration::from_secs(2);
    loop {
        match worker.try_submit(request) {
            Submit::Queued => break,
            Submit::Busy => {
                assert!(Instant::now() < deadline, "worker queue timed out");
                thread::yield_now();
                request = query(i);
            }
            status => panic!("unexpected enqueue status {status:?}"),
        }
    }
    loop {
        if let Some(result) = worker.try_take() {
            assert_eq!(result.id().composition, i as u64);
            return (start.elapsed(), result.options().len());
        }
        assert!(Instant::now() < deadline, "worker result timed out");
        thread::yield_now();
    }
}

fn main() {
    let source = support::fixture(WORDS);
    let fingerprint = source.bytes().fold(0xcbf29ce484222325u64, |hash, b| {
        (hash ^ u64::from(b)).wrapping_mul(0x100000001b3)
    });
    let _ = Lexicon::from_tsv(1, &source).unwrap();
    let mut builds = Vec::new();
    for _ in 0..8 {
        let start = Instant::now();
        let index = Lexicon::from_tsv(1, &source).unwrap();
        builds.push(start.elapsed());
        black_box(&index);
    }
    builds.sort_unstable();
    let index = Lexicon::from_tsv(1, &source).unwrap();
    println!(
        "words={} readings={} TSV_bytes={} fixture-fnv1a64={fingerprint:016x}",
        index.word_count(),
        index.reading_count(),
        source.len(),
    );
    println!(
        "parse+build: n={} median={:.2}ms range={:.2}..{:.2}ms (in-memory source)",
        builds.len(),
        (builds[3] + builds[4]).as_secs_f64() * 500.0,
        builds[0].as_secs_f64() * 1000.0,
        builds[7].as_secs_f64() * 1000.0,
    );

    let queries: Vec<_> = (0..LOOKUPS).map(query).collect();
    for q in queries.iter().take(500) {
        black_box(index.suggest(q).unwrap());
    }
    let mut lookup_times = Vec::with_capacity(LOOKUPS);
    let mut count = 0;
    for q in &queries {
        let start = Instant::now();
        let result = black_box(index.suggest(black_box(q)).unwrap());
        lookup_times.push(start.elapsed());
        count += result.options().len();
    }
    summarize("warm index/query", &mut lookup_times);
    let mut worker = SuggestionWorker::start(index).unwrap();
    for i in 0..200 {
        black_box(worker_round_trip(&mut worker, i));
    }
    let mut worker_times = Vec::with_capacity(WORKER_LOOKUPS);
    for i in 200..200 + WORKER_LOOKUPS {
        let (elapsed, n) = worker_round_trip(&mut worker, i);
        worker_times.push(elapsed);
        count += n;
    }
    summarize("warm enqueue to caller-visible result", &mut worker_times);
    println!("checksum={}", black_box(count));
}
