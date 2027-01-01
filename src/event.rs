//! Normalized input events, pointing-device variants, and input-source tracking.

/// Physical pointing device category reported by a platform shell.
///
/// Unlike W3C's `pointerType`, this distinguishes [`PointerKind::Trackpad`]
/// from [`PointerKind::Mouse`] so downstream scroll and gesture policies can
/// adapt cleanly without probing OS APIs.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[non_exhaustive]
pub enum PointerKind {
    /// Traditional or multi-button mouse.
    Mouse,
    /// Laptop or external multi-touch trackpad.
    Trackpad,
    /// Stylus or pen (e.g. Apple Pencil, Wacom).
    Pen,
    /// Direct finger contact on a touchscreen.
    Touch,
    /// Device kind could not be determined by the platform.
    #[default]
    Unknown,
}

impl PointerKind {
    /// True for indirect pointing devices (`Mouse` or `Trackpad`).
    pub const fn is_indirect_pointer(self) -> bool {
        matches!(self, Self::Mouse | Self::Trackpad)
    }

    /// Map this physical device kind to its high-level [`InputSource`].
    pub const fn input_source(self) -> InputSource {
        match self {
            Self::Mouse | Self::Trackpad | Self::Unknown => InputSource::Pointer,
            Self::Pen => InputSource::Pen,
            Self::Touch => InputSource::Touch,
        }
    }
}

/// Active pointing modality used by the most recent pointing event.
///
/// This drives modality-specific behaviors such as software cursors, edge
/// scrolling, and pointer lock eligibility. It intentionally does **not**
/// dictate which HUD layout or touch overlay a game displays.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum InputSource {
    /// Indirect mouse or trackpad pointer.
    Pointer,
    /// Direct or hovered stylus/pen.
    Pen,
    /// Direct finger touchscreen input.
    #[default]
    Touch,
}

impl InputSource {
    /// True when OS pointer lock is appropriate for this input modality.
    pub const fn enables_pointer_lock(self) -> bool {
        matches!(self, Self::Pointer)
    }

    /// True when screen-edge camera scrolling is appropriate.
    pub const fn enables_edge_scroll(self) -> bool {
        matches!(self, Self::Pointer)
    }

    /// True when input is direct finger touch.
    pub const fn is_direct_touch(self) -> bool {
        matches!(self, Self::Touch)
    }
}

/// Extended pointer button identity shared across native shells and Web adapters.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[non_exhaustive]
pub enum MouseButton {
    /// Primary button (typically left).
    Left,
    /// Secondary button (typically right).
    Right,
    /// Middle / wheel-click button.
    Middle,
    /// Browser/mouse back side button.
    Back,
    /// Browser/mouse forward side button.
    Forward,
    /// Additional button beyond the standard five (`index >= 5`).
    Extra(u8),
}

impl MouseButton {
    /// Decode a zero-based button index (`0 = left`, `1 = right`, `2 = middle`,
    /// `3 = back`, `4 = forward`, `n >= 5 = Extra(n)`).
    pub const fn from_index(index: u8) -> Self {
        match index {
            0 => Self::Left,
            1 => Self::Right,
            2 => Self::Middle,
            3 => Self::Back,
            4 => Self::Forward,
            n => Self::Extra(n),
        }
    }

    /// Encode this button back into a zero-based button index.
    pub const fn to_index(self) -> u8 {
        match self {
            Self::Left => 0,
            Self::Right => 1,
            Self::Middle => 2,
            Self::Back => 3,
            Self::Forward => 4,
            Self::Extra(n) => n,
        }
    }
}

/// Unit semantics of a scroll delta reported by the platform shell.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum ScrollUnit {
    /// Discrete wheel notches or lines (typical notched mouse wheel).
    #[default]
    DiscreteLines,
    /// Continuous pixel/point motion (trackpad or Magic Mouse).
    ContinuousPixels,
}

/// Lifecycle phase of a scroll gesture stream.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum ScrollPhase {
    /// A scroll gesture began.
    Started,
    /// Active scroll movement from direct user input.
    #[default]
    Changed,
    /// Direct user scroll contact ended.
    Ended,
    /// Post-release OS inertia/momentum event.
    Momentum,
    /// Gesture was cancelled by the OS.
    Cancelled,
}

/// Host-originated input event delivered by a thin platform adapter when the
/// underlying windowing crate does not expose it directly (e.g. iPadOS indirect
/// pointer, `GCMouse`, `GCKeyboard`, or custom browser bridges).
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[non_exhaustive]
pub enum HostInputEvent {
    /// Pointer moved to `(x, y)` in host points.
    CursorMoved {
        /// Horizontal coordinate in host points.
        x: f64,
        /// Vertical coordinate in host points.
        y: f64,
        /// Pointing device kind that moved.
        kind: PointerKind,
    },
    /// Pointer left the host surface.
    CursorLeft,
    /// Pointer button pressed or released.
    MouseButton {
        /// Button that transitioned.
        button: MouseButton,
        /// True on press, false on release.
        pressed: bool,
        /// Pointing device kind that emitted the button event.
        kind: PointerKind,
    },
    /// Wheel or trackpad scroll delta.
    Scroll {
        /// Horizontal delta.
        dx: f64,
        /// Vertical delta.
        dy: f64,
        /// Whether deltas are discrete lines or continuous pixels/points.
        unit: ScrollUnit,
        /// Lifecycle phase including OS momentum.
        phase: ScrollPhase,
        /// Device kind that emitted the scroll event.
        kind: PointerKind,
    },
    /// Anchored pinch magnification ratio delta.
    PinchZoom {
        /// Multiplicative scale ratio (`> 1.0` zooms in).
        ratio: f64,
        /// Anchor horizontal coordinate in host points.
        x: f64,
        /// Anchor vertical coordinate in host points.
        y: f64,
        /// Device kind that emitted the pinch.
        kind: PointerKind,
    },
    /// Updated modifier bitmask (see [`crate::Modifiers`]).
    Modifiers {
        /// Packed modifier flags byte.
        flags: u8,
    },
    /// Physical key event using USB HID Usage Page 0x07.
    Key {
        /// USB HID Keyboard/Keypad usage code.
        hid_usage: u32,
        /// True on press, false on release.
        pressed: bool,
        /// True when generated by key auto-repeat.
        repeat: bool,
    },
    /// Relative pointer motion while pointer lock is active.
    PointerDelta {
        /// Horizontal relative delta in host points.
        dx: f64,
        /// Vertical relative delta in host points.
        dy: f64,
    },
    /// OS pointer-lock state transition notification.
    PointerLockChanged {
        /// True when pointer lock is currently engaged.
        locked: bool,
    },
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pointer_kind_maps_to_input_source_and_capabilities() {
        assert!(PointerKind::Mouse.is_indirect_pointer());
        assert!(PointerKind::Trackpad.is_indirect_pointer());
        assert!(!PointerKind::Pen.is_indirect_pointer());
        assert!(!PointerKind::Touch.is_indirect_pointer());

        assert_eq!(PointerKind::Mouse.input_source(), InputSource::Pointer);
        assert_eq!(PointerKind::Trackpad.input_source(), InputSource::Pointer);
        assert_eq!(PointerKind::Unknown.input_source(), InputSource::Pointer);
        assert_eq!(PointerKind::Pen.input_source(), InputSource::Pen);
        assert_eq!(PointerKind::Touch.input_source(), InputSource::Touch);

        assert!(InputSource::Pointer.enables_pointer_lock());
        assert!(InputSource::Pointer.enables_edge_scroll());
        assert!(!InputSource::Pen.enables_pointer_lock());
        assert!(!InputSource::Pen.enables_edge_scroll());
        assert!(!InputSource::Touch.enables_pointer_lock());
        assert!(InputSource::Touch.is_direct_touch());
        assert!(!InputSource::Pen.is_direct_touch());
    }

    #[test]
    fn mouse_button_index_round_trips() {
        for idx in 0..=10 {
            let btn = MouseButton::from_index(idx);
            assert_eq!(btn.to_index(), idx);
        }
        assert_eq!(MouseButton::from_index(0), MouseButton::Left);
        assert_eq!(MouseButton::from_index(1), MouseButton::Right);
        assert_eq!(MouseButton::from_index(2), MouseButton::Middle);
        assert_eq!(MouseButton::from_index(3), MouseButton::Back);
        assert_eq!(MouseButton::from_index(4), MouseButton::Forward);
        assert_eq!(MouseButton::from_index(7), MouseButton::Extra(7));
    }
}
