use borno_core::{Event, Operation, Profile, Session};
use borno_lexicon::{
    Lexicon, MatchKind, Query, QueryGate, QueryId, Submit, SuggestionWorker, SEED_REVISION,
    SEED_TSV,
};
use std::{
    thread,
    time::{Duration, Instant},
};

#[test]
fn real_reducer_literal_survives_a_suggestion_and_is_the_only_implicit_commit() {
    let index = Lexicon::from_tsv(SEED_REVISION, SEED_TSV).unwrap();
    assert_eq!(index.reading_count(), 197);
    assert_eq!(index.word_count(), 181);
    drop(index);

    let mut worker = SuggestionWorker::start_seed().unwrap();
    let mut original = Session::new(Profile::Borno);
    let mut with_suggestions = Session::new(Profile::Borno);
    let mut gate = QueryGate::default();
    for (word, literal) in [("bhalo", "ভাল"), ("bangla", "বাংলা")] {
        let mut current = None;
        for i in 0..word.len() {
            let key = Event::Text(&word[i..i + 1]);
            let out = with_suggestions.step(key);
            assert_eq!(out, original.step(key));
            assert_eq!(out.operation, Operation::Mark);
            current = Some(out);
        }
        let edit = current.unwrap();
        assert_eq!(edit.text, literal);
        let stamp = QueryId {
            session: 1,
            activation: 1,
            composition: edit.revision,
            lexicon: SEED_REVISION,
            settings: 1,
        };
        gate.expect(stamp);
        let deadline = Instant::now() + Duration::from_secs(5);
        loop {
            match worker.try_submit(Query::new(stamp, word, &edit.text).unwrap()) {
                Submit::Queued => break,
                Submit::Busy if Instant::now() < deadline => thread::yield_now(),
                other => panic!("unable to submit to test worker: {other:?}"),
            }
        }

        let result = loop {
            if let Some(result) = worker.try_take() {
                break result;
            }
            assert!(Instant::now() < deadline, "seed worker timed out");
            thread::sleep(Duration::from_micros(100));
        };
        assert!(gate.accepts(&result));
        assert_eq!(&*result.options()[0].text, literal);
        assert_eq!(result.options()[0].kind, MatchKind::Literal);
        assert_eq!(
            result.options()[1].kind,
            if word == "bhalo" {
                MatchKind::ExactReading
            } else {
                MatchKind::Completion
            }
        );
        if word == "bhalo" {
            assert_eq!(&*result.options()[1].text, "ভালো");
        }

        gate.invalidate();
        worker.invalidate();
        let commit = with_suggestions.step(Event::Text(" "));
        assert_eq!(commit, original.step(Event::Text(" ")));
        assert_eq!(commit.operation, Operation::Insert);
        assert_eq!(commit.text, format!("{literal} "));
        assert!(!gate.accepts(&result));
        assert!(!with_suggestions.has_pending_input());
    }
}
