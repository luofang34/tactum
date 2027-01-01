//! Generic, game-agnostic chord mapping and held-key routing.

use crate::event::{InputSource, MouseButton, PointerKind};
use crate::key::{Modifiers, PhysicalKey};

/// A physical keyboard key or mouse button that can trigger a [`Chord`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Trigger {
    /// Physical keyboard key.
    Key(PhysicalKey),
    /// Mouse or pointing-device button.
    Mouse(MouseButton),
}

/// A trigger combined with required modifier flags.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Chord {
    /// Primary key or mouse button.
    pub trigger: Trigger,
    /// Modifier flags associated with this chord.
    pub modifiers: Modifiers,
}

impl Chord {
    /// Unmodified keyboard key chord.
    pub const fn key(key: PhysicalKey) -> Self {
        Self {
            trigger: Trigger::Key(key),
            modifiers: Modifiers::empty(),
        }
    }

    /// Keyboard key chord with explicit modifiers.
    pub const fn key_with(key: PhysicalKey, modifiers: Modifiers) -> Self {
        Self {
            trigger: Trigger::Key(key),
            modifiers,
        }
    }

    /// Unmodified mouse button chord.
    pub const fn mouse(button: MouseButton) -> Self {
        Self {
            trigger: Trigger::Mouse(button),
            modifiers: Modifiers::empty(),
        }
    }

    /// Mouse button chord with explicit modifiers.
    pub const fn mouse_with(button: MouseButton, modifiers: Modifiers) -> Self {
        Self {
            trigger: Trigger::Mouse(button),
            modifiers,
        }
    }
}

/// A single binding entry stored in a [`KeyMap`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Binding<Cmd> {
    /// Trigger and modifiers that match this binding.
    pub chord: Chord,
    /// Caller-defined command emitted when the chord activates.
    pub command: Cmd,
    /// Whether OS auto-repeat events re-emit [`KeyDispatch::Pressed`].
    pub allow_repeat: bool,
    /// When true, active modifiers must equal `chord.modifiers` exactly.
    /// When false, `chord.modifiers` only needs to be a subset of active modifiers.
    pub exact_modifiers: bool,
}

/// Ordered binding registry mapping [`Chord`]s to caller-defined commands.
///
/// Resolution precedence:
/// 1. Exact modifier matches always beat subset (`exact_modifiers = false`) matches.
/// 2. Among subset matches, the binding with the most required modifier bits wins.
/// 3. On ties, the most recently registered binding wins so user overrides take
///    precedence over defaults.
#[derive(Clone, Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct KeyMap<Cmd> {
    bindings: Vec<Binding<Cmd>>,
}

impl<Cmd> Default for KeyMap<Cmd> {
    fn default() -> Self {
        Self::new()
    }
}

impl<Cmd> KeyMap<Cmd> {
    /// Create an empty keymap.
    pub const fn new() -> Self {
        Self {
            bindings: Vec::new(),
        }
    }

    /// Register a binding requiring an exact modifier match, without auto-repeat.
    pub fn bind(&mut self, chord: Chord, command: Cmd) -> &mut Self {
        self.push(Binding {
            chord,
            command,
            allow_repeat: false,
            exact_modifiers: true,
        })
    }

    /// Register a binding requiring an exact modifier match, allowing auto-repeat.
    pub fn bind_repeatable(&mut self, chord: Chord, command: Cmd) -> &mut Self {
        self.push(Binding {
            chord,
            command,
            allow_repeat: true,
            exact_modifiers: true,
        })
    }

    /// Register a binding whose modifiers only need to be a subset of held modifiers.
    pub fn bind_subset(&mut self, chord: Chord, command: Cmd) -> &mut Self {
        self.push(Binding {
            chord,
            command,
            allow_repeat: false,
            exact_modifiers: false,
        })
    }

    /// Append a custom [`Binding`] directly.
    pub fn push(&mut self, binding: Binding<Cmd>) -> &mut Self {
        self.bindings.push(binding);
        self
    }

    /// Remove all bindings registered for `chord`.
    pub fn unbind_chord(&mut self, chord: Chord) -> &mut Self {
        self.bindings.retain(|b| b.chord != chord);
        self
    }

    /// Remove all bindings targeting `command`.
    pub fn unbind_command(&mut self, command: &Cmd) -> &mut Self
    where
        Cmd: PartialEq,
    {
        self.bindings.retain(|b| &b.command != command);
        self
    }

    /// Remove all bindings.
    pub fn clear(&mut self) {
        self.bindings.clear();
    }

    /// Borrow all registered bindings in insertion order.
    pub fn bindings(&self) -> &[Binding<Cmd>] {
        &self.bindings
    }

    /// Resolve the highest-precedence binding matching `trigger` and `modifiers`.
    pub fn resolve(&self, trigger: Trigger, modifiers: Modifiers) -> Option<&Binding<Cmd>> {
        let mut best_exact: Option<&Binding<Cmd>> = None;
        let mut best_subset: Option<&Binding<Cmd>> = None;

        for binding in self.bindings.iter().rev() {
            if binding.chord.trigger != trigger {
                continue;
            }
            if binding.exact_modifiers {
                if binding.chord.modifiers == modifiers && best_exact.is_none() {
                    best_exact = Some(binding);
                    break;
                }
            } else if modifiers.contains(binding.chord.modifiers) {
                let replace = match best_subset {
                    None => true,
                    Some(prev) => binding.chord.modifiers.count() > prev.chord.modifiers.count(),
                };
                if replace {
                    best_subset = Some(binding);
                }
            }
        }

        best_exact.or(best_subset)
    }
}

/// Configuration for [`InputRouter`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct RouterConfig {
    /// Maximum interval in milliseconds between two presses of the same command
    /// to emit `double_tap = true`. Set to `0` to disable double-tap detection.
    pub double_tap_ms: u64,
    /// True on Apple platforms where `Super/Cmd` is the primary text-editing
    /// shortcut modifier instead of `Ctrl`.
    pub apple_platform: bool,
}

impl Default for RouterConfig {
    fn default() -> Self {
        Self {
            double_tap_ms: 300,
            apple_platform: false,
        }
    }
}

/// Outcome emitted by [`InputRouter::on_trigger`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyDispatch<Cmd> {
    /// A bound command was pressed (or auto-repeated when `allow_repeat = true`).
    Pressed {
        /// Matched command.
        command: Cmd,
        /// True when triggered by OS key auto-repeat.
        repeat: bool,
        /// True when pressed again within [`RouterConfig::double_tap_ms`].
        double_tap: bool,
    },
    /// A previously held command was released.
    Released {
        /// Original command started when the trigger was pressed.
        command: Cmd,
    },
    /// While `text_editing` is active, a navigation or editing shortcut should
    /// bypass game hotkeys and reach the text field directly.
    TextPassthrough,
    /// No action should be taken for this trigger event.
    Unbound,
}

/// Stateful coordinator sharing [`Modifiers`], [`InputSource`], anti-stuck
/// held-command tracking, double-tap timing, and IME text-entry gating.
#[derive(Clone, Debug)]
pub struct InputRouter<Cmd> {
    config: RouterConfig,
    modifiers: Modifiers,
    input_source: InputSource,
    held: Vec<(Trigger, Cmd)>,
    last_tap: Option<(Cmd, u64)>,
}

impl<Cmd: Copy + Eq> InputRouter<Cmd> {
    /// Create a new router with the given configuration.
    pub const fn new(config: RouterConfig) -> Self {
        Self {
            config,
            modifiers: Modifiers::empty(),
            input_source: InputSource::Touch,
            held: Vec::new(),
            last_tap: None,
        }
    }

    /// Borrow the router configuration.
    pub const fn config(&self) -> &RouterConfig {
        &self.config
    }

    /// Mutably borrow the router configuration.
    pub const fn config_mut(&mut self) -> &mut RouterConfig {
        &mut self.config
    }

    /// Currently active keyboard modifiers shared across keys, pointers, and touch.
    pub const fn modifiers(&self) -> Modifiers {
        self.modifiers
    }

    /// Update the active modifier flags.
    pub fn set_modifiers(&mut self, modifiers: Modifiers) {
        self.modifiers = modifiers;
    }

    /// Current pointing input modality.
    pub const fn input_source(&self) -> InputSource {
        self.input_source
    }

    /// Explicitly override the current pointing input modality.
    pub fn set_input_source(&mut self, input_source: InputSource) {
        self.input_source = input_source;
    }

    /// Update [`InputSource`] from a pointing event's [`PointerKind`].
    pub fn on_pointer_kind(&mut self, kind: PointerKind) {
        self.input_source = kind.input_source();
    }

    /// Process a physical key or mouse-button press/release against `map`.
    ///
    /// Pure keyboard events never alter [`InputSource`], so pressing a hotkey
    /// while playing on touch never enables stray edge scrolling.
    ///
    /// Releasing a trigger resolves against the originally held command instead
    /// of re-matching current modifiers, preventing stuck keys when a modifier
    /// is lifted before the primary key or when a text box opens mid-hold.
    pub fn on_trigger(
        &mut self,
        trigger: Trigger,
        pressed: bool,
        repeat: bool,
        now_ms: u64,
        text_editing: bool,
        map: &KeyMap<Cmd>,
    ) -> KeyDispatch<Cmd> {
        if !pressed {
            if let Some(idx) = self.held.iter().position(|(t, _)| *t == trigger) {
                let (_, command) = self.held.swap_remove(idx);
                return KeyDispatch::Released { command };
            }
            return KeyDispatch::Unbound;
        }

        if text_editing {
            if let Trigger::Key(key) = trigger {
                if key.is_text_editing_passthrough()
                    || key.is_text_editing_shortcut(self.modifiers, self.config.apple_platform)
                {
                    return KeyDispatch::TextPassthrough;
                }
            }
            return KeyDispatch::Unbound;
        }

        let Some(binding) = map.resolve(trigger, self.modifiers) else {
            return KeyDispatch::Unbound;
        };
        if repeat && !binding.allow_repeat {
            return KeyDispatch::Unbound;
        }

        let command = binding.command;
        let double_tap = if !repeat && self.config.double_tap_ms > 0 {
            match self.last_tap {
                Some((prev_cmd, prev_ms))
                    if prev_cmd == command
                        && now_ms.saturating_sub(prev_ms) <= self.config.double_tap_ms =>
                {
                    self.last_tap = None;
                    true
                }
                _ => {
                    self.last_tap = Some((command, now_ms));
                    false
                }
            }
        } else {
            false
        };

        if let Some((_, existing)) = self.held.iter_mut().find(|(t, _)| *t == trigger) {
            *existing = command;
        } else {
            self.held.push((trigger, command));
        }

        KeyDispatch::Pressed {
            command,
            repeat,
            double_tap,
        }
    }

    /// True if `command` is currently held by any trigger.
    pub fn is_held(&self, command: &Cmd) -> bool {
        self.held.iter().any(|(_, c)| c == command)
    }

    /// Iterate over all currently held commands.
    pub fn held_commands(&self) -> impl Iterator<Item = &Cmd> {
        self.held.iter().map(|(_, c)| c)
    }

    /// Clear modifiers, double-tap state, and all held commands (e.g. on focus
    /// loss or app suspend), returning every command that was released.
    pub fn release_all(&mut self) -> Vec<Cmd> {
        self.modifiers = Modifiers::empty();
        self.last_tap = None;
        self.held.drain(..).map(|(_, c)| c).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    enum Cmd {
        Base,
        ExactCtrl,
        SubsetShift,
        SubsetCtrlShift,
        Repeat,
        Override,
        Hold,
        Back,
    }

    #[test]
    fn resolve_precedence_exact_then_most_specific_subset_then_latest() {
        let shift = Modifiers::from_bits(Modifiers::SHIFT);
        let ctrl = Modifiers::from_bits(Modifiers::CTRL);
        let alt = Modifiers::from_bits(Modifiers::ALT);

        let mut map = KeyMap::new();
        map.bind(Chord::key(PhysicalKey::Digit1), Cmd::Base);
        map.bind(Chord::key_with(PhysicalKey::Digit1, ctrl), Cmd::ExactCtrl);
        map.bind_subset(
            Chord::key_with(PhysicalKey::Digit1, shift),
            Cmd::SubsetShift,
        );
        map.bind_subset(
            Chord::key_with(PhysicalKey::Digit1, ctrl | shift),
            Cmd::SubsetCtrlShift,
        );

        assert_eq!(
            map.resolve(Trigger::Key(PhysicalKey::Digit1), Modifiers::empty())
                .map(|b| b.command),
            Some(Cmd::Base)
        );
        assert_eq!(
            map.resolve(Trigger::Key(PhysicalKey::Digit1), ctrl)
                .map(|b| b.command),
            Some(Cmd::ExactCtrl)
        );
        assert_eq!(
            map.resolve(Trigger::Key(PhysicalKey::Digit1), ctrl | shift | alt)
                .map(|b| b.command),
            Some(Cmd::SubsetCtrlShift)
        );
        assert_eq!(
            map.resolve(Trigger::Key(PhysicalKey::Digit1), shift | alt)
                .map(|b| b.command),
            Some(Cmd::SubsetShift)
        );

        // Later registration overrides earlier binding on tie.
        map.bind(Chord::key(PhysicalKey::Digit1), Cmd::Override);
        assert_eq!(
            map.resolve(Trigger::Key(PhysicalKey::Digit1), Modifiers::empty())
                .map(|b| b.command),
            Some(Cmd::Override)
        );

        map.unbind_command(&Cmd::Override);
        assert_eq!(
            map.resolve(Trigger::Key(PhysicalKey::Digit1), Modifiers::empty())
                .map(|b| b.command),
            Some(Cmd::Base)
        );
    }

    #[test]
    fn anti_stuck_release_double_tap_repeat_and_text_gating() {
        let ctrl = Modifiers::from_bits(Modifiers::CTRL);
        let mut map = KeyMap::new();
        map.bind(Chord::key_with(PhysicalKey::KeyT, ctrl), Cmd::Hold);
        map.bind(Chord::key(PhysicalKey::Digit1), Cmd::Base);
        map.bind_repeatable(Chord::key(PhysicalKey::KeyJ), Cmd::Repeat);
        map.bind(Chord::mouse(MouseButton::Back), Cmd::Back);

        let mut router = InputRouter::new(RouterConfig::default());
        assert_eq!(router.input_source(), InputSource::Touch);

        // Pure keyboard trigger must not switch InputSource away from Touch.
        router.set_modifiers(ctrl);
        assert_eq!(
            router.on_trigger(
                Trigger::Key(PhysicalKey::KeyT),
                true,
                false,
                10,
                false,
                &map
            ),
            KeyDispatch::Pressed {
                command: Cmd::Hold,
                repeat: false,
                double_tap: false,
            }
        );
        assert_eq!(router.input_source(), InputSource::Touch);
        assert!(router.is_held(&Cmd::Hold));

        // Release Ctrl first, then open text editing: releasing KeyT still emits Cmd::Hold.
        router.set_modifiers(Modifiers::empty());
        assert_eq!(
            router.on_trigger(
                Trigger::Key(PhysicalKey::KeyT),
                false,
                false,
                50,
                true,
                &map
            ),
            KeyDispatch::Released { command: Cmd::Hold }
        );
        assert!(!router.is_held(&Cmd::Hold));

        // Text editing gates regular hotkeys but passes through Enter and Ctrl+V.
        assert_eq!(
            router.on_trigger(
                Trigger::Key(PhysicalKey::Digit1),
                true,
                false,
                60,
                true,
                &map
            ),
            KeyDispatch::Unbound
        );
        assert_eq!(
            router.on_trigger(
                Trigger::Key(PhysicalKey::Enter),
                true,
                false,
                70,
                true,
                &map
            ),
            KeyDispatch::TextPassthrough
        );
        router.set_modifiers(ctrl);
        assert_eq!(
            router.on_trigger(Trigger::Key(PhysicalKey::KeyV), true, false, 80, true, &map),
            KeyDispatch::TextPassthrough
        );

        // Double-tap resets cleanly so a third tap does not double-fire.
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
                command: Cmd::Base,
                repeat: false,
                double_tap: false,
            }
        );
        assert_eq!(
            router.on_trigger(
                Trigger::Key(PhysicalKey::Digit1),
                true,
                false,
                250,
                false,
                &map
            ),
            KeyDispatch::Pressed {
                command: Cmd::Base,
                repeat: false,
                double_tap: true,
            }
        );
        assert_eq!(
            router.on_trigger(
                Trigger::Key(PhysicalKey::Digit1),
                true,
                false,
                350,
                false,
                &map
            ),
            KeyDispatch::Pressed {
                command: Cmd::Base,
                repeat: false,
                double_tap: false,
            }
        );

        // Repeat gating.
        assert_eq!(
            router.on_trigger(
                Trigger::Key(PhysicalKey::Digit1),
                true,
                true,
                360,
                false,
                &map
            ),
            KeyDispatch::Unbound
        );
        assert_eq!(
            router.on_trigger(
                Trigger::Key(PhysicalKey::KeyJ),
                true,
                true,
                370,
                false,
                &map
            ),
            KeyDispatch::Pressed {
                command: Cmd::Repeat,
                repeat: true,
                double_tap: false,
            }
        );

        // Mouse button chord + release_all.
        router.on_pointer_kind(PointerKind::Mouse);
        assert_eq!(router.input_source(), InputSource::Pointer);
        assert_eq!(
            router.on_trigger(
                Trigger::Mouse(MouseButton::Back),
                true,
                false,
                400,
                false,
                &map
            ),
            KeyDispatch::Pressed {
                command: Cmd::Back,
                repeat: false,
                double_tap: false,
            }
        );
        let released = router.release_all();
        assert_eq!(released.len(), 3);
        assert_eq!(router.modifiers(), Modifiers::empty());
        assert!(router.held_commands().next().is_none());
    }
}
