use borno_lexicon::{
    BuildErrorKind, Lexicon, MatchKind, Query, QueryError, QueryGate, QueryId, Suggestions,
    MAX_LEXICON_BYTES, MAX_OPTIONS, MAX_READING_BYTES, MAX_ROWS,
};
use std::{cell::Cell, cmp::Reverse, collections::BTreeSet};

mod support;

fn id() -> QueryId {
    QueryId {
        session: 1,
        activation: 2,
        composition: 3,
        lexicon: 7,
        settings: 5,
    }
}

fn words(s: &Suggestions) -> Vec<&str> {
    s.options().iter().map(|c| c.text.as_ref()).collect()
}

fn run(lexicon: &Lexicon, reading: &str, literal: &str) -> Suggestions {
    lexicon
        .suggest(&Query::new(id(), reading, literal).unwrap())
        .unwrap()
}

#[test]
fn literal_first_exact_before_completion_then_weight_short_key_and_stable_order() {
    let rows = [
        "ka\tক\t20",
        "ka\tকলা\t10",
        "ka\tকাল\t30",
        "kax\tকলা\t65000",
        "kabc\tকাগজ\t100",
        "kab\tকাজ\t100",
        "kab\tকাঁজা\t100",
        "kaz\tকাজ\t101",
        "kaz\tকাজ\t20",
        "Ka\tখ\t60000",
        "kah\tকালি\t4",
    ];
    let forward = Lexicon::from_tsv(7, &rows.join("\n")).unwrap();
    let reverse = Lexicon::from_tsv(
        7,
        &rows.iter().rev().copied().collect::<Vec<_>>().join("\n"),
    )
    .unwrap();
    assert_eq!(forward.reading_count(), rows.len() - 1);
    assert_eq!(forward.word_count(), 8);
    let a = run(&forward, "ka", "ক");
    let b = run(&reverse, "ka", "ক");
    assert_eq!(words(&a), ["ক", "কাল", "কলা", "কাজ", "কাঁজা"]);
    assert_eq!(words(&a), words(&b));
    let ameta: Vec<_> = a.options().iter().map(|c| (c.kind, c.id)).collect();
    let bmeta: Vec<_> = b.options().iter().map(|c| (c.kind, c.id)).collect();
    assert_eq!(ameta, bmeta);
    assert_eq!(
        ameta.iter().map(|c| c.0).collect::<Vec<_>>(),
        [
            MatchKind::Literal,
            MatchKind::ExactReading,
            MatchKind::ExactReading,
            MatchKind::Completion,
            MatchKind::Completion,
        ]
    );
    assert_eq!(words(&run(&forward, "Ka", "ক")), ["ক", "খ"]);
    assert_eq!(words(&run(&forward, "unknown", "কাল")), ["কাল"]);
    assert_eq!(
        words(&run(&Lexicon::from_tsv(7, "").unwrap(), "ka", "ক")),
        ["ক"]
    );
}

#[test]
fn bangla_equivalents_collapse_without_changing_literal_or_stripping_joiners() {
    let composed = "ক\u{09CB}ন";
    let decomposed = "ক\u{09C7}\u{09BE}ন";
    let rows = format!(
        "ko\t{composed}\t60\nko\t{decomposed}\t70\n\
         ko\tক\u{09C7}\u{09BE}নো\t20\n\
         baRi\tবা\u{09DC}ি\t90\nbaRi\tবা\u{09A1}\u{09BC}ি\t80\n\
         sho\tক্\u{200D}ষ\t40\nsho\tক্\u{200C}ষ\t40\n"
    );
    let lex = Lexicon::from_tsv(7, &rows).unwrap();
    assert_eq!(lex.reading_count(), 5);
    assert_eq!(
        words(&run(&lex, "ko", composed)),
        [composed, "ক\u{09C7}\u{09BE}নো"]
    );
    assert_eq!(
        words(&run(&lex, "ko", decomposed)),
        [decomposed, "ক\u{09C7}\u{09BE}নো"]
    );
    assert_eq!(words(&run(&lex, "baRi", "বাড়ি")), ["বাড়ি"]);
    assert_eq!(
        words(&run(&lex, "sho", "ক্\u{200D}ষ")),
        ["ক্\u{200D}ষ", "ক্\u{200C}ষ"]
    );
}

#[test]
fn malformed_and_unbounded_inputs_are_rejected_without_returning_text() {
    for (source, expected) in [
        ("ka\tক", BuildErrorKind::Fields),
        ("k/a\tক\t1", BuildErrorKind::Reading),
        ("অ\tক\t1", BuildErrorKind::Reading),
        ("ka\tকa\t1", BuildErrorKind::Word),
        ("ka\t\u{09BE}\t1", BuildErrorKind::Word),
        ("ka\tক\t65536", BuildErrorKind::Weight),
        ("ka\tক\t0", BuildErrorKind::Weight),
        ("ka\tক\t+1", BuildErrorKind::Weight),
    ] {
        let error = Lexicon::from_tsv(7, &format!("# note\n{source}"))
            .err()
            .unwrap();
        assert_eq!(error.kind, expected);
        assert_eq!(error.line, Some(2));
    }
    assert_eq!(
        Lexicon::from_tsv(7, &" ".repeat(MAX_LEXICON_BYTES + 1))
            .err()
            .unwrap()
            .kind,
        BuildErrorKind::TooLarge
    );
    assert_eq!(
        Lexicon::from_tsv(7, &"ka\tক\t1\n".repeat(MAX_ROWS + 1))
            .err()
            .unwrap()
            .kind,
        BuildErrorKind::RowLimit
    );
    assert_eq!(
        Query::new(id(), "qa\\", "ক").err(),
        Some(QueryError::Reading)
    );
    assert_eq!(
        Query::new(id(), "qa", "abc").err(),
        Some(QueryError::Literal)
    );
    assert_eq!(
        Query::new(id(), "qa", "ক abc").err(),
        Some(QueryError::Literal)
    );
    assert_eq!(Query::new(id(), "qa", "").err(), Some(QueryError::Literal));
    assert_eq!(
        Query::new(id(), &"a".repeat(MAX_READING_BYTES + 1), "ক").err(),
        Some(QueryError::Reading)
    );
}

#[test]
fn gate_rejects_each_changed_version_and_a_closed_query() {
    let lex = Lexicon::from_tsv(7, "ka\tকাল\t30").unwrap();
    let result = run(&lex, "ka", "ক");
    let mut gate = QueryGate::default();
    assert!(!gate.accepts(&result));
    gate.expect(id());
    assert!(gate.accepts(&result));
    let changes = [
        QueryId {
            session: 10,
            ..id()
        },
        QueryId {
            activation: 10,
            ..id()
        },
        QueryId {
            composition: 10,
            ..id()
        },
        QueryId {
            lexicon: 10,
            ..id()
        },
        QueryId {
            settings: 10,
            ..id()
        },
    ];
    for later in changes {
        gate.expect(later);
        assert!(!gate.accepts(&result));
    }
    gate.invalidate();
    assert!(!gate.accepts(&result));
    assert!(Lexicon::from_tsv(8, "")
        .unwrap()
        .suggest(&Query::new(id(), "ka", "ক").unwrap())
        .is_none());
}

#[test]
fn agrees_with_exhaustive_sorted_oracle_on_large_skewed_corpus() {
    let source = support::fixture(30_000);
    let lex = Lexicon::from_tsv(7, &source).unwrap();
    assert_eq!(lex.word_count(), 30_000);
    assert!(lex.reading_count() > 32_000);
    let rows: Vec<_> = source
        .lines()
        .map(|line| {
            let mut it = line.split('\t');
            (
                it.next().unwrap(),
                it.next().unwrap(),
                it.next().unwrap().parse::<u16>().unwrap(),
            )
        })
        .collect();

    let query_count = Cell::new(0);
    let check = |reading: &str, literal: &str| {
        query_count.set(query_count.get() + 1);
        let result = run(&lex, reading, literal);
        let mut available: Vec<_> = rows
            .iter()
            .copied()
            .filter(|(r, _, _)| r.starts_with(reading))
            .collect();
        available.sort_unstable_by_key(|(r, w, weight)| {
            (*r != reading, Reverse(*weight), r.len(), *w, *r)
        });
        let mut seen = BTreeSet::from([literal]);
        let oracle: Vec<_> = std::iter::once(literal)
            .chain(
                available
                    .into_iter()
                    .filter_map(|(_, word, _)| seen.insert(word).then_some(word)),
            )
            .take(MAX_OPTIONS)
            .collect();
        assert_eq!(words(&result), oracle, "{reading}");
    };
    for prefix in ["q", "qa", "qaa", "qab", "qaz", "qazq", "qabz", "Q", "zzz"] {
        check(prefix, "ক");
    }
    for i in (0..30_000).step_by(619) {
        let reading = support::reading(i);
        check(&reading, rows[i].1);
        check(&reading[..5], "ক");
        check(&format!("qaz{reading}"), "ক");
    }
    assert_eq!(query_count.get(), 156);
}

#[test]
fn written_prefixes_share_ids_keep_literal_and_never_treat_avro_keys_as_borno() {
    let lex = Lexicon::from_tsv_with_written(
        7,
        "bangla\tবাংলাদেশ\t30\nexotic\tবাংলাদেশের\t70\nsame\tবাংলা\t99\nother\tবাড়িতে\t88\n\
         altern\tপান\t111\nbari\tবাড়ি\t70\nbon\tবোন\t45",
    )
    .unwrap();
    assert_eq!(lex.word_count(), 7);
    assert_eq!(lex.reading_count(), 7);
    let a = run(&lex, "bangla", "বাংলা");
    assert_eq!(words(&a), ["বাংলা", "বাংলাদেশ", "বাংলাদেশের"]);
    assert_eq!(a.options()[1].kind, MatchKind::ExactReading);
    assert_eq!(a.options()[2].kind, MatchKind::WrittenPrefix);
    let id = a.id();
    let written = lex.suggest(&Query::written(id, "বাংলা").unwrap()).unwrap();
    assert_eq!(words(&written), ["বাংলা", "বাংলাদেশের", "বাংলাদেশ"]);
    assert_eq!(a.options()[1].id, written.options()[2].id);
    assert_eq!(
        words(&lex.suggest(&Query::written(id, "বাড়ি").unwrap()).unwrap()),
        ["বাড়ি", "বাড়িতে"]
    );
    assert!(Query::written(id, "বাংলাa").is_err());
    assert!(Query::written(id, "🙂").is_err());
}
