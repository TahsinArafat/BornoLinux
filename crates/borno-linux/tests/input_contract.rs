use borno_core::{Event as CoreEvent, Operation, Profile, Session, MAX_TOKENS};
use borno_linux::{
    ansi_identity, convert, Action, Focus, InputContext, KeyAction, KeyEvent, Layout, Modifiers,
    Update,
};

fn editable(layout: Layout) -> InputContext {
    let mut context = InputContext::new(layout);
    assert_eq!(context.set_focus(Focus::Editable).action, Action::None);
    context
}

fn key<'a>(code: Option<u16>, text: Option<&'a str>) -> KeyEvent<'a> {
    KeyEvent {
        evdev_code: code,
        text,
        action: KeyAction::Press,
        modifiers: Modifiers::default(),
    }
}

fn text(context: &mut InputContext, value: &str) -> Update {
    context.handle(key(None, Some(value)))
}

#[test]
fn live_preedit_backspace_and_commit_do_not_duplicate_the_delimiter() {
    let mut context = editable(Layout::Borno);
    let a = context.handle(key(Some(30), Some("a")));
    assert_eq!(a.action, Action::Preedit("আ".into()));
    assert!(a.consumed);
    let m = text(&mut context, "m");
    assert_eq!(m.action, Action::Preedit("আম".into()));
    assert!(m.revision > a.revision);
    let i = text(&mut context, "i");
    assert_eq!(i.action, Action::Preedit("আমি".into()));
    assert!(i.revision > m.revision);
    assert_eq!(
        context.handle(key(Some(14), None)).action,
        Action::Preedit("আম".into())
    );
    assert_eq!(
        text(&mut context, "i").action,
        Action::Preedit("আমি".into())
    );
    let space = context.handle(key(Some(57), Some(" ")));
    assert_eq!(space.action, Action::Commit("আমি ".into()));
    assert!(space.consumed);
    assert_eq!(context.commit().action, Action::None);
    assert!(!context.handle(key(Some(28), None)).consumed);
    assert_eq!(text(&mut context, "a").action, Action::Preedit("আ".into()));
    let enter = context.handle(key(Some(96), None));
    assert_eq!(enter.action, Action::Commit("আ".into()));
    assert!(enter.consumed);
}

#[test]
fn tabs_releases_modifier_keys_and_repeats_are_distinct() {
    let mut context = editable(Layout::Borno);
    let a = text(&mut context, "a");
    for code in [29, 42, 54, 56, 58, 69, 70, 97, 100, 125, 126] {
        let modifier = context.handle(KeyEvent {
            modifiers: Modifiers {
                shortcut: true,
                ..Modifiers::default()
            },
            ..key(Some(code), None)
        });
        assert_eq!(
            (modifier.action, modifier.consumed, modifier.revision),
            (Action::None, false, a.revision)
        );
    }
    let released = context.handle(KeyEvent {
        action: KeyAction::Release,
        ..key(Some(50), Some("m"))
    });
    assert_eq!(
        (released.action, released.consumed, released.revision),
        (Action::None, false, a.revision)
    );
    let repeat = context.handle(KeyEvent {
        action: KeyAction::Repeat,
        ..key(Some(50), Some("m"))
    });
    assert_eq!(repeat.action, Action::Preedit("আম".into()));
    let tab = context.handle(key(Some(15), None));
    assert_eq!(tab.action, Action::Commit("আম".into()));
    assert!(!tab.consumed);
}

#[test]
fn unsupported_text_and_shortcuts_pass_through_after_only_the_prior_mark() {
    let mut context = editable(Layout::Borno);
    for (code, original, modifier) in [
        (
            Some(46),
            Some("c"),
            Modifiers {
                shortcut: true,
                ..Modifiers::default()
            },
        ),
        (None, Some("বাংলা 🐱"), Modifiers::default()),
        (Some(40), None, Modifiers::default()),
        (
            Some(19),
            Some("₹"),
            Modifiers {
                level_three: true,
                ..Modifiers::default()
            },
        ),
    ] {
        text(&mut context, "a");
        let step = context.handle(KeyEvent {
            modifiers: modifier,
            ..key(code, original)
        });
        assert_eq!(step.action, Action::Commit("আ".into()));
        assert!(!step.consumed);
        assert_eq!(context.commit().action, Action::None);
    }
}

#[test]
fn focus_and_protected_changes_drop_the_old_mark_and_the_other_context_stays_independent() {
    let mut a = InputContext::new(Layout::Borno);
    assert_eq!(
        (text(&mut a, "m").action, a.focus()),
        (Action::None, Focus::Inactive)
    );
    a.set_focus(Focus::Editable);
    let old = text(&mut a, "a");
    text(&mut a, "m");
    let mut b = editable(Layout::Borno);
    let b_mark = text(&mut b, "b");
    assert_eq!(b_mark.action, Action::Preedit("ব".into()));
    let gone = a.set_focus(Focus::Inactive);
    assert_eq!(gone.action, Action::ClearPreedit);
    assert!(!gone.consumed);
    assert!(gone.revision > old.revision);
    let late = text(&mut a, "i");
    assert_eq!((late.action, late.revision), (Action::None, gone.revision));
    assert_eq!(b.commit().action, Action::Commit("ব".into()));
    a.set_focus(Focus::Editable);
    assert_eq!(text(&mut a, "a").action, Action::Preedit("আ".into()));
    assert_eq!(a.set_focus(Focus::Protected).action, Action::ClearPreedit);
    for input in ["a", "secret fixture", "🧪"] {
        let hidden = text(&mut a, input);
        assert_eq!((hidden.action, hidden.consumed), (Action::None, false));
    }
    a.set_focus(Focus::Editable);
    assert_eq!(a.commit().action, Action::None);
    assert_eq!(text(&mut a, "a").action, Action::Preedit("আ".into()));
}

#[test]
fn layout_changes_and_host_resets_cannot_revive_old_preedit() {
    let mut context = editable(Layout::Borno);
    let prior = text(&mut context, "a");
    let swap = context.set_layout(Layout::Avro);
    assert_eq!(swap.action, Action::Commit("আ".into()));
    assert!(!swap.consumed);
    assert!(swap.revision > prior.revision);
    assert_eq!(context.layout(), Layout::Avro);
    assert_eq!(context.focus(), Focus::Editable);
    let again = context.set_layout(Layout::Avro);
    assert_eq!(again.revision, swap.revision);
    assert_eq!(again.action, Action::None);
    let marked = text(&mut context, "k");
    assert_eq!(marked.action, Action::Preedit("ক".into()));
    let reset = context.host_reset();
    assert_eq!(reset.action, Action::None);
    assert!(reset.revision > marked.revision);
    assert_eq!(context.commit().action, Action::None);
    text(&mut context, "k");
    let escape = context.handle(key(Some(1), None));
    assert_eq!(escape.action, Action::ClearPreedit);
    assert!(escape.consumed);
    assert!(!context.handle(key(Some(1), None)).consumed);
    let swap = context.set_layout(Layout::Latin);
    assert_eq!(swap.action, Action::None);
    for k in [
        key(Some(30), Some("a")),
        key(Some(57), Some(" ")),
        key(Some(14), None),
    ] {
        let unchanged = context.handle(k);
        assert_eq!(
            (unchanged.action, unchanged.consumed),
            (Action::None, false)
        );
    }
}

#[test]
fn invisible_operator_does_not_survive_blur_or_protected_input() {
    let mut context = editable(Layout::Avro);
    assert!(text(&mut context, "o").consumed);
    let operator = text(&mut context, "`");
    assert_eq!(operator.action, Action::ClearPreedit);
    assert!(operator.consumed);
    let shift = context.set_focus(Focus::Protected);
    assert_eq!(shift.action, Action::None);
    assert!(shift.revision > operator.revision);
    context.set_focus(Focus::Editable);
    assert_eq!(text(&mut context, "t").action, Action::Preedit("ত".into()));
}

#[test]
fn maps_all_ansi_positions_and_all_four_fixed_layers() {
    let positions: &[(u16, &[u8])] = &[
        (41, b"`"),
        (2, b"1234567890-="),
        (16, b"qwertyuiop[]"),
        (43, b"\\"),
        (30, b"asdfghjkl;'"),
        (44, b"zxcvbnm,./"),
    ];
    let all = positions
        .iter()
        .flat_map(|(first, row)| {
            row.iter()
                .copied()
                .enumerate()
                .map(move |(index, ascii)| (*first + index as u16, ascii))
        })
        .collect::<Vec<_>>();
    assert_eq!(all.len(), 47);
    assert_eq!(
        (0..=u16::MAX)
            .filter(|&code| ansi_identity(code).is_some())
            .count(),
        47
    );
    for (layout, profile) in [
        (Layout::National, Profile::National),
        (Layout::Probhat, Profile::Probhat),
    ] {
        let mut reference = Session::new(profile);
        let mut actual = editable(layout);
        for &(code, ascii) in &all {
            assert_eq!(ansi_identity(code), Some(ascii), "evdev code {code}");
            for (shift, alt) in [(false, false), (true, false), (false, true), (true, true)] {
                let expected = reference.step(CoreEvent::PhysicalKey {
                    key: ascii,
                    shifted: shift,
                    alt,
                });
                let got = actual.handle(KeyEvent {
                    modifiers: Modifiers {
                        shift,
                        level_three: alt,
                        shortcut: false,
                    },
                    // Host-local text is intentionally unrelated to this key.
                    ..key(Some(code), Some("x"))
                });
                assert_eq!(got.consumed, expected.consumed, "{layout:?} code {code}");
                match expected.operation {
                    Operation::Insert => assert_eq!(got.action, Action::Commit(expected.text)),
                    Operation::None => assert_eq!(got.action, Action::None),
                    other => panic!("fixed reducer returned {other:?}"),
                }
            }
        }
    }
}

#[test]
fn known_positional_spellings_level_three_and_unsupported_keys() {
    for (layout, positions) in [
        (
            Layout::National,
            [
                (33, false),
                (35, false),
                (16, true),
                (47, true),
                (35, false),
            ],
        ),
        (
            Layout::Probhat,
            [
                (48, false),
                (30, false),
                (38, true),
                (38, false),
                (30, false),
            ],
        ),
    ] {
        let mut context = editable(layout);
        let mut written = String::new();
        for (code, shift) in positions {
            let result = context.handle(KeyEvent {
                modifiers: Modifiers {
                    shift,
                    ..Modifiers::default()
                },
                ..key(Some(code), Some("?"))
            });
            assert!(result.consumed);
            let Action::Commit(fragment) = result.action else {
                panic!("position did not insert")
            };
            written.push_str(&fragment);
        }
        assert_eq!(written, "বাংলা");
        for code in [71, 86, 272, 1000, u16::MAX] {
            let ignored = context.handle(key(Some(code), Some("a")));
            assert_eq!((ignored.action, ignored.consumed), (Action::None, false));
        }
        let chord = context.handle(KeyEvent {
            modifiers: Modifiers {
                level_three: true,
                shortcut: true,
                ..Modifiers::default()
            },
            ..key(Some(19), None)
        });
        assert_eq!((chord.action, chord.consumed), (Action::None, false));
    }
    let mut context = editable(Layout::Probhat);
    let rupee = context.handle(KeyEvent {
        modifiers: Modifiers {
            level_three: true,
            ..Modifiers::default()
        },
        ..key(Some(19), Some("r"))
    });
    assert_eq!(rupee.action, Action::Commit("₹".into()));
    assert!(rupee.consumed);
}

#[test]
fn long_sequential_and_interleaved_inputs_stay_bounded_and_local() {
    let mut left = editable(Layout::Borno);
    let mut right = editable(Layout::Avro);
    for _ in 0..512 {
        for raw in ["a", "m", "i"] {
            assert!(text(&mut left, raw).consumed);
            assert!(text(&mut right, raw).consumed);
        }
        assert_eq!(left.commit().action, Action::Commit("আমি".into()));
        assert_eq!(right.commit().action, Action::Commit("আমি".into()));
    }
    for _ in 0..MAX_TOKENS {
        assert!(matches!(text(&mut left, "a").action, Action::Preedit(_)));
    }
    let overflow = text(&mut left, "a");
    let Action::Commit(content) = overflow.action else {
        panic!("bounded draft did not commit")
    };
    assert!(overflow.consumed);
    assert_eq!(
        content,
        convert(Layout::Borno, &"a".repeat(MAX_TOKENS)) + "আ"
    );
    assert_eq!(left.commit().action, Action::None);
    assert_eq!(right.commit().action, Action::None);
}
