//! Platform-neutral physical key codes, modifiers, and IME passthrough rules.

use core::ops::{BitAnd, BitOr};

/// Modifier flags packed into a single byte (`Shift | Ctrl | Alt | Super`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Modifiers(u8);

impl Modifiers {
    /// Shift key bitmask.
    pub const SHIFT: u8 = 1 << 0;
    /// Control key bitmask.
    pub const CTRL: u8 = 1 << 1;
    /// Alt / Option key bitmask.
    pub const ALT: u8 = 1 << 2;
    /// Super / Command / Windows key bitmask.
    pub const SUPER: u8 = 1 << 3;

    /// Empty modifier set with no flags held.
    pub const fn empty() -> Self {
        Self(0)
    }

    /// Construct from a raw bitmask, discarding unknown upper bits.
    pub const fn from_bits(bits: u8) -> Self {
        Self(bits & (Self::SHIFT | Self::CTRL | Self::ALT | Self::SUPER))
    }

    /// Return the packed modifier bitmask.
    pub const fn bits(self) -> u8 {
        self.0
    }

    /// True when no modifiers are held.
    pub const fn is_empty(self) -> bool {
        self.0 == 0
    }

    /// True when Shift is held.
    pub const fn shift(self) -> bool {
        self.0 & Self::SHIFT != 0
    }

    /// True when Ctrl is held.
    pub const fn ctrl(self) -> bool {
        self.0 & Self::CTRL != 0
    }

    /// True when Alt / Option is held.
    pub const fn alt(self) -> bool {
        self.0 & Self::ALT != 0
    }

    /// True when Super / Command / Windows is held.
    pub const fn super_key(self) -> bool {
        self.0 & Self::SUPER != 0
    }

    /// True when the platform's primary shortcut modifier is held
    /// (`Super/Cmd` on Apple platforms, `Ctrl` elsewhere).
    pub const fn primary(self, apple_platform: bool) -> bool {
        if apple_platform {
            self.super_key()
        } else {
            self.ctrl()
        }
    }

    /// True when every flag in `other` is also present in `self`.
    pub const fn contains(self, other: Self) -> bool {
        self.0 & other.0 == other.0
    }

    /// Return the union of `self` and `other`.
    pub const fn with(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }

    /// Return `self` with any flags in `other` cleared.
    pub const fn without(self, other: Self) -> Self {
        Self(self.0 & !other.0)
    }

    /// Number of modifier bits currently set.
    pub const fn count(self) -> u32 {
        self.0.count_ones()
    }
}

impl BitOr for Modifiers {
    type Output = Self;

    fn bitor(self, rhs: Self) -> Self::Output {
        self.with(rhs)
    }
}

impl BitAnd for Modifiers {
    type Output = Self;

    fn bitand(self, rhs: Self) -> Self::Output {
        Self(self.0 & rhs.0)
    }
}

/// US-ANSI physical key identity, independent of windowing crate or OS layout.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[allow(missing_docs)]
#[non_exhaustive]
pub enum PhysicalKey {
    KeyA,
    KeyB,
    KeyC,
    KeyD,
    KeyE,
    KeyF,
    KeyG,
    KeyH,
    KeyI,
    KeyJ,
    KeyK,
    KeyL,
    KeyM,
    KeyN,
    KeyO,
    KeyP,
    KeyQ,
    KeyR,
    KeyS,
    KeyT,
    KeyU,
    KeyV,
    KeyW,
    KeyX,
    KeyY,
    KeyZ,
    Digit0,
    Digit1,
    Digit2,
    Digit3,
    Digit4,
    Digit5,
    Digit6,
    Digit7,
    Digit8,
    Digit9,
    Enter,
    Escape,
    Backspace,
    Tab,
    Space,
    Minus,
    Equal,
    BracketLeft,
    BracketRight,
    Backslash,
    Semicolon,
    Quote,
    Backquote,
    Comma,
    Period,
    Slash,
    CapsLock,
    F1,
    F2,
    F3,
    F4,
    F5,
    F6,
    F7,
    F8,
    F9,
    F10,
    F11,
    F12,
    F13,
    F14,
    F15,
    F16,
    F17,
    F18,
    F19,
    F20,
    PrintScreen,
    ScrollLock,
    Pause,
    Insert,
    Home,
    PageUp,
    Delete,
    End,
    PageDown,
    ArrowRight,
    ArrowLeft,
    ArrowDown,
    ArrowUp,
    NumLock,
    NumpadDivide,
    NumpadMultiply,
    NumpadSubtract,
    NumpadAdd,
    NumpadEnter,
    Numpad0,
    Numpad1,
    Numpad2,
    Numpad3,
    Numpad4,
    Numpad5,
    Numpad6,
    Numpad7,
    Numpad8,
    Numpad9,
    NumpadDecimal,
    NumpadEqual,
}

impl PhysicalKey {
    /// Map USB HID Usage Page 0x07 (Keyboard/Keypad) codes.
    ///
    /// Modifier usages (`0xE0..=0xE7`) return `None` because modifiers are
    /// tracked separately via [`Modifiers`].
    pub const fn from_hid_usage(usage: u32) -> Option<Self> {
        Some(match usage {
            0x04 => Self::KeyA,
            0x05 => Self::KeyB,
            0x06 => Self::KeyC,
            0x07 => Self::KeyD,
            0x08 => Self::KeyE,
            0x09 => Self::KeyF,
            0x0A => Self::KeyG,
            0x0B => Self::KeyH,
            0x0C => Self::KeyI,
            0x0D => Self::KeyJ,
            0x0E => Self::KeyK,
            0x0F => Self::KeyL,
            0x10 => Self::KeyM,
            0x11 => Self::KeyN,
            0x12 => Self::KeyO,
            0x13 => Self::KeyP,
            0x14 => Self::KeyQ,
            0x15 => Self::KeyR,
            0x16 => Self::KeyS,
            0x17 => Self::KeyT,
            0x18 => Self::KeyU,
            0x19 => Self::KeyV,
            0x1A => Self::KeyW,
            0x1B => Self::KeyX,
            0x1C => Self::KeyY,
            0x1D => Self::KeyZ,
            0x1E => Self::Digit1,
            0x1F => Self::Digit2,
            0x20 => Self::Digit3,
            0x21 => Self::Digit4,
            0x22 => Self::Digit5,
            0x23 => Self::Digit6,
            0x24 => Self::Digit7,
            0x25 => Self::Digit8,
            0x26 => Self::Digit9,
            0x27 => Self::Digit0,
            0x28 => Self::Enter,
            0x29 => Self::Escape,
            0x2A => Self::Backspace,
            0x2B => Self::Tab,
            0x2C => Self::Space,
            0x2D => Self::Minus,
            0x2E => Self::Equal,
            0x2F => Self::BracketLeft,
            0x30 => Self::BracketRight,
            0x31 => Self::Backslash,
            0x33 => Self::Semicolon,
            0x34 => Self::Quote,
            0x35 => Self::Backquote,
            0x36 => Self::Comma,
            0x37 => Self::Period,
            0x38 => Self::Slash,
            0x39 => Self::CapsLock,
            0x3A => Self::F1,
            0x3B => Self::F2,
            0x3C => Self::F3,
            0x3D => Self::F4,
            0x3E => Self::F5,
            0x3F => Self::F6,
            0x40 => Self::F7,
            0x41 => Self::F8,
            0x42 => Self::F9,
            0x43 => Self::F10,
            0x44 => Self::F11,
            0x45 => Self::F12,
            0x46 => Self::PrintScreen,
            0x47 => Self::ScrollLock,
            0x48 => Self::Pause,
            0x49 => Self::Insert,
            0x4A => Self::Home,
            0x4B => Self::PageUp,
            0x4C => Self::Delete,
            0x4D => Self::End,
            0x4E => Self::PageDown,
            0x4F => Self::ArrowRight,
            0x50 => Self::ArrowLeft,
            0x51 => Self::ArrowDown,
            0x52 => Self::ArrowUp,
            0x53 => Self::NumLock,
            0x54 => Self::NumpadDivide,
            0x55 => Self::NumpadMultiply,
            0x56 => Self::NumpadSubtract,
            0x57 => Self::NumpadAdd,
            0x58 => Self::NumpadEnter,
            0x59 => Self::Numpad1,
            0x5A => Self::Numpad2,
            0x5B => Self::Numpad3,
            0x5C => Self::Numpad4,
            0x5D => Self::Numpad5,
            0x5E => Self::Numpad6,
            0x5F => Self::Numpad7,
            0x60 => Self::Numpad8,
            0x61 => Self::Numpad9,
            0x62 => Self::Numpad0,
            0x63 => Self::NumpadDecimal,
            0x67 => Self::NumpadEqual,
            0x68 => Self::F13,
            0x69 => Self::F14,
            0x6A => Self::F15,
            0x6B => Self::F16,
            0x6C => Self::F17,
            0x6D => Self::F18,
            0x6E => Self::F19,
            0x6F => Self::F20,
            _ => return None,
        })
    }

    /// Convert this key back to its USB HID Usage Page 0x07 code.
    pub const fn to_hid_usage(self) -> u32 {
        match self {
            Self::KeyA => 0x04,
            Self::KeyB => 0x05,
            Self::KeyC => 0x06,
            Self::KeyD => 0x07,
            Self::KeyE => 0x08,
            Self::KeyF => 0x09,
            Self::KeyG => 0x0A,
            Self::KeyH => 0x0B,
            Self::KeyI => 0x0C,
            Self::KeyJ => 0x0D,
            Self::KeyK => 0x0E,
            Self::KeyL => 0x0F,
            Self::KeyM => 0x10,
            Self::KeyN => 0x11,
            Self::KeyO => 0x12,
            Self::KeyP => 0x13,
            Self::KeyQ => 0x14,
            Self::KeyR => 0x15,
            Self::KeyS => 0x16,
            Self::KeyT => 0x17,
            Self::KeyU => 0x18,
            Self::KeyV => 0x19,
            Self::KeyW => 0x1A,
            Self::KeyX => 0x1B,
            Self::KeyY => 0x1C,
            Self::KeyZ => 0x1D,
            Self::Digit1 => 0x1E,
            Self::Digit2 => 0x1F,
            Self::Digit3 => 0x20,
            Self::Digit4 => 0x21,
            Self::Digit5 => 0x22,
            Self::Digit6 => 0x23,
            Self::Digit7 => 0x24,
            Self::Digit8 => 0x25,
            Self::Digit9 => 0x26,
            Self::Digit0 => 0x27,
            Self::Enter => 0x28,
            Self::Escape => 0x29,
            Self::Backspace => 0x2A,
            Self::Tab => 0x2B,
            Self::Space => 0x2C,
            Self::Minus => 0x2D,
            Self::Equal => 0x2E,
            Self::BracketLeft => 0x2F,
            Self::BracketRight => 0x30,
            Self::Backslash => 0x31,
            Self::Semicolon => 0x33,
            Self::Quote => 0x34,
            Self::Backquote => 0x35,
            Self::Comma => 0x36,
            Self::Period => 0x37,
            Self::Slash => 0x38,
            Self::CapsLock => 0x39,
            Self::F1 => 0x3A,
            Self::F2 => 0x3B,
            Self::F3 => 0x3C,
            Self::F4 => 0x3D,
            Self::F5 => 0x3E,
            Self::F6 => 0x3F,
            Self::F7 => 0x40,
            Self::F8 => 0x41,
            Self::F9 => 0x42,
            Self::F10 => 0x43,
            Self::F11 => 0x44,
            Self::F12 => 0x45,
            Self::PrintScreen => 0x46,
            Self::ScrollLock => 0x47,
            Self::Pause => 0x48,
            Self::Insert => 0x49,
            Self::Home => 0x4A,
            Self::PageUp => 0x4B,
            Self::Delete => 0x4C,
            Self::End => 0x4D,
            Self::PageDown => 0x4E,
            Self::ArrowRight => 0x4F,
            Self::ArrowLeft => 0x50,
            Self::ArrowDown => 0x51,
            Self::ArrowUp => 0x52,
            Self::NumLock => 0x53,
            Self::NumpadDivide => 0x54,
            Self::NumpadMultiply => 0x55,
            Self::NumpadSubtract => 0x56,
            Self::NumpadAdd => 0x57,
            Self::NumpadEnter => 0x58,
            Self::Numpad1 => 0x59,
            Self::Numpad2 => 0x5A,
            Self::Numpad3 => 0x5B,
            Self::Numpad4 => 0x5C,
            Self::Numpad5 => 0x5D,
            Self::Numpad6 => 0x5E,
            Self::Numpad7 => 0x5F,
            Self::Numpad8 => 0x60,
            Self::Numpad9 => 0x61,
            Self::Numpad0 => 0x62,
            Self::NumpadDecimal => 0x63,
            Self::NumpadEqual => 0x67,
            Self::F13 => 0x68,
            Self::F14 => 0x69,
            Self::F15 => 0x6A,
            Self::F16 => 0x6B,
            Self::F17 => 0x6C,
            Self::F18 => 0x6D,
            Self::F19 => 0x6E,
            Self::F20 => 0x6F,
        }
    }

    /// Map a W3C `KeyboardEvent.code` string to a [`PhysicalKey`].
    pub fn from_dom_code(code: &str) -> Option<Self> {
        Some(match code {
            "KeyA" => Self::KeyA,
            "KeyB" => Self::KeyB,
            "KeyC" => Self::KeyC,
            "KeyD" => Self::KeyD,
            "KeyE" => Self::KeyE,
            "KeyF" => Self::KeyF,
            "KeyG" => Self::KeyG,
            "KeyH" => Self::KeyH,
            "KeyI" => Self::KeyI,
            "KeyJ" => Self::KeyJ,
            "KeyK" => Self::KeyK,
            "KeyL" => Self::KeyL,
            "KeyM" => Self::KeyM,
            "KeyN" => Self::KeyN,
            "KeyO" => Self::KeyO,
            "KeyP" => Self::KeyP,
            "KeyQ" => Self::KeyQ,
            "KeyR" => Self::KeyR,
            "KeyS" => Self::KeyS,
            "KeyT" => Self::KeyT,
            "KeyU" => Self::KeyU,
            "KeyV" => Self::KeyV,
            "KeyW" => Self::KeyW,
            "KeyX" => Self::KeyX,
            "KeyY" => Self::KeyY,
            "KeyZ" => Self::KeyZ,
            "Digit0" => Self::Digit0,
            "Digit1" => Self::Digit1,
            "Digit2" => Self::Digit2,
            "Digit3" => Self::Digit3,
            "Digit4" => Self::Digit4,
            "Digit5" => Self::Digit5,
            "Digit6" => Self::Digit6,
            "Digit7" => Self::Digit7,
            "Digit8" => Self::Digit8,
            "Digit9" => Self::Digit9,
            "Enter" => Self::Enter,
            "Escape" => Self::Escape,
            "Backspace" => Self::Backspace,
            "Tab" => Self::Tab,
            "Space" => Self::Space,
            "Minus" => Self::Minus,
            "Equal" => Self::Equal,
            "BracketLeft" => Self::BracketLeft,
            "BracketRight" => Self::BracketRight,
            "Backslash" => Self::Backslash,
            "Semicolon" => Self::Semicolon,
            "Quote" => Self::Quote,
            "Backquote" => Self::Backquote,
            "Comma" => Self::Comma,
            "Period" => Self::Period,
            "Slash" => Self::Slash,
            "CapsLock" => Self::CapsLock,
            "F1" => Self::F1,
            "F2" => Self::F2,
            "F3" => Self::F3,
            "F4" => Self::F4,
            "F5" => Self::F5,
            "F6" => Self::F6,
            "F7" => Self::F7,
            "F8" => Self::F8,
            "F9" => Self::F9,
            "F10" => Self::F10,
            "F11" => Self::F11,
            "F12" => Self::F12,
            "F13" => Self::F13,
            "F14" => Self::F14,
            "F15" => Self::F15,
            "F16" => Self::F16,
            "F17" => Self::F17,
            "F18" => Self::F18,
            "F19" => Self::F19,
            "F20" => Self::F20,
            "PrintScreen" => Self::PrintScreen,
            "ScrollLock" => Self::ScrollLock,
            "Pause" => Self::Pause,
            "Insert" => Self::Insert,
            "Home" => Self::Home,
            "PageUp" => Self::PageUp,
            "Delete" => Self::Delete,
            "End" => Self::End,
            "PageDown" => Self::PageDown,
            "ArrowRight" => Self::ArrowRight,
            "ArrowLeft" => Self::ArrowLeft,
            "ArrowDown" => Self::ArrowDown,
            "ArrowUp" => Self::ArrowUp,
            "NumLock" => Self::NumLock,
            "NumpadDivide" => Self::NumpadDivide,
            "NumpadMultiply" => Self::NumpadMultiply,
            "NumpadSubtract" => Self::NumpadSubtract,
            "NumpadAdd" => Self::NumpadAdd,
            "NumpadEnter" => Self::NumpadEnter,
            "Numpad0" => Self::Numpad0,
            "Numpad1" => Self::Numpad1,
            "Numpad2" => Self::Numpad2,
            "Numpad3" => Self::Numpad3,
            "Numpad4" => Self::Numpad4,
            "Numpad5" => Self::Numpad5,
            "Numpad6" => Self::Numpad6,
            "Numpad7" => Self::Numpad7,
            "Numpad8" => Self::Numpad8,
            "Numpad9" => Self::Numpad9,
            "NumpadDecimal" => Self::NumpadDecimal,
            "NumpadEqual" => Self::NumpadEqual,
            _ => return None,
        })
    }

    /// Return the W3C `KeyboardEvent.code` string for this key.
    pub const fn to_dom_code(self) -> &'static str {
        match self {
            Self::KeyA => "KeyA",
            Self::KeyB => "KeyB",
            Self::KeyC => "KeyC",
            Self::KeyD => "KeyD",
            Self::KeyE => "KeyE",
            Self::KeyF => "KeyF",
            Self::KeyG => "KeyG",
            Self::KeyH => "KeyH",
            Self::KeyI => "KeyI",
            Self::KeyJ => "KeyJ",
            Self::KeyK => "KeyK",
            Self::KeyL => "KeyL",
            Self::KeyM => "KeyM",
            Self::KeyN => "KeyN",
            Self::KeyO => "KeyO",
            Self::KeyP => "KeyP",
            Self::KeyQ => "KeyQ",
            Self::KeyR => "KeyR",
            Self::KeyS => "KeyS",
            Self::KeyT => "KeyT",
            Self::KeyU => "KeyU",
            Self::KeyV => "KeyV",
            Self::KeyW => "KeyW",
            Self::KeyX => "KeyX",
            Self::KeyY => "KeyY",
            Self::KeyZ => "KeyZ",
            Self::Digit0 => "Digit0",
            Self::Digit1 => "Digit1",
            Self::Digit2 => "Digit2",
            Self::Digit3 => "Digit3",
            Self::Digit4 => "Digit4",
            Self::Digit5 => "Digit5",
            Self::Digit6 => "Digit6",
            Self::Digit7 => "Digit7",
            Self::Digit8 => "Digit8",
            Self::Digit9 => "Digit9",
            Self::Enter => "Enter",
            Self::Escape => "Escape",
            Self::Backspace => "Backspace",
            Self::Tab => "Tab",
            Self::Space => "Space",
            Self::Minus => "Minus",
            Self::Equal => "Equal",
            Self::BracketLeft => "BracketLeft",
            Self::BracketRight => "BracketRight",
            Self::Backslash => "Backslash",
            Self::Semicolon => "Semicolon",
            Self::Quote => "Quote",
            Self::Backquote => "Backquote",
            Self::Comma => "Comma",
            Self::Period => "Period",
            Self::Slash => "Slash",
            Self::CapsLock => "CapsLock",
            Self::F1 => "F1",
            Self::F2 => "F2",
            Self::F3 => "F3",
            Self::F4 => "F4",
            Self::F5 => "F5",
            Self::F6 => "F6",
            Self::F7 => "F7",
            Self::F8 => "F8",
            Self::F9 => "F9",
            Self::F10 => "F10",
            Self::F11 => "F11",
            Self::F12 => "F12",
            Self::F13 => "F13",
            Self::F14 => "F14",
            Self::F15 => "F15",
            Self::F16 => "F16",
            Self::F17 => "F17",
            Self::F18 => "F18",
            Self::F19 => "F19",
            Self::F20 => "F20",
            Self::PrintScreen => "PrintScreen",
            Self::ScrollLock => "ScrollLock",
            Self::Pause => "Pause",
            Self::Insert => "Insert",
            Self::Home => "Home",
            Self::PageUp => "PageUp",
            Self::Delete => "Delete",
            Self::End => "End",
            Self::PageDown => "PageDown",
            Self::ArrowRight => "ArrowRight",
            Self::ArrowLeft => "ArrowLeft",
            Self::ArrowDown => "ArrowDown",
            Self::ArrowUp => "ArrowUp",
            Self::NumLock => "NumLock",
            Self::NumpadDivide => "NumpadDivide",
            Self::NumpadMultiply => "NumpadMultiply",
            Self::NumpadSubtract => "NumpadSubtract",
            Self::NumpadAdd => "NumpadAdd",
            Self::NumpadEnter => "NumpadEnter",
            Self::Numpad0 => "Numpad0",
            Self::Numpad1 => "Numpad1",
            Self::Numpad2 => "Numpad2",
            Self::Numpad3 => "Numpad3",
            Self::Numpad4 => "Numpad4",
            Self::Numpad5 => "Numpad5",
            Self::Numpad6 => "Numpad6",
            Self::Numpad7 => "Numpad7",
            Self::Numpad8 => "Numpad8",
            Self::Numpad9 => "Numpad9",
            Self::NumpadDecimal => "NumpadDecimal",
            Self::NumpadEqual => "NumpadEqual",
        }
    }

    /// True for non-printable navigation/confirmation keys that should still
    /// reach game dialogs when an OS IME (`insertText:` / `deleteBackward`)
    /// owns text entry.
    pub const fn is_text_editing_passthrough(self) -> bool {
        matches!(
            self,
            Self::Enter
                | Self::NumpadEnter
                | Self::Escape
                | Self::Tab
                | Self::Delete
                | Self::ArrowLeft
                | Self::ArrowRight
                | Self::ArrowUp
                | Self::ArrowDown
                | Self::Home
                | Self::End
        )
    }

    /// True for standard editing chords (`Cmd/Ctrl + A/C/V/X/Z/Y` without Alt)
    /// that should continue reaching text fields while game hotkeys are gated.
    pub const fn is_text_editing_shortcut(self, mods: Modifiers, apple_platform: bool) -> bool {
        if !mods.primary(apple_platform) || mods.alt() {
            return false;
        }
        matches!(
            self,
            Self::KeyA | Self::KeyC | Self::KeyV | Self::KeyX | Self::KeyZ | Self::KeyY
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hid_and_dom_codes_round_trip_every_key() {
        for usage in 0x00..=0xFF {
            if let Some(key) = PhysicalKey::from_hid_usage(usage) {
                assert_eq!(key.to_hid_usage(), usage);
                assert_eq!(PhysicalKey::from_hid_usage(key.to_hid_usage()), Some(key));
                let dom = key.to_dom_code();
                assert_eq!(PhysicalKey::from_dom_code(dom), Some(key));
            }
        }
        for usage in 0xE0..=0xE7 {
            assert_eq!(PhysicalKey::from_hid_usage(usage), None);
        }
        assert_eq!(PhysicalKey::from_dom_code("Unknown"), None);
    }

    #[test]
    fn modifiers_operations_and_primary() {
        let empty = Modifiers::empty();
        assert!(empty.is_empty());
        assert_eq!(empty.count(), 0);

        let shift = Modifiers::from_bits(Modifiers::SHIFT);
        let ctrl = Modifiers::from_bits(Modifiers::CTRL);
        let alt = Modifiers::from_bits(Modifiers::ALT);
        let sup = Modifiers::from_bits(Modifiers::SUPER);

        let combined = shift | ctrl;
        assert!(combined.contains(shift));
        assert!(combined.contains(ctrl));
        assert!(!combined.contains(alt));
        assert_eq!(combined.count(), 2);
        assert_eq!(combined & ctrl, ctrl);
        assert_eq!(combined.without(shift), ctrl);

        assert!(ctrl.primary(false));
        assert!(!ctrl.primary(true));
        assert!(sup.primary(true));
        assert!(!sup.primary(false));

        let all = Modifiers::from_bits(0b1111_1111);
        assert_eq!(all.bits(), 0b1111);
    }

    #[test]
    fn text_editing_passthrough_and_shortcuts() {
        assert!(PhysicalKey::Enter.is_text_editing_passthrough());
        assert!(PhysicalKey::Escape.is_text_editing_passthrough());
        assert!(PhysicalKey::ArrowLeft.is_text_editing_passthrough());
        assert!(PhysicalKey::Delete.is_text_editing_passthrough());
        assert!(!PhysicalKey::KeyA.is_text_editing_passthrough());
        assert!(!PhysicalKey::Backspace.is_text_editing_passthrough());

        let ctrl = Modifiers::from_bits(Modifiers::CTRL);
        let sup = Modifiers::from_bits(Modifiers::SUPER);
        let alt = Modifiers::from_bits(Modifiers::ALT);

        assert!(PhysicalKey::KeyV.is_text_editing_shortcut(ctrl, false));
        assert!(!PhysicalKey::KeyV.is_text_editing_shortcut(ctrl, true));
        assert!(PhysicalKey::KeyA.is_text_editing_shortcut(sup, true));
        assert!(!PhysicalKey::KeyA.is_text_editing_shortcut(ctrl | alt, false));
        assert!(!PhysicalKey::KeyG.is_text_editing_shortcut(ctrl, false));
    }
}
