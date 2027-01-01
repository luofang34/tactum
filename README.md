# tactum

Zero-dependency hybrid input router for canvas apps and games: multi-touch gestures, mouse/trackpad normalization, pointer-lock policy, and physical keymaps.

- `#![forbid(unsafe_code)]`
- Zero dependencies by default (`serde` is optional)
- Works identically on desktop, iOS, Android, and `wasm32-unknown-unknown`
- Deterministic monotonic `u64` millisecond timestamps (no hidden `std::time::Instant` calls)
- Configurable thresholds, device profiles, scroll normalization, and generic `KeyMap<Cmd>` so downstream games never need to fork

## Architecture Boundary

`tactum` intentionally sits in the middle layer (**L2**) between platform event bridges and game-specific semantics:

- **L1 — Platform Shell** (`winit`, Swift/UIKit, Android, Web DOM): collects raw hardware facts (`PointerKind`, `ScrollUnit`, `ScrollPhase`, HID/DOM physical keys, OS system shortcuts) without game gesture state machines.
- **L2 — `tactum`**: normalizes hardware variants (mouse vs trackpad vs Magic Mouse vs pen vs touch), arbitrates `InputSource` without forcing HUD chrome, resolves generic keyboard + mouse-button chords with anti-stuck held-key tracking and IME passthrough, manages pointer-lock eligibility, and routes canvas multi-touch gestures.
- **L3 — Game / App Layer**: owns gameplay semantics (left-click vs right-click command style, control group actions, scroll hit-testing, cursor art, and HUD layout).

## Mouse Variants & Hotkeys

- **Hardware variants belong in `tactum`**: `PointerKind` (`Mouse`, `Trackpad`, `Pen`, `Touch`), extended `MouseButton` (`Left`, `Right`, `Middle`, `Back`, `Forward`, `Extra(u8)`), `ScrollNormalizer` (`DiscreteLines` vs `ContinuousPixels`, momentum filtering, Magic Mouse jitter deadzone, axis locking), and `TouchConfig::finger()` / `TouchConfig::pen()`.
- **Control-scheme variants belong in the game**: whether left- or right-click issues attack orders, whether wheel zooms the map or scrolls a list, or whether middle-drag pans the camera.
- **Hotkeys coordinate with pointers/touch**: `InputRouter<Cmd>` shares `Modifiers` across keyboard chords and pointer/touch actions, keeps `InputSource` unchanged on pure keyboard presses, tracks held commands by `Trigger` so releasing a modifier first never leaves stuck keys, supports double-tap detection via monotonic milliseconds, and gates game hotkeys during IME text entry while passing through navigation and copy/paste shortcuts.

## Quick Start

```rust
use tactum::{
    CanvasTouch, Chord, InputRouter, KeyDispatch, KeyMap, Modifiers, MouseButton,
    PhysicalKey, PointerKind, RouterConfig, ScrollConfig, ScrollNormalizer, ScrollPhase,
    ScrollUnit, TouchPhase, TouchZone, Trigger,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Cmd {
    RecallGroup(u8),
    AssignGroup(u8),
    StepBack,
}

let mut map = KeyMap::new();
map.bind(Chord::key(PhysicalKey::Digit1), Cmd::RecallGroup(1));
map.bind(
    Chord::key_with(PhysicalKey::Digit1, Modifiers::from_bits(Modifiers::CTRL)),
    Cmd::AssignGroup(1),
);
map.bind(Chord::mouse(MouseButton::Back), Cmd::StepBack);

let mut router = InputRouter::new(RouterConfig::default());
router.set_modifiers(Modifiers::from_bits(Modifiers::CTRL));
assert_eq!(
    router.on_trigger(Trigger::Key(PhysicalKey::Digit1), true, false, 100, false, &map),
    KeyDispatch::Pressed {
        command: Cmd::AssignGroup(1),
        repeat: false,
        double_tap: false,
    }
);

// Normalizing Magic Mouse scroll events
let mut scroll = ScrollNormalizer::new(ScrollConfig::magic_mouse());
let _out = scroll.push(0.5, 1.0, ScrollUnit::ContinuousPixels, ScrollPhase::Changed);

// Touch gesture routing with configurable thresholds and external HUD passthrough
let mut touch = CanvasTouch::default();
let _actions = touch.handle(
    1,
    TouchPhase::Started,
    (120.0, 240.0),
    0,
    |x, y| Some((x as i32, y as i32)),
    |_lx, _ly| TouchZone::Canvas,
    |_lx, _ly| false,
);
let _ = PointerKind::Trackpad;
```

## Feature Flags

- `default = []`: zero dependencies.
- `serde`: derives `serde::Serialize` and `serde::Deserialize` on configuration and vocabulary types.

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE))
- MIT License ([LICENSE-MIT](LICENSE-MIT))

at your option.
