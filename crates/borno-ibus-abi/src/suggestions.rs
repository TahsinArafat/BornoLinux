//! Composition-scoped candidates for the serialized IBus owner. Disk I/O,
//! ranking and callbacks into libibus are excluded from this key path.
use crate::{BornoIbusSession, BornoIbusUpdate};
use borno_lexicon::{emoji_for, Query, QueryId, Submit, SuggestionWorker, PACK_REVISION};
use borno_linux::{InputContext, Layout};
use std::{
    ffi::{c_char, CString},
    panic::{catch_unwind, AssertUnwindSafe},
    ptr,
};

#[derive(Clone, Copy, Default)]
#[repr(C)]
pub struct BornoIbusCandidates {
    token: u64,
    count: u32,
    pending: u32,
}

#[derive(Clone, Copy)]
#[repr(C)]
pub struct BornoIbusCandidateRow {
    text: *const c_char,
    annotation: *const c_char,
}

struct Row {
    text: CString,
    annotation: Option<CString>,
}

impl Row {
    fn new(text: &str, annotation: Option<&str>) -> Option<Self> {
        Some(Self {
            text: CString::new(text).ok()?,
            annotation: annotation.and_then(|s| CString::new(s).ok()),
        })
    }

    fn borrowed(&self) -> BornoIbusCandidateRow {
        BornoIbusCandidateRow {
            text: self.text.as_ptr(),
            annotation: self
                .annotation
                .as_deref()
                .map_or(ptr::null(), |s| s.as_ptr()),
        }
    }
}

#[derive(Eq, PartialEq)]
enum Phase {
    Preview,
    Submit,
    Await,
    Done,
}

struct View {
    id: QueryId,
    literal: Row,
    words: Vec<Row>,
    emoji: Option<Row>,
    emoji_enabled: bool,
    phase: Phase,
}

impl View {
    fn stamp(&self) -> BornoIbusCandidates {
        BornoIbusCandidates {
            token: self.id.activation,
            count: (1 + self.words.len() + usize::from(self.emoji.is_some())) as u32,
            pending: u32::from(self.phase != Phase::Done),
        }
    }

    fn row(&self, index: u32) -> Option<&Row> {
        let index = index as usize;
        if index == 0 {
            Some(&self.literal)
        } else if index <= self.words.len() {
            self.words.get(index - 1)
        } else if index == self.words.len() + 1 {
            self.emoji.as_ref()
        } else {
            None
        }
    }
}

#[derive(Default)]
pub(crate) struct Candidates {
    token: u64,
    view: Option<View>,
    worker: Option<SuggestionWorker>,
}

impl Candidates {
    /// Input text is retained only as a bounded live-editor snapshot.
    /// On every superseding edit revoke its selectable row identity.
    pub(crate) fn invalidate(&mut self, release_worker: bool) {
        self.view = None;
        if let Some(worker) = self.worker.as_mut() {
            worker.invalidate();
        }
        if release_worker {
            self.worker = None;
        }
    }

    pub(crate) fn invalidate_changed(&mut self, revision: u64) {
        if self
            .view
            .as_ref()
            .is_some_and(|view| view.id.composition != revision)
        {
            self.invalidate(false);
        }
    }

    fn begin(&mut self, engine: &InputContext, emoji_enabled: bool) -> BornoIbusCandidates {
        self.invalidate(false);
        let Some((composition, _, literal)) = engine.suggestion_input() else {
            return BornoIbusCandidates::default();
        };
        // Keep punctuation-only, English and mixed-script drafts out of
        // this preview, matching the Mac panel. The bound only limits UI.
        if literal.len() > 2048 || !can_preview(literal) {
            return BornoIbusCandidates::default();
        }
        let (Some(token), Some(literal)) = (self.token.checked_add(1), Row::new(literal, None))
        else {
            return BornoIbusCandidates::default();
        };
        self.token = token;
        let view = View {
            id: QueryId {
                // Each handle has its own serial mailbox. No other handle's
                // query shares it, including for the common immutable index.
                session: 1,
                activation: token,
                composition,
                lexicon: PACK_REVISION,
                settings: if emoji_enabled { 2 } else { 1 },
            },
            literal,
            words: Vec::new(),
            emoji: None,
            emoji_enabled,
            phase: Phase::Preview,
        };
        let stamp = view.stamp();
        self.view = Some(view);
        stamp
    }

    fn current(&self, engine: &InputContext, token: u64) -> Option<&View> {
        let (revision, _, _) = engine.suggestion_input()?;
        self.view
            .as_ref()
            .filter(|v| v.id.activation == token && v.id.composition == revision)
    }

    fn poll(&mut self, engine: &InputContext, token: u64) -> BornoIbusCandidates {
        let Some((revision, raw, literal)) = engine.suggestion_input() else {
            self.invalidate(true);
            return BornoIbusCandidates::default();
        };
        let Some(view) = self
            .view
            .as_mut()
            .filter(|v| v.id.activation == token && v.id.composition == revision)
        else {
            return BornoIbusCandidates::default();
        };
        if view.phase == Phase::Preview {
            if view.emoji_enabled {
                view.emoji =
                    emoji_for(literal).and_then(|(glyph, title)| Row::new(glyph, Some(title)));
            }
            // All worker creation, exact keyword matching, and ranking are
            // deferred to the IBus owner's timer, after the mark is visible.
            view.phase = Phase::Submit;
        }
        if view.phase == Phase::Submit {
            let query = if engine.layout() == Layout::Borno {
                Query::new(view.id, raw, literal).or_else(|_| Query::written(view.id, literal))
            } else {
                Query::written(view.id, literal)
            };
            if let Ok(query) = query {
                if self
                    .worker
                    .as_ref()
                    .is_some_and(SuggestionWorker::is_closed)
                {
                    self.worker = None;
                }
                if self.worker.is_none() {
                    self.worker = SuggestionWorker::start_embedded().ok();
                }
                if let Some(worker) = self.worker.as_mut() {
                    view.phase = match worker.try_submit(query) {
                        Submit::Queued => Phase::Await,
                        Submit::Busy => Phase::Submit,
                        Submit::Closed | Submit::DifferentLexicon => Phase::Done,
                    };
                } else {
                    view.phase = Phase::Done;
                }
            } else {
                view.phase = Phase::Done;
            }
        }
        if view.phase == Phase::Await {
            if let Some(worker) = self.worker.as_mut() {
                if let Some(result) = worker.try_take().filter(|r| r.id() == view.id) {
                    view.words = result
                        .options()
                        .iter()
                        .skip(1)
                        .filter_map(|candidate| Row::new(&candidate.text, None))
                        .collect();
                    view.phase = Phase::Done;
                } else if worker.is_closed() {
                    view.phase = Phase::Done;
                }
            }
        }
        view.stamp()
    }
}

fn can_preview(text: &str) -> bool {
    text.chars().any(|c| ('\u{0980}'..='\u{09ff}').contains(&c))
        && text.chars().all(|c| {
            matches!(
                c,
                '\u{0980}'..='\u{09ff}' | '\u{0964}' | '\u{0965}' | '\u{200c}' | '\u{200d}'
            )
        })
}

/// # Safety
/// All session arguments are null or live, and called serially by the
/// same GLib owner. Row pointers are valid only until its next mutation.
#[no_mangle]
pub unsafe extern "C" fn borno_ibus_candidates_begin(
    session: *mut BornoIbusSession,
    emoji_enabled: u32,
) -> BornoIbusCandidates {
    catch_unwind(AssertUnwindSafe(|| {
        // SAFETY: this owner holds the live handle exclusively.
        unsafe { session.as_mut() }
            .filter(|session| !session.poisoned)
            .map_or_else(BornoIbusCandidates::default, |session| {
                session
                    .candidates
                    .begin(&session.engine, emoji_enabled != 0)
            })
    }))
    .unwrap_or_default()
}

/// # Safety
/// Same contract as [borno_ibus_candidates_begin].
#[no_mangle]
pub unsafe extern "C" fn borno_ibus_candidates_poll(
    session: *mut BornoIbusSession,
    token: u64,
) -> BornoIbusCandidates {
    catch_unwind(AssertUnwindSafe(|| {
        // SAFETY: serialized call with a live or null session.
        unsafe { session.as_mut() }
            .filter(|session| !session.poisoned)
            .map_or_else(BornoIbusCandidates::default, |session| {
                session.candidates.poll(&session.engine, token)
            })
    }))
    .unwrap_or_default()
}

/// # Safety
/// The handle is null or live. The returned text is borrowed until the next
/// mutation of this handle; copy it before invoking libibus or another call.
#[no_mangle]
pub unsafe extern "C" fn borno_ibus_candidate_row(
    session: *const BornoIbusSession,
    token: u64,
    row: u32,
) -> BornoIbusCandidateRow {
    // SAFETY: the caller provides a valid borrowed handle.
    unsafe { session.as_ref() }
        .filter(|session| !session.poisoned)
        .and_then(|session| session.candidates.current(&session.engine, token))
        .and_then(|view| view.row(row))
        .map_or(
            BornoIbusCandidateRow {
                text: ptr::null(),
                annotation: ptr::null(),
            },
            Row::borrowed,
        )
}

/// # Safety
/// Same owner contract. The selected alternative must be from the last
/// painted snapshot for the same focused context.
#[no_mangle]
pub unsafe extern "C" fn borno_ibus_candidate_accept(
    session: *mut BornoIbusSession,
    token: u64,
    row: u32,
) -> BornoIbusUpdate {
    // SAFETY: the caller provides the exclusive serial handle.
    let Some(session) = (unsafe { session.as_mut() }) else {
        return BornoIbusUpdate::idle();
    };
    catch_unwind(AssertUnwindSafe(|| {
        // Row zero is literal, already handled by the ordinary reducer.
        let selection = (row != 0)
            .then(|| session.candidates.current(&session.engine, token))
            .flatten()
            .and_then(|view| {
                Some((
                    view.id.composition,
                    view.row(row)?.text.to_str().ok()?.to_owned(),
                ))
            });
        if let Some((revision, text)) = selection {
            session.apply(|engine| engine.accept_suggestion(revision, text))
        } else {
            BornoIbusUpdate::idle()
        }
    }))
    .unwrap_or_else(|_| BornoIbusUpdate::idle())
}

/// # Safety
/// Same contract as [borno_ibus_candidates_begin].
#[no_mangle]
pub unsafe extern "C" fn borno_ibus_candidates_invalidate(
    session: *mut BornoIbusSession,
    release_worker: u32,
) {
    let _ = catch_unwind(AssertUnwindSafe(|| {
        // SAFETY: exclusive live handle or null.
        if let Some(session) = unsafe { session.as_mut() } {
            session.candidates.invalidate(release_worker != 0);
        }
    }));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        borno_ibus_press, borno_ibus_reset, borno_ibus_session_free, borno_ibus_session_new,
        borno_ibus_set_focus, COMMIT, PREEDIT,
    };
    use std::{
        ffi::CStr,
        thread,
        time::{Duration, Instant},
    };

    struct Editor(*mut BornoIbusSession);
    impl Editor {
        fn new(layout: u32) -> Self {
            let session = borno_ibus_session_new(layout);
            assert!(!session.is_null());
            let editor = Self(session);
            editor.focus(1);
            editor
        }

        fn focus(&self, mode: u32) {
            // SAFETY: the fixture uses every owned handle serially.
            unsafe { borno_ibus_set_focus(self.0, mode) };
        }

        fn type_text(&self, input: &str) -> String {
            let mut literal = String::new();
            for ch in input.chars() {
                let update = self.key(0, u32::from(ch));
                assert_eq!((update.action, update.consumed), (PREEDIT, 1));
                literal = value(update.text).unwrap();
            }
            literal
        }

        fn key(&self, evdev: u32, scalar: u32) -> BornoIbusUpdate {
            // SAFETY: the fixture uses every owned handle serially.
            unsafe { borno_ibus_press(self.0, evdev, scalar, 0) }
        }

        fn begin(&self, emoji: bool) -> BornoIbusCandidates {
            // SAFETY: only this fixture owns the live handle.
            unsafe { borno_ibus_candidates_begin(self.0, u32::from(emoji)) }
        }

        fn poll(&self, token: u64) -> BornoIbusCandidates {
            // SAFETY: only this fixture owns the live handle.
            unsafe { borno_ibus_candidates_poll(self.0, token) }
        }

        fn settle(&self, token: u64) -> BornoIbusCandidates {
            let deadline = Instant::now() + Duration::from_secs(8);
            loop {
                let view = self.poll(token);
                assert_eq!(view.token, token);
                if view.pending == 0 {
                    return view;
                }
                assert!(Instant::now() < deadline, "embedded index did not complete");
                thread::sleep(Duration::from_millis(2));
            }
        }

        fn row(&self, token: u64, row: u32) -> (Option<String>, Option<String>) {
            // SAFETY: pointer access is serialized, copied before mutation.
            let row = unsafe { borno_ibus_candidate_row(self.0, token, row) };
            (value(row.text), value(row.annotation))
        }

        fn accept(&self, token: u64, row: u32) -> BornoIbusUpdate {
            // SAFETY: only this fixture owns the live handle.
            unsafe { borno_ibus_candidate_accept(self.0, token, row) }
        }

        fn reset(&self) {
            // SAFETY: only this fixture owns the live handle.
            unsafe { borno_ibus_reset(self.0) };
        }
    }

    impl Drop for Editor {
        fn drop(&mut self) {
            // SAFETY: this fixture frees its allocation exactly once.
            unsafe { borno_ibus_session_free(self.0) };
        }
    }

    fn value(ptr: *const c_char) -> Option<String> {
        if ptr.is_null() {
            None
        } else {
            // SAFETY: Rust ABI emitted this borrowed pointer and the caller
            // immediately copies it before its next handle mutation.
            Some(unsafe { CStr::from_ptr(ptr) }.to_str().unwrap().into())
        }
    }

    #[test]
    fn exact_release_results_and_deliberate_word_commit() {
        const PACK: &str = include_str!("../../../data/bn/borno-bn-v1.tsv");
        let exact = format!("{PACK}\n{}", borno_lexicon::SEED_TSV);
        let oracle = borno_lexicon::Lexicon::from_tsv_with_written(PACK_REVISION, &exact).unwrap();
        let editor = Editor::new(0);
        let typed = editor.type_text("bhalo");
        assert_eq!(typed, "ভাল");
        let pending = editor.begin(true);
        assert_ne!(pending.token, 0);
        assert_eq!((pending.count, pending.pending), (1, 1));
        // SAFETY: this fixture owns the handle and reads a flag immediately.
        assert!(unsafe { &*editor.0 }.candidates.worker.is_none());
        assert_eq!(editor.row(pending.token, 0).0.as_deref(), Some("ভাল"));
        let rows = editor.settle(pending.token);
        let id = QueryId {
            session: 1,
            activation: 1,
            composition: 1,
            lexicon: PACK_REVISION,
            settings: 1,
        };
        let expected = oracle
            .suggest(&Query::new(id, "bhalo", "ভাল").unwrap())
            .unwrap();
        assert_eq!(rows.count as usize, expected.options().len());
        for (i, expected) in expected.options().iter().enumerate() {
            assert_eq!(
                editor.row(rows.token, i as u32).0.as_deref(),
                Some(expected.text.as_ref()),
            );
        }
        let choice = (1..rows.count)
            .find(|&row| editor.row(rows.token, row).0.as_deref() == Some("ভালো"))
            .unwrap();
        assert_eq!(editor.accept(rows.token, 0).consumed, 0);
        let edit = editor.accept(rows.token, choice);
        assert_eq!((edit.action, edit.consumed), (COMMIT, 1));
        assert_eq!(value(edit.text).as_deref(), Some("ভালো"));
        assert_eq!(editor.accept(rows.token, choice).consumed, 0);
    }

    #[test]
    fn selects_exact_emoji_in_all_phonetics_and_honors_switch() {
        for (layout, keys) in [(0, "kanna"), (1, "kanna"), (2, "kanna")] {
            let editor = Editor::new(layout);
            assert_eq!(editor.type_text(keys), "কান্না");
            let pending = editor.begin(true);
            let ready = editor.settle(pending.token);
            let (glyph, label) = editor.row(ready.token, ready.count - 1);
            assert_eq!(
                (glyph.as_deref(), label.as_deref()),
                (Some("😢"), Some("কান্না"))
            );
            // No choice made: Space and plain Enter commit just the input.
            assert_eq!(value(editor.key(57, 32).text).as_deref(), Some("কান্না "));
            assert_eq!(editor.accept(ready.token, ready.count - 1).consumed, 0);
            editor.type_text(keys);
            let pending = editor.begin(false);
            let ready = editor.settle(pending.token);
            assert!((0..ready.count).all(|row| editor.row(ready.token, row).1.is_none()));
            assert_eq!(value(editor.key(28, 0).text).as_deref(), Some("কান্না"));
            editor.type_text(keys);
            let pending = editor.begin(true);
            let ready = editor.settle(pending.token);
            let edit = editor.accept(ready.token, ready.count - 1);
            assert_eq!((edit.action, edit.consumed), (COMMIT, 1));
            assert_eq!(value(edit.text).as_deref(), Some("😢"));
        }
    }

    #[test]
    fn no_result_crosses_an_edit_focus_reset_or_owner() {
        let a = Editor::new(0);
        let b = Editor::new(0);
        a.type_text("bhalo");
        let a_first = a.begin(true);
        let _ = a.poll(a_first.token);
        a.type_text("t");
        assert_eq!(a.poll(a_first.token).count, 0);
        assert_eq!(a.accept(a_first.token, 1).consumed, 0);
        let a_second = a.begin(true);
        let _ = a.poll(a_second.token);
        b.type_text("kanna");
        let b_first = b.begin(true);
        a.focus(2);
        assert_eq!(a.poll(a_second.token).count, 0);
        assert_eq!(a.row(a_second.token, 0), (None, None));
        assert_eq!(a.accept(a_second.token, 1).consumed, 0);
        assert_eq!(a.begin(true).count, 0);
        let b_result = b.settle(b_first.token);
        assert_eq!(b.row(b_result.token, 0).0.as_deref(), Some("কান্না"));
        b.reset();
        assert_eq!(b.accept(b_result.token, b_result.count - 1).consumed, 0);
        a.focus(1);
        assert_eq!(a.type_text("ami"), "আমি");
        let third = a.begin(true);
        assert_ne!(third.token, a_second.token);
        assert_eq!(a.accept(a_second.token, 1).consumed, 0);
        assert_eq!(Editor::new(3).begin(true).count, 0);
        assert_eq!(Editor::new(4).begin(true).count, 0);
        assert_eq!(Editor::new(5).begin(true).count, 0);
    }
}
