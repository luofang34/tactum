//! Integration tests modeling a tactical console app (such as `sokoly-app`):
//! physical keys across keyboard layouts, non-repeating consequential actions,
//! hold-to-confirm anti-stuck release, mouse side buttons, and stylus precision.

use tactum::{
    CanvasTouch, Chord, InputRouter, KeyDispatch, KeyMap, Modifiers, MouseButton, PhysicalKey,
    PointerKind, RouterConfig, TouchAction, TouchConfig, TouchPhase, TouchZone, Trigger,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ConsoleCmd {
    AssignGroup(u8),
    RecallGroup(u8),
    SelectAll,
    HoldToConfirm,
    StepNext,
    StepPrev,
    CancelTool,
    ReturnToBase,
    MouseBack,
    MouseForward,
}

#[test]
fn tactical_console_keyboard_mouse_pen_and_focus_loss() {
    let ctrl = Modifiers::from_bits(Modifiers::CTRL);
    let sup = Modifiers::from_bits(Modifiers::SUPER);

    let mut map = KeyMap::new();
    map.bind(Chord::key(PhysicalKey::Digit1), ConsoleCmd::RecallGroup(1));
    map.bind(
        Chord::key_with(PhysicalKey::Digit1, ctrl),
        ConsoleCmd::AssignGroup(1),
    );
    map.bind(
        Chord::key_with(PhysicalKey::Digit1, sup),
        ConsoleCmd::AssignGroup(1),
    );
    map.bind(
        Chord::key_with(PhysicalKey::KeyA, ctrl),
        ConsoleCmd::SelectAll,
    );
    map.bind(Chord::key(PhysicalKey::KeyT), ConsoleCmd::HoldToConfirm);
    map.bind(Chord::key(PhysicalKey::KeyR), ConsoleCmd::ReturnToBase);
    map.bind(Chord::key(PhysicalKey::Escape), ConsoleCmd::CancelTool);
    map.bind_repeatable(Chord::key(PhysicalKey::KeyJ), ConsoleCmd::StepNext);
    map.bind_repeatable(Chord::key(PhysicalKey::KeyK), ConsoleCmd::StepPrev);
    map.bind(Chord::mouse(MouseButton::Back), ConsoleCmd::MouseBack);
    map.bind(Chord::mouse(MouseButton::Forward), ConsoleCmd::MouseForward);

    let mut router = InputRouter::new(RouterConfig {
        double_tap_ms: 0,
        apple_platform: true,
    });

    // Consequential command (R = ReturnToBase) ignores OS auto-repeat.
    assert_eq!(
        router.on_trigger(
            Trigger::Key(PhysicalKey::KeyR),
            true,
            false,
            10,
            false,
            &map
        ),
        KeyDispatch::Pressed {
            command: ConsoleCmd::ReturnToBase,
            repeat: false,
            double_tap: false,
        }
    );
    assert_eq!(
        router.on_trigger(Trigger::Key(PhysicalKey::KeyR), true, true, 20, false, &map),
        KeyDispatch::Unbound
    );

    // Selection stepping (J/K) allows auto-repeat.
    assert_eq!(
        router.on_trigger(Trigger::Key(PhysicalKey::KeyJ), true, true, 30, false, &map),
        KeyDispatch::Pressed {
            command: ConsoleCmd::StepNext,
            repeat: true,
            double_tap: false,
        }
    );

    // Hold-to-confirm (T) releases cleanly even if Ctrl is held when lifting T.
    assert_eq!(
        router.on_trigger(
            Trigger::Key(PhysicalKey::KeyT),
            true,
            false,
            100,
            false,
            &map
        ),
        KeyDispatch::Pressed {
            command: ConsoleCmd::HoldToConfirm,
            repeat: false,
            double_tap: false,
        }
    );
    router.set_modifiers(ctrl);
    assert_eq!(
        router.on_trigger(
            Trigger::Key(PhysicalKey::KeyT),
            false,
            false,
            250,
            false,
            &map
        ),
        KeyDispatch::Released {
            command: ConsoleCmd::HoldToConfirm,
        }
    );

    // Side mouse buttons map cleanly through the same KeyMap.
    router.set_modifiers(Modifiers::empty());
    router.on_pointer_kind(PointerKind::Mouse);
    assert_eq!(
        router.on_trigger(
            Trigger::Mouse(MouseButton::Back),
            true,
            false,
            300,
            false,
            &map
        ),
        KeyDispatch::Pressed {
            command: ConsoleCmd::MouseBack,
            repeat: false,
            double_tap: false,
        }
    );
    assert_eq!(
        router.on_trigger(
            Trigger::Mouse(MouseButton::Forward),
            true,
            false,
            310,
            false,
            &map
        ),
        KeyDispatch::Pressed {
            command: ConsoleCmd::MouseForward,
            repeat: false,
            double_tap: false,
        }
    );

    // IME text input passes Cmd+V through on Apple platforms and blocks game hotkeys.
    router.set_modifiers(sup);
    assert_eq!(
        router.on_trigger(
            Trigger::Key(PhysicalKey::KeyV),
            true,
            false,
            320,
            true,
            &map
        ),
        KeyDispatch::TextPassthrough
    );
    router.set_modifiers(Modifiers::empty());
    assert_eq!(
        router.on_trigger(
            Trigger::Key(PhysicalKey::KeyR),
            true,
            false,
            330,
            true,
            &map
        ),
        KeyDispatch::Unbound
    );

    // Stylus / Apple Pencil uses Pen InputSource (no edge scroll) and tight drag slop.
    router.on_pointer_kind(PointerKind::Pen);
    assert!(!router.input_source().enables_edge_scroll());
    assert!(!router.input_source().enables_pointer_lock());
    let mut pen_canvas = CanvasTouch::new(TouchConfig::pen());
    let map_xy = |x: f64, y: f64| Some((x as i32, y as i32));
    assert!(
        pen_canvas
            .handle(
                1,
                TouchPhase::Started,
                (200.0, 200.0),
                0,
                map_xy,
                |_, _| TouchZone::Canvas,
                |_, _| false,
            )
            .is_empty()
    );
    assert_eq!(
        pen_canvas.handle(
            1,
            TouchPhase::Moved,
            (204.0, 200.0),
            8,
            map_xy,
            |_, _| TouchZone::Canvas,
            |_, _| false,
        ),
        vec![
            TouchAction::Start { lx: 200, ly: 200 },
            TouchAction::Move { lx: 204, ly: 200 },
        ]
    );

    // App focus loss releases every held command.
    let released = router.release_all();
    assert!(released.contains(&ConsoleCmd::ReturnToBase));
    assert!(released.contains(&ConsoleCmd::StepNext));
    assert!(released.contains(&ConsoleCmd::MouseBack));
    assert!(released.contains(&ConsoleCmd::MouseForward));
    assert!(router.held_commands().next().is_none());
}
