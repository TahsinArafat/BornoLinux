/// Abstract modifiers supplied by the desktop host, not a captured keyboard
/// state. A host resolves XKB Level3/AltGr separately from ordinary Alt. Ctrl,
/// Super, ordinary Alt and reserved chords set `shortcut`.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Modifiers {
    pub shift: bool,
    pub level_three: bool,
    pub shortcut: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum KeyAction {
    Press,
    Repeat,
    Release,
}

/// A caller-supplied key event. The optional number is in Linux evdev space
/// (e.g. KEY_A = 30), not a keysym or an X11/XKB keycode with an offset.
/// `text` is the already decoded text for phonetic modes, not a paste. Fixed
/// layouts use positions regardless of the host's decoded characters.
pub struct KeyEvent<'a> {
    pub evdev_code: Option<u16>,
    pub text: Option<&'a str>,
    pub action: KeyAction,
    pub modifiers: Modifiers,
}

pub(crate) const ESCAPE: u16 = 1;
pub(crate) const BACKSPACE: u16 = 14;
pub(crate) const ENTER: u16 = 28;
pub(crate) const SPACE: u16 = 57;
pub(crate) const KEYPAD_ENTER: u16 = 96;

pub(crate) fn is_modifier(code: u16) -> bool {
    // Ctrl, Shift, Alt, Caps Lock, Num Lock, Scroll Lock and Super.
    matches!(
        code,
        29 | 42 | 54 | 56 | 58 | 69 | 70 | 97 | 100 | 125 | 126
    )
}

/// Map the 47 supported US ANSI positions from caller-supplied Linux codes to
/// unshifted ASCII identities. ISO's extra key, keypad, mouse and other keys
/// are outside the fixed-layout maps. The number assignments are in the
/// Linux UAPI header; this code does not open /dev/input.
pub fn ansi_identity(code: u16) -> Option<u8> {
    const NUMBER_ROW: &[u8] = b"1234567890-=";
    const TOP_ROW: &[u8] = b"qwertyuiop[]";
    const HOME_ROW: &[u8] = b"asdfghjkl;'";
    const BOTTOM_ROW: &[u8] = b"zxcvbnm,./";
    match code {
        2..=13 => Some(NUMBER_ROW[usize::from(code - 2)]),
        16..=27 => Some(TOP_ROW[usize::from(code - 16)]),
        30..=40 => Some(HOME_ROW[usize::from(code - 30)]),
        41 => Some(b'`'),
        43 => Some(b'\\'),
        44..=53 => Some(BOTTOM_ROW[usize::from(code - 44)]),
        _ => None,
    }
}
