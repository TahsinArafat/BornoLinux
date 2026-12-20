use borno_core::{
    transliterate, transliterate_with_profile, Event, Operation, Profile, Script, Session,
    MAX_TOKENS,
};
use std::io::Write;
use std::process::{Command, Stdio};

fn replay(text: &str, profile: Profile) -> String {
    let mut session = Session::new(profile);
    let mut committed = String::new();
    for scalar in text.chars() {
        let mut bytes = [0; 4];
        let input = scalar.encode_utf8(&mut bytes);
        let edit = session.step(Event::Text(input));
        if edit.operation == Operation::Insert {
            committed.push_str(&edit.text);
        }
        if !edit.consumed {
            committed.push(scalar);
        }
    }
    let finish = session.step(Event::Finalize);
    assert_ne!(finish.operation, Operation::Mark);
    committed.push_str(&finish.text);
    assert_eq!(session.step(Event::Finalize).operation, Operation::None);
    committed
}

#[test]
fn authored_borno_corpus_matches_batch_and_keystream() {
    let mut count = 0;
    let mut errors = Vec::new();
    for (n, line) in include_str!("fixtures/phonetic.tsv").lines().enumerate() {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let (raw, expected) = line.split_once('\t').expect("TSV fixture");
        let batch = transliterate(raw);
        let keys = replay(raw, Profile::Borno);
        if batch != expected || keys != expected {
            errors.push(format!(
                "line {}: {raw:?}: batch {batch:?}, keys {keys:?}, expected {expected:?}",
                n + 1
            ));
        }
        count += 1;
    }
    assert!(count >= 269, "corpus coverage unexpectedly shrank");
    assert!(errors.is_empty(), "{}", errors.join("\n"));
}

#[test]
fn input_is_preserved_at_non_phonetic_boundaries() {
    let source = "ami\t日本語 🧪 arrm\nআধুনিক\u{200D}\r\n\u{301} ami";
    let expected = "আমি\t日本語 🧪 আর্ম\nআধুনিক\u{200D}\r\n\u{301} আমি";
    assert_eq!(transliterate(source), expected);
    assert_eq!(replay(source, Profile::Borno), expected);
    assert_eq!(
        transliterate("বাংলা\u{200C}🙂\u{200D}"),
        "বাংলা\u{200C}🙂\u{200D}"
    );
    assert_eq!(
        transliterate_with_profile("ami. 12 x", Profile::HostKeys),
        "আমি. 12 x"
    );
}

#[test]
fn profile_host_defaults_keep_m1_nonletters_as_host_events() {
    let mut session = Session::default();
    for literal in ["x", "q", "w", "^", ".", ",", "1", "🙂", "ami"] {
        let edit = session.step(Event::Text(literal));
        assert_eq!(edit.operation, Operation::None, "{literal}");
        assert!(!edit.consumed, "{literal}");
    }
    for key in ["a", "m", "i"] {
        assert!(session.step(Event::Text(key)).consumed);
    }
    let dot = session.step(Event::Text("."));
    assert_eq!(
        (dot.operation, dot.consumed, dot.text.as_str()),
        (Operation::Insert, true, "আমি.")
    );
    assert_eq!(session.step(Event::Finalize).operation, Operation::None);
}

#[test]
fn mixed_script_mode_is_explicit_and_local() {
    let mut a = Session::new(Profile::Borno);
    let mut b = Session::new(Profile::Borno);
    assert_eq!(a.step(Event::Text("a")).text, "আ");
    assert_eq!(b.step(Event::Text("m")).text, "ম");
    let mode_change = a.set_script(Script::Latin);
    assert_eq!(
        (
            mode_change.operation,
            mode_change.consumed,
            mode_change.text.as_str()
        ),
        (Operation::Insert, false, "আ")
    );
    assert_eq!(a.script(), Script::Latin);
    for key in ["b", "a", "1", ".", "\\", "é", "🧪", "paste"] {
        let edit = a.step(Event::Text(key));
        assert_eq!(
            (edit.operation, edit.consumed, edit.text.as_str()),
            (Operation::None, false, "")
        );
        assert_eq!(edit.revision, mode_change.revision);
    }
    assert_eq!(b.script(), Script::Bangla);
    assert_eq!(b.step(Event::Text("a")).text, "মা");
    assert_eq!(a.set_script(Script::Latin).revision, mode_change.revision);
    assert!(a.set_script(Script::Bangla).revision > mode_change.revision);
    assert_eq!(a.step(Event::Text("k")).text, "ক");
    assert_eq!(b.step(Event::Finalize).text, "মা");
}

#[test]
fn raw_edits_reinterpret_sequence_and_restore_native_mark() {
    let mut session = Session::new(Profile::Borno);
    for (key, expected) in [
        ("k", "ক"),
        (",", "ক,"),
        (".", "ক্\u{200C}"),
        (".", "ক্\u{200D}"),
    ] {
        let edit = session.step(Event::Text(key));
        assert_eq!(
            (edit.operation, edit.text.as_str()),
            (Operation::Mark, expected)
        );
    }
    for expected in ["ক্\u{200C}", "ক,", "ক"] {
        assert_eq!(session.step(Event::Backspace).text, expected);
    }
    let cancel = session.step(Event::Escape);
    assert_eq!(
        (cancel.operation, cancel.consumed),
        (Operation::ClearMark, true)
    );
    assert!(!session.step(Event::Escape).consumed);
    assert_eq!(session.step(Event::Text("o")).text, "অ");
    let only_inherent = session.step(Event::Text("`"));
    assert_eq!(
        (only_inherent.operation, only_inherent.consumed),
        (Operation::ClearMark, true)
    );
    assert_eq!(session.step(Event::Backspace).text, "অ");
    assert_eq!(session.step(Event::Enter).text, "অ");

    for key in ["c", "a", "t"] {
        session.step(Event::Text(key));
    }
    assert_eq!(session.step(Event::Text("\\")).text, "চাত\\");
    assert_eq!(session.step(Event::Text("\\")).text, "cat");
    assert_eq!(session.step(Event::Backspace).text, "চাত\\");
    assert_eq!(session.step(Event::Finalize).text, "চাত\\");
}

#[test]
fn rollback_and_long_raw_drafts_do_not_lose_keys_or_advance_other_sessions() {
    let mut session = Session::new(Profile::Borno);
    for i in 0..MAX_TOKENS {
        let out = session.step(Event::Text("m"));
        assert_eq!(out.revision, i as u64 + 1);
        assert!(out.text.len() <= MAX_TOKENS * 12);
    }
    let mut expected = transliterate(&"m".repeat(MAX_TOKENS));
    expected.push('আ');
    let overflow = session.step(Event::Text("a"));
    assert_eq!(
        (overflow.operation, overflow.consumed, overflow.text),
        (Operation::Insert, true, expected)
    );
    assert_eq!(session.step(Event::Text("g")).text, "গ");
    assert_eq!(session.step(Event::Reset).operation, Operation::None);
    assert_eq!(session.step(Event::Text("b")).text, "ব");
}

#[test]
fn deterministic_generation_matches_batch_and_preserves_single_key_edits() {
    let alphabet = "adghimnorstwyxAOIU^:`123.,/\\🧪ভ ";
    let keys: Vec<_> = alphabet.chars().collect();
    let mut seed = 0xB00_u32;
    for len in 1..=200 {
        let mut input = String::new();
        for _ in 0..len {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            input.push(keys[(seed >> 16) as usize % keys.len()]);
        }
        for profile in [Profile::Borno, Profile::HostKeys] {
            let actual = replay(&input, profile);
            let expected = transliterate_with_profile(&input, profile);
            assert_eq!(actual, expected, "{input:?}, {profile:?}");
        }
    }
}

#[test]
fn cli_keeps_newlines_and_can_run_literal_or_host_profiles() {
    let exe = env!("CARGO_BIN_EXE_borno-core");
    let mut cli = Command::new(exe)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    cli.stdin
        .take()
        .unwrap()
        .write_all("ami.\n12\n".as_bytes())
        .unwrap();
    let result = cli.wait_with_output().unwrap();
    assert!(result.status.success());
    assert_eq!(String::from_utf8(result.stdout).unwrap(), "আমি।\n১২\n");
    let result = Command::new(exe)
        .args(["--literal", "ami., 12", "original"])
        .output()
        .unwrap();
    assert!(result.status.success());
    assert_eq!(
        String::from_utf8(result.stdout).unwrap(),
        "ami., 12 original\n"
    );
    let result = Command::new(exe)
        .args(["--host-keys", "ami.", "12"])
        .output()
        .unwrap();
    assert!(result.status.success());
    assert_eq!(String::from_utf8(result.stdout).unwrap(), "আমি. 12\n");
    assert!(!Command::new(exe)
        .arg("--unrecognized")
        .stderr(Stdio::null())
        .status()
        .unwrap()
        .success());
}

#[test]
fn every_ascii_letter_is_consumed_in_bangla_profile() {
    for letter in (b'a'..=b'z').chain(b'A'..=b'Z') {
        let mut session = Session::new(Profile::Borno);
        let key = char::from(letter).to_string();
        let result = session.step(Event::Text(&key));
        assert!(
            result.consumed,
            "supported key {key:?} unexpectedly passes in Bangla mode"
        );
        assert_eq!(result.operation, Operation::Mark, "{key}");
        assert!(!result.text.is_empty(), "{key}");
        assert!(
            !result
                .text
                .chars()
                .any(|scalar| scalar.is_ascii_alphabetic()),
            "{key}"
        );
        assert_eq!(session.step(Event::Enter).text, result.text);
    }
}
