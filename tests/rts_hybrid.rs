//! Integration tests modeling a hybrid RTS client (such as RERA21):
//! desktop HUD + direct finger touch, external thumbstick HUD passthrough,
//! trackpad/Magic Mouse scroll normalization, pointer lock, and hotkeys.

use tactum::{
    CanvasTouch, Chord, InputRouter, InputSource, KeyDispatch, KeyMap, Modifiers, PhysicalKey,
    PointerKind, PointerLockInputs, PointerLockPolicy, RouterConfig, ScrollConfig,
    ScrollNormalizer, ScrollPhase, ScrollUnit, TouchAction, TouchConfig, TouchPhase, TouchZone,
    Trigger,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum RtsCmd {
    AssignGroup(u8),
    RecallGroup(u8),
    ForceAttackMode,
    Deploy,
    TogglePointerLock,
}

#[test]
fn hybrid_ipad_session_switches_input_source_without_hijacking_external_hud() {
    let ctrl = Modifiers::from_bits(Modifiers::CTRL);
    let sup = Modifiers::from_bits(Modifiers::SUPER);

    let mut map = KeyMap::new();
    map.bind(Chord::key(PhysicalKey::Digit1), RtsCmd::RecallGroup(1));
    map.bind(
        Chord::key_with(PhysicalKey::Digit1, ctrl),
        RtsCmd::AssignGroup(1),
    );
    map.bind(Chord::key(PhysicalKey::KeyD), RtsCmd::Deploy);
    map.bind(
        Chord::key_with(PhysicalKey::KeyG, sup),
        RtsCmd::TogglePointerLock,
    );
    map.bind_subset(
        Chord::key_with(PhysicalKey::KeyF, ctrl),
        RtsCmd::ForceAttackMode,
    );

    let mut router = InputRouter::new(RouterConfig {
        double_tap_ms: 300,
        apple_platform: true,
    });
    let mut lock = PointerLockPolicy::default();
    let lock_inputs = PointerLockInputs {
        live_input: true,
        measuring: false,
        finished: false,
        running: true,
        cursor_painted: true,
        has_pointer_pos: true,
        super_held: false,
    };

    // Trackpad activity enables pointer lock and edge scroll.
    router.on_pointer_kind(PointerKind::Trackpad);
    lock.on_pointer_kind(PointerKind::Trackpad);
    assert!(router.input_source().enables_edge_scroll());
    assert_eq!(lock.sync(lock_inputs), Some(true));

    // User toggles pointer lock off via Cmd+G.
    router.set_modifiers(sup);
    assert_eq!(
        router.on_trigger(
            Trigger::Key(PhysicalKey::KeyG),
            true,
            false,
            10,
            false,
            &map
        ),
        KeyDispatch::Pressed {
            command: RtsCmd::TogglePointerLock,
            repeat: false,
            double_tap: false,
        }
    );
    lock.toggle_user_disabled();
    assert_eq!(lock.sync(lock_inputs), Some(false));

    // Direct touch disables edge scroll & pointer lock.
    router.on_pointer_kind(PointerKind::Touch);
    lock.on_touch();
    assert!(!router.input_source().enables_edge_scroll());
    assert!(router.input_source().is_direct_touch());

    // Pressing a hotkey while touching keeps InputSource on Touch.
    router.set_modifiers(ctrl);
    assert_eq!(
        router.on_trigger(
            Trigger::Key(PhysicalKey::Digit1),
            true,
            false,
            50,
            false,
            &map
        ),
        KeyDispatch::Pressed {
            command: RtsCmd::AssignGroup(1),
            repeat: false,
            double_tap: false,
        }
    );
    assert_eq!(router.input_source(), InputSource::Touch);

    // Double-tap digit 1 centers on control group 1.
    router.set_modifiers(Modifiers::empty());
    assert_eq!(
        router.on_trigger(
            Trigger::Key(PhysicalKey::Digit1),
            true,
            false,
            100,
            false,
            &map
        ),
        KeyDispatch::Pressed {
            command: RtsCmd::RecallGroup(1),
            repeat: false,
            double_tap: false,
        }
    );
    assert_eq!(
        router.on_trigger(
            Trigger::Key(PhysicalKey::Digit1),
            true,
            false,
            260,
            false,
            &map
        ),
        KeyDispatch::Pressed {
            command: RtsCmd::RecallGroup(1),
            repeat: false,
            double_tap: true,
        }
    );

    // Custom touch config + external HUD thumbstick in Ignore zone + sidebar refresh.
    let mut touch = CanvasTouch::new(TouchConfig {
        drag_slop_px: 14,
        scroll_step_px: 56.0,
        long_press_ms: 500,
        ..TouchConfig::finger()
    });
    let id_map = |x: f64, y: f64| Some((x as i32, y as i32));
    let no_action = |_: i32, _: i32| false;

    // External thumbstick contact is ignored so CanvasTouch stays idle.
    assert!(
        touch
            .handle(
                10,
                TouchPhase::Started,
                (80.0, 800.0),
                0,
                id_map,
                |_, _| TouchZone::Ignore,
                no_action
            )
            .is_empty()
    );
    assert!(touch.is_idle());

    // Finger dragging inside VerticalScroll cancels cleanly when sidebar rebuilds.
    assert!(
        touch
            .handle(
                2,
                TouchPhase::Started,
                (1200.0, 400.0),
                0,
                id_map,
                |_, _| TouchZone::VerticalScroll,
                no_action
            )
            .is_empty()
    );
    assert!(
        touch
            .handle(
                2,
                TouchPhase::Moved,
                (1200.0, 460.0),
                16,
                id_map,
                |_, _| TouchZone::VerticalScroll,
                no_action
            )
            .contains(&TouchAction::Scroll { lines: 1.0 })
    );
    assert!(touch.cancel_if_zone(|z| z == TouchZone::VerticalScroll));
    assert!(touch.is_idle());

    // Trackpad vs Magic Mouse scroll normalization.
    let mut tp = ScrollNormalizer::new(ScrollConfig::trackpad());
    let tp_out = tp.push(
        0.0,
        12.0,
        ScrollUnit::ContinuousPixels,
        ScrollPhase::Momentum,
    );
    assert_eq!(tp_out.continuous, (0.0, 12.0));

    let mut mm = ScrollNormalizer::new(ScrollConfig::magic_mouse());
    let mm_mom = mm.push(
        0.0,
        12.0,
        ScrollUnit::ContinuousPixels,
        ScrollPhase::Momentum,
    );
    assert_eq!(mm_mom.continuous, (0.0, 0.0));
}

#[cfg(feature = "serde")]
#[test]
fn serde_round_trips_configs_and_keymap() {
    let cfg = TouchConfig::pen();
    let json = serde_json::to_string(&cfg).expect("serialize TouchConfig");
    let back: TouchConfig = serde_json::from_str(&json).expect("deserialize TouchConfig");
    assert_eq!(back, cfg);

    let scroll = ScrollConfig::magic_mouse();
    let sjson = serde_json::to_string(&scroll).expect("serialize ScrollConfig");
    let sback: ScrollConfig = serde_json::from_str(&sjson).expect("deserialize ScrollConfig");
    assert_eq!(sback, scroll);
}
