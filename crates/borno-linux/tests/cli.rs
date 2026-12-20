use std::{
    io::Write,
    process::{Command, Output, Stdio},
};

fn run(args: &[&str], input: &[u8]) -> Output {
    let mut app = Command::new(env!("CARGO_BIN_EXE_borno"))
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    app.stdin.take().unwrap().write_all(input).unwrap();
    app.wait_with_output().unwrap()
}

fn output(args: &[&str], input: &str) -> String {
    let got = run(args, input.as_bytes());
    assert!(
        got.status.success(),
        "{}",
        String::from_utf8_lossy(&got.stderr)
    );
    String::from_utf8(got.stdout).unwrap()
}

#[test]
fn standalone_conversion_supports_every_layout_and_utf8_stdin() {
    assert_eq!(output(&["ami"], ""), "আমি\n");
    assert_eq!(
        output(&["convert", "--layout", "avro", "bhalo"], ""),
        "ভাল\n"
    );
    assert_eq!(
        output(&["convert", "--layout", "khipro", "ami"], ""),
        "আমি\n"
    );
    assert_eq!(output(&["--layout", "national", "fhQVh"], ""), "বাংলা\n");
    assert_eq!(output(&["--layout", "probhat", "baLla"], ""), "বাংলা\n");
    assert_eq!(
        output(&["--layout", "latin"], "ami বাংলা 🙂\r\n"),
        "ami বাংলা 🙂\r\n"
    );
    assert_eq!(output(&[], "ami\r\nআমি 🙂\nami"), "আমি\r\nআমি 🙂\nআমি");
    assert_eq!(
        output(&["--layout", "latin", "--", "--help"], ""),
        "--help\n"
    );
}

#[test]
fn replay_has_explicit_focus_edits_and_does_not_record_protected_input() {
    let out = output(
        &["replay"],
        "# synthetic events only\r\ntext\ta\nfocus\teditable\ntext\ta\ntext\tm\nrelease\t23\t-\ti\ntext\ti\npress\t57\t-\ntext\ta\nfocus\tprotected\ntext\tsecret fixture\nfocus\teditable\ntext\ta\nreset\ncommit\n",
    );
    let rows = out
        .lines()
        .map(|line| line.split_once('\t').unwrap().1)
        .collect::<Vec<_>>();
    assert_eq!(
        rows,
        [
            "pass\tnone\t\"\"",
            "pass\tnone\t\"\"",
            "consumed\tpreedit\t\"আ\"",
            "consumed\tpreedit\t\"আম\"",
            "pass\tnone\t\"\"",
            "consumed\tpreedit\t\"আমি\"",
            "consumed\tcommit\t\"আমি \"",
            "consumed\tpreedit\t\"আ\"",
            "pass\tclear\t\"\"",
            "pass\tnone\t\"\"",
            "pass\tnone\t\"\"",
            "consumed\tpreedit\t\"আ\"",
            "pass\tnone\t\"\"",
            "pass\tnone\t\"\"",
        ]
    );
    assert!(!out.contains("secret fixture"));
}

#[test]
fn replay_tests_physical_positions_instead_of_host_translated_text() {
    let out = output(
        &["replay", "--layout", "probhat"],
        "focus\teditable\npress\t48\t-\tk\npress\t30\t-\te\npress\t38\tshift\tD\npress\t38\t-\tx\npress\t30\t-\tz\npress\t19\tlevel3\tr\n",
    );
    let text: String = out
        .lines()
        .filter_map(|line| line.split_once("\tconsumed\tcommit\t"))
        .map(|(_, quoted)| quoted.trim_matches('"'))
        .collect();
    assert_eq!(text, "বাংলা₹");
}

#[test]
fn invalid_input_errors_are_bounded_and_do_not_echo_inputs() {
    for (args, raw, diagnostic) in [
        (vec!["--layout", "bad-layout"], Vec::new(), "unknown layout"),
        (vec![], vec![0xff], "stdin must be UTF-8"),
        (
            vec!["replay"],
            b"command-with-private-content\n".to_vec(),
            "line 1: invalid event",
        ),
        (vec!["replay"], vec![b'#'; 4097], "size limit"),
    ] {
        let result = run(&args, &raw);
        assert!(!result.status.success());
        assert!(result.stdout.is_empty());
        let err = String::from_utf8(result.stderr).unwrap();
        assert!(err.contains(diagnostic), "{err}");
        assert!(!err.contains("private-content"));
    }
}
