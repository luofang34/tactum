#![forbid(unsafe_code)]
#![deny(missing_debug_implementations)]
#![warn(missing_docs)]
//! Zero-dependency hybrid input router for canvas apps and games.
//!
//! `tactum` sits cleanly between thin platform event adapters (L1) and
//! game-specific control semantics (L3):
//!
//! - [`event`]: Normalized device kinds (`Mouse`, `Trackpad`, `Pen`, `Touch`),
//!   extended mouse buttons, scroll units/phases, and host input events.
//! - [`key`]: Platform-neutral US-ANSI physical keys (`PhysicalKey`), modifier
//!   bitmask (`Modifiers`), USB HID / W3C DOM mappings, and IME passthrough rules.
//! - [`keymap`]: Generic keyboard and mouse-button chord map (`KeyMap<Cmd>`)
//!   with anti-stuck held-key tracking, double-tap detection, and text-editing
//!   gating (`InputRouter<Cmd>`).
//! - [`mod@pointer`]: Letterboxed viewport clamping, pointer-lock policy, and
//!   variant-aware scroll normalization (mouse wheel, trackpad, Magic Mouse).
//! - [`touch`]: Configurable, HUD-independent multi-touch gesture router with
//!   presets for fingers and styluses/pens.
//!
//! All time-dependent logic uses caller-supplied monotonic millisecond
//! timestamps (`u64`), so behavior is deterministic across desktop, mobile,
//! `wasm32-unknown-unknown`, and unit tests.

pub mod event;
pub mod key;
pub mod keymap;
pub mod pointer;
pub mod touch;

pub use event::{HostInputEvent, InputSource, MouseButton, PointerKind, ScrollPhase, ScrollUnit};
pub use key::{Modifiers, PhysicalKey};
pub use keymap::{Binding, Chord, InputRouter, KeyDispatch, KeyMap, RouterConfig, Trigger};
pub use pointer::{
    PointerLockInputs, PointerLockPolicy, ScrollAccumulator, ScrollConfig, ScrollNormalizer,
    ScrollOutput, ViewportRect, clamp_advance, pointer_lock_available, pointer_lock_eligible,
};
pub use touch::{CanvasTouch, TouchAction, TouchConfig, TouchPhase, TouchZone};
