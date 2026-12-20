#![forbid(unsafe_code)]

//! Host-neutral Linux input boundary. A desktop adapter owns one
//! [InputContext] per editor and supplies normalized events only while it has
//! focus. No device, display server, clipboard, file, or network access.

mod keys;

use borno_core::{Event, Operation, Profile, Session};
use std::{fmt, str::FromStr};

pub use keys::{ansi_identity, KeyAction, KeyEvent, Modifiers};

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Layout {
    #[default]
    Borno,
    Avro,
    Khipro,
    National,
    Probhat,
    Latin,
}

impl Layout {
    pub const NAMES: &'static str = "borno, avro, khipro, national, probhat, latin";

    pub const fn name(self) -> &'static str {
        match self {
            Self::Borno => "borno",
            Self::Avro => "avro",
            Self::Khipro => "khipro",
            Self::National => "national",
            Self::Probhat => "probhat",
            Self::Latin => "latin",
        }
    }

    fn profile(self) -> Profile {
        match self {
            Self::Borno => Profile::Borno,
            Self::Avro => Profile::Avro,
            Self::Khipro => Profile::KhiproClassic,
            Self::National => Profile::National,
            Self::Probhat => Profile::Probhat,
            Self::Latin => Profile::Latin,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct UnknownLayout;

impl fmt::Display for UnknownLayout {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "unknown layout; use one of: {}", Layout::NAMES)
    }
}

impl std::error::Error for UnknownLayout {}

impl FromStr for Layout {
    type Err = UnknownLayout;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "borno" => Ok(Self::Borno),
            "avro" => Ok(Self::Avro),
            "khipro" | "khipro-classic" => Ok(Self::Khipro),
            "national" | "jatiya" | "jatiyo" => Ok(Self::National),
            "probhat" => Ok(Self::Probhat),
            "latin" | "english" => Ok(Self::Latin),
            _ => Err(UnknownLayout),
        }
    }
}

/// Offline UTF-8 conversion. With fixed layouts ASCII input represents US
/// ANSI key labels (including Shift symbols), not a physical keyboard.
pub fn convert(layout: Layout, input: &str) -> String {
    borno_core::transliterate_with_profile(input, layout.profile())
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Focus {
    /// The host has not reported a focused editor.
    #[default]
    Inactive,
    Editable,
    /// E.g. a password field. Do not even inspect input in this state.
    Protected,
}

#[derive(Debug, Eq, PartialEq)]
pub enum Action {
    None,
    /// Replace the preedit owned by this context with this string.
    Preedit(String),
    /// Clear this context's preedit only; don't delete committed text.
    ClearPreedit,
    /// Replace this context's preedit by committed text, or insert when absent.
    Commit(String),
}

/// Apply the action first, then forward the ORIGINAL key only when
/// `consumed` is false. The returned text doesn't append the original key
/// unless the engine already consumed it as a delimiter or fixed key.
#[derive(Debug, Eq, PartialEq)]
pub struct Update {
    pub action: Action,
    pub consumed: bool,
    /// A stamp local to this input context. It changes on every state change,
    /// including focus and layout changes; compare equality, not a global ID.
    pub revision: u64,
}

/// One context for one editor. Never move a context across editors while it
/// has a preedit and never apply an update to a different editor. Always apply
/// a lifecycle edit before reassigning focus.
pub struct InputContext {
    engine: Session,
    layout: Layout,
    focus: Focus,
    revision: u64,
    core_revision: u64,
}

impl InputContext {
    /// Starts inactive: it won't accept input until the host grants focus.
    pub fn new(layout: Layout) -> Self {
        Self {
            engine: Session::new(layout.profile()),
            layout,
            focus: Focus::Inactive,
            revision: 0,
            core_revision: 0,
        }
    }

    pub fn layout(&self) -> Layout {
        self.layout
    }

    pub fn focus(&self) -> Focus {
        self.focus
    }

    /// On loss of focus, cancel rather than send text to a new editor. Apply
    /// the returned clear on the old editor if it still owns the preedit. The
    /// host should call this before constructing/routing any protected input.
    pub fn set_focus(&mut self, focus: Focus) -> Update {
        if self.focus == focus {
            return self.idle();
        }
        let action = self.step(Event::Escape).action;
        self.focus = focus;
        self.advance();
        self.update(action, false)
    }

    /// Commit any literal preedit to this editor before the layout changes.
    pub fn set_layout(&mut self, layout: Layout) -> Update {
        if self.layout == layout {
            return self.idle();
        }
        let action = self.step(Event::Finalize).action;
        self.layout = layout;
        self.engine = Session::new(layout.profile());
        self.core_revision = 0;
        self.advance();
        self.update(action, false)
    }

    pub fn cancel(&mut self) -> Update {
        let action = self.step(Event::Escape).action;
        self.update(action, false)
    }

    pub fn commit(&mut self) -> Update {
        self.step(Event::Finalize)
    }

    /// Sync after the editor itself dropped its preedit (cursor/focus reset
    /// confirmed by the framework). Return no document edit, so the caller
    /// can't erase a field it no longer owns.
    pub fn host_reset(&mut self) -> Update {
        self.step(Event::Reset)
    }

    /// Read only a live, locally generated preedit at the current revision.
    /// No editor/document text crosses this boundary.
    pub fn suggestion_input(&self) -> Option<(u64, &str, &str)> {
        if self.focus != Focus::Editable
            || !matches!(self.layout, Layout::Borno | Layout::Avro | Layout::Khipro)
        {
            return None;
        }
        let (reading, literal) = self.engine.suggestion_input(self.core_revision)?;
        Some((self.revision, reading, literal))
    }

    /// Commit a deliberate candidate only to the same live composition.
    /// The adapter must first verify focus and a row from its live result.
    pub fn accept_suggestion(&mut self, revision: u64, replacement: String) -> Update {
        if self.revision != revision
            || self.suggestion_input().is_none()
            || replacement.is_empty()
            || replacement.len() > 192
            || replacement.chars().any(char::is_control)
        {
            return self.idle();
        }
        if matches!(self.step(Event::Enter).action, Action::Commit(_)) {
            self.update(Action::Commit(replacement), true)
        } else {
            self.idle()
        }
    }

    pub fn handle(&mut self, key: KeyEvent<'_>) -> Update {
        if self.focus != Focus::Editable
            || key.action == KeyAction::Release
            || key.evdev_code.is_some_and(keys::is_modifier)
        {
            return self.idle();
        }
        let fixed = self.layout.profile().is_fixed();
        if key.modifiers.shortcut || (key.modifiers.level_three && !fixed) {
            return self.commit();
        }
        match key.evdev_code {
            Some(keys::ESCAPE) => self.step(Event::Escape),
            Some(keys::BACKSPACE) => self.step(Event::Backspace),
            Some(keys::ENTER | keys::KEYPAD_ENTER) => self.step(Event::Enter),
            Some(keys::SPACE) if !key.modifiers.level_three => self.step(Event::Text(" ")),
            Some(code) if fixed => match ansi_identity(code) {
                Some(key_id) => self.step(Event::PhysicalKey {
                    key: key_id,
                    shifted: key.modifiers.shift,
                    alt: key.modifiers.level_three,
                }),
                None => self.idle(),
            },
            _ if fixed => self.idle(),
            _ => match key.text {
                Some(text) => self.step(Event::Text(text)),
                None => self.commit(),
            },
        }
    }

    fn step(&mut self, event: Event<'_>) -> Update {
        let edit = self.engine.step(event);
        if self.core_revision != edit.revision {
            self.core_revision = edit.revision;
            self.advance();
        }
        let action = match edit.operation {
            Operation::None => Action::None,
            Operation::Mark => Action::Preedit(edit.text),
            Operation::ClearMark => Action::ClearPreedit,
            Operation::Insert => Action::Commit(edit.text),
        };
        self.update(action, edit.consumed)
    }

    fn update(&self, action: Action, consumed: bool) -> Update {
        Update {
            action,
            consumed,
            revision: self.revision,
        }
    }

    fn idle(&self) -> Update {
        self.update(Action::None, false)
    }

    fn advance(&mut self) {
        self.revision = self.revision.saturating_add(1);
    }
}
