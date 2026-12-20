#![deny(unsafe_op_in_unsafe_fn)]

//! Private scalar-only ABI between Direct GTK4 and the portable sessions.
//! Historical symbol names do not link or register IBus.
//! See adapters/shared/borno_abi.h.

use borno_linux::{Action, Focus, InputContext, KeyAction, KeyEvent, Layout, Modifiers, Update};
use std::{
    ffi::{c_char, CString},
    panic::{catch_unwind, AssertUnwindSafe},
    ptr,
};

mod suggestions;

const PREEDIT: u32 = 1;
const CLEAR: u32 = 2;
const COMMIT: u32 = 3;

const SHIFT: u32 = 1;
const LEVEL3: u32 = 2;
const SHORTCUT: u32 = 4;

#[repr(C)]
pub struct BornoIbusUpdate {
    action: u32,
    consumed: u32,
    text: *const c_char,
}

impl BornoIbusUpdate {
    fn idle() -> Self {
        Self {
            action: 0,
            consumed: 0,
            text: ptr::null(),
        }
    }
}

pub struct BornoIbusSession {
    engine: InputContext,
    text: Option<CString>,
    poisoned: bool,
    candidates: suggestions::Candidates,
}

impl BornoIbusSession {
    fn apply(&mut self, operation: impl FnOnce(&mut InputContext) -> Update) -> BornoIbusUpdate {
        if self.poisoned {
            return BornoIbusUpdate::idle();
        }
        self.text = None;
        // No C callback executes before this private borrow ends. A Rust
        // panic poisons this handle instead of escaping into GLib or reusing
        // an incompletely mutated draft.
        let result = catch_unwind(AssertUnwindSafe(|| {
            let update = operation(&mut self.engine);
            self.candidates.invalidate_changed(update.revision);
            let (action, text) = match update.action {
                Action::None => (0, None),
                Action::ClearPreedit => (CLEAR, None),
                Action::Preedit(text) => (PREEDIT, Some(text)),
                Action::Commit(text) => (COMMIT, Some(text)),
            };
            let text_ptr = match text {
                None => ptr::null(),
                Some(text) => {
                    // The reducer emits only bounded validated UTF-8. Treat
                    // any future embedded NUL as an ownership fault, not
                    // truncated input or a partial document write.
                    self.text = Some(CString::new(text).ok()?);
                    self.text.as_deref()?.as_ptr()
                }
            };
            Some(BornoIbusUpdate {
                action,
                consumed: u32::from(update.consumed),
                text: text_ptr,
            })
        }));
        match result {
            Ok(Some(update)) => update,
            _ => {
                self.poisoned = true;
                self.candidates.invalidate(true);
                BornoIbusUpdate {
                    action: CLEAR,
                    ..BornoIbusUpdate::idle()
                }
            }
        }
    }
}

#[no_mangle]
pub extern "C" fn borno_ibus_session_new(layout: u32) -> *mut BornoIbusSession {
    let layout = match layout {
        0 => Layout::Borno,
        1 => Layout::Avro,
        2 => Layout::Khipro,
        3 => Layout::National,
        4 => Layout::Probhat,
        5 => Layout::Latin,
        _ => return ptr::null_mut(),
    };
    catch_unwind(|| {
        Box::into_raw(Box::new(BornoIbusSession {
            engine: InputContext::new(layout),
            text: None,
            poisoned: false,
            candidates: suggestions::Candidates::default(),
        }))
    })
    .unwrap_or(ptr::null_mut())
}

/// # Safety
/// The handle must be null or returned by `borno_ibus_session_new` and not
/// yet freed. No other call may run on the handle at the same time.
#[no_mangle]
pub unsafe extern "C" fn borno_ibus_session_free(session: *mut BornoIbusSession) {
    if !session.is_null() {
        // SAFETY: the caller transfers the live allocation exactly once.
        drop(unsafe { Box::from_raw(session) });
    }
}

/// # Safety
/// The handle must be null or valid and exclusively owned by this call.
/// Set focus to inactive (0), editable (1), or protected (2). Unknown values
/// are treated as inactive.
#[no_mangle]
pub unsafe extern "C" fn borno_ibus_set_focus(
    session: *mut BornoIbusSession,
    focus: u32,
) -> BornoIbusUpdate {
    let Some(session) = (unsafe { session.as_mut() }) else {
        return BornoIbusUpdate::idle();
    };
    session.apply(|engine| {
        engine.set_focus(match focus {
            1 => Focus::Editable,
            2 => Focus::Protected,
            _ => Focus::Inactive,
        })
    })
}

/// # Safety
/// The handle must be null or valid and exclusively owned by this call.
#[no_mangle]
pub unsafe extern "C" fn borno_ibus_reset(session: *mut BornoIbusSession) -> BornoIbusUpdate {
    let Some(session) = (unsafe { session.as_mut() }) else {
        return BornoIbusUpdate::idle();
    };
    session.apply(InputContext::cancel)
}

/// # Safety
/// The handle must be null or valid and exclusively owned by this call.
/// Use 0 (or an out-of-range number) for no evdev code or Unicode scalar.
#[no_mangle]
pub unsafe extern "C" fn borno_ibus_press(
    session: *mut BornoIbusSession,
    evdev_code: u32,
    scalar: u32,
    modifiers: u32,
) -> BornoIbusUpdate {
    let Some(session) = (unsafe { session.as_mut() }) else {
        return BornoIbusUpdate::idle();
    };
    session.apply(|engine| {
        // Protected and inactive focus never decode or retain event content.
        let mut utf8 = [0; 4];
        let text = if engine.focus() == Focus::Editable && scalar != 0 {
            char::from_u32(scalar).map(|ch| &*ch.encode_utf8(&mut utf8))
        } else {
            None
        };
        engine.handle(KeyEvent {
            evdev_code: u16::try_from(evdev_code).ok().filter(|&code| code != 0),
            text,
            action: KeyAction::Press,
            modifiers: Modifiers {
                shift: modifiers & SHIFT != 0,
                level_three: modifiers & LEVEL3 != 0,
                shortcut: modifiers & SHORTCUT != 0,
            },
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::CStr;

    fn assert_text(update: BornoIbusUpdate, action: u32, consumed: u32, text: &str) {
        assert_eq!((update.action, update.consumed), (action, consumed));
        assert!(!update.text.is_null());
        // SAFETY: the update's handle remains live and hasn't been called again.
        assert_eq!(
            unsafe { CStr::from_ptr(update.text) }.to_str().unwrap(),
            text
        );
    }

    #[test]
    fn output_lifetime_scope_and_protected_transition() {
        let a = borno_ibus_session_new(0);
        let b = borno_ibus_session_new(4);
        assert!(!a.is_null() && !b.is_null());
        // SAFETY: handles are exclusively called, inspected before their next
        // calls, and each freed exactly once.
        unsafe {
            assert_eq!(borno_ibus_press(a, 30, 97, 0).consumed, 0);
            borno_ibus_set_focus(a, 1);
            let previous = borno_ibus_press(a, 30, 97, 0);
            borno_ibus_set_focus(b, 1);
            assert_text(borno_ibus_press(b, 19, 114, LEVEL3), COMMIT, 1, "₹");
            assert_text(previous, PREEDIT, 1, "আ");
            assert_eq!(borno_ibus_set_focus(a, 2).action, CLEAR);
            assert_eq!(borno_ibus_press(a, 50, 109, 0).consumed, 0);
            borno_ibus_set_focus(a, 1);
            assert_text(borno_ibus_press(a, 30, 97, 0), PREEDIT, 1, "আ");
            assert_eq!(borno_ibus_reset(a).action, CLEAR);
            borno_ibus_session_free(a);
            borno_ibus_session_free(b);
        }
    }

    #[test]
    fn invalid_layout_null_and_nonunicode_values_have_no_output() {
        assert!(borno_ibus_session_new(6).is_null());
        let session = borno_ibus_session_new(0);
        // SAFETY: null is allowed; the test calls its live handle serially.
        unsafe {
            assert_eq!(borno_ibus_press(ptr::null_mut(), 0, 0, 0).action, 0);
            borno_ibus_set_focus(session, 1);
            let noop = borno_ibus_press(session, 0x10000, 0xd800, 0);
            assert_eq!((noop.action, noop.consumed), (0, 0));
            assert!(noop.text.is_null());
            borno_ibus_session_free(session);
        }
    }
}
