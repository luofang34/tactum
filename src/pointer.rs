//! Relative pointer clamping, pointer-lock policy, and variant-aware scroll normalization.

use crate::event::{PointerKind, ScrollPhase, ScrollUnit};

/// Letterboxed content rectangle inside a physical host surface.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct ViewportRect {
    /// Left edge in physical pixels.
    pub x: u32,
    /// Top edge in physical pixels.
    pub y: u32,
    /// Width in physical pixels.
    pub width: u32,
    /// Height in physical pixels.
    pub height: u32,
}

/// True when the session can accept pointer lock if a software cursor exists.
pub const fn pointer_lock_available(running: bool, has_cursor: bool) -> bool {
    running && has_cursor
}

/// True when a native surface can acquire pointer lock right now.
pub const fn pointer_lock_eligible(running: bool, painted: bool, has_position: bool) -> bool {
    pointer_lock_available(running, painted) && has_position
}

/// Advance a virtual cursor in physical surface coordinates using a delta in
/// host points, discarding overshoot past the letterboxed canvas bounds so
/// reversing direction leaves the edge immediately.
pub fn clamp_advance(
    rect: ViewportRect,
    canvas: (u32, u32),
    scale: f64,
    at: (f64, f64),
    delta: (f64, f64),
) -> Option<(f64, f64)> {
    if rect.width == 0
        || rect.height == 0
        || canvas.0 == 0
        || canvas.1 == 0
        || !scale.is_finite()
        || scale <= 0.0
    {
        return None;
    }
    let axis = |origin: u32, length: u32, pixels: u32, p: f64, d: f64| {
        let pos = d.mul_add(scale, p);
        let min = f64::from(origin);
        let max = min + f64::from(length) * (1.0 - 0.5 / f64::from(pixels));
        pos.is_finite().then(|| pos.clamp(min, max))
    };
    Some((
        axis(rect.x, rect.width, canvas.0, at.0, delta.0)?,
        axis(rect.y, rect.height, canvas.1, at.1, delta.1)?,
    ))
}

/// Snapshot of runtime conditions driving [`PointerLockPolicy`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct PointerLockInputs {
    /// True when the surface accepts live gameplay input.
    pub live_input: bool,
    /// True while measuring/calibrating layout or window bounds.
    pub measuring: bool,
    /// True after a match/session has ended.
    pub finished: bool,
    /// True while gameplay simulation is running.
    pub running: bool,
    /// True when the app renders a software cursor.
    pub cursor_painted: bool,
    /// True when a valid cursor position is known.
    pub has_pointer_pos: bool,
    /// True while Super/Command is held (temporarily releases lock for OS shortcuts).
    pub super_held: bool,
}

/// Shared pointer-lock state machine across platforms with OS pointer lock.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PointerLockPolicy {
    pointer_active: bool,
    requested: bool,
    locked: bool,
    disabled_by_user: bool,
}

impl PointerLockPolicy {
    /// True when an indirect pointer is currently active inside the surface.
    pub const fn pointer_active(self) -> bool {
        self.pointer_active
    }

    /// True when this policy currently desires OS pointer lock.
    pub const fn requested(self) -> bool {
        self.requested
    }

    /// True when the host reported OS pointer lock is engaged.
    pub const fn locked(self) -> bool {
        self.locked
    }

    /// True when the user manually toggled pointer lock off.
    pub const fn disabled_by_user(self) -> bool {
        self.disabled_by_user
    }

    /// Record activity from an indirect pointer device (mouse or trackpad).
    pub fn on_pointer_activity(&mut self) {
        self.pointer_active = true;
    }

    /// Update activity based on the physical pointing device kind.
    ///
    /// Indirect pointers (`Mouse`, `Trackpad`, `Unknown`) activate pointer lock
    /// eligibility; direct modalities (`Pen`, `Touch`) deactivate it.
    pub fn on_pointer_kind(&mut self, kind: PointerKind) {
        self.pointer_active = kind.input_source().enables_pointer_lock();
    }

    /// Record that the pointer left the surface.
    pub fn on_pointer_left(&mut self) {
        self.pointer_active = false;
    }

    /// Record direct touch contact, suspending pointer-lock requests.
    pub fn on_touch(&mut self) {
        self.pointer_active = false;
    }

    /// Record OS pointer-lock confirmation or release.
    pub fn on_lock_changed(&mut self, locked: bool) {
        self.locked = locked;
    }

    /// Explicitly enable or disable user opt-out of pointer lock.
    pub fn set_user_disabled(&mut self, disabled: bool) {
        self.disabled_by_user = disabled;
    }

    /// Toggle user opt-out of pointer lock.
    pub fn toggle_user_disabled(&mut self) {
        self.disabled_by_user = !self.disabled_by_user;
    }

    /// Reset all runtime and user-toggle state.
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    /// Evaluate whether OS pointer lock should be requested.
    ///
    /// Returns `Some(want)` only when the desired lock request changed.
    pub fn sync(&mut self, inputs: PointerLockInputs) -> Option<bool> {
        let want = inputs.live_input
            && !inputs.measuring
            && !inputs.finished
            && self.pointer_active
            && pointer_lock_eligible(
                inputs.running,
                inputs.cursor_painted,
                inputs.has_pointer_pos,
            )
            && !inputs.super_held
            && !self.disabled_by_user;
        if want == self.requested {
            None
        } else {
            self.requested = want;
            Some(want)
        }
    }
}

/// Converts high-frequency continuous scroll deltas (in points/pixels) into
/// discrete scroll steps while resetting accumulated travel on reversal.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ScrollAccumulator {
    step_pt: f64,
    accum: f64,
}

impl Default for ScrollAccumulator {
    fn default() -> Self {
        Self::new(24.0)
    }
}

impl ScrollAccumulator {
    /// Create a new accumulator emitting one step per `step_pt` travel.
    pub const fn new(step_pt: f64) -> Self {
        Self {
            step_pt,
            accum: 0.0,
        }
    }

    /// Configured travel per discrete step.
    pub const fn step_pt(&self) -> f64 {
        self.step_pt
    }

    /// Update travel per discrete step.
    pub fn set_step_pt(&mut self, step_pt: f64) {
        self.step_pt = step_pt;
    }

    /// Clear any accumulated residual travel.
    pub fn reset(&mut self) {
        self.accum = 0.0;
    }

    /// Push a delta and return the number of whole discrete steps completed.
    pub fn push(&mut self, delta_pt: f64) -> f32 {
        if !delta_pt.is_finite()
            || delta_pt == 0.0
            || !self.step_pt.is_finite()
            || self.step_pt <= 0.0
        {
            return 0.0;
        }
        if self.accum != 0.0 && self.accum.signum() != delta_pt.signum() {
            self.accum = 0.0;
        }
        self.accum += delta_pt;
        let steps = (self.accum / self.step_pt).trunc();
        if steps != 0.0 {
            self.accum -= steps * self.step_pt;
        }
        steps as f32
    }
}

/// Hardware-variant scroll normalization parameters.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct ScrollConfig {
    /// Continuous pixel/point travel required per discrete scroll step.
    pub step_px: f64,
    /// Pixels/points equivalent to one discrete wheel line.
    pub line_px: f64,
    /// Ignore post-release OS momentum/inertia scroll events.
    pub ignore_momentum: bool,
    /// Ignore continuous micro-deltas whose magnitude is strictly below this threshold.
    pub jitter_deadzone_px: f64,
    /// Optional dominant-axis lock ratio for continuous scroll (e.g. `Some(2.0)`
    /// zeros minor-axis drift when the major axis is more than 2x larger).
    pub axis_lock_ratio: Option<f64>,
    /// Invert horizontal scroll direction.
    pub invert_x: bool,
    /// Invert vertical scroll direction.
    pub invert_y: bool,
}

impl Default for ScrollConfig {
    fn default() -> Self {
        Self {
            step_px: 24.0,
            line_px: 24.0,
            ignore_momentum: false,
            jitter_deadzone_px: 0.0,
            axis_lock_ratio: None,
            invert_x: false,
            invert_y: false,
        }
    }
}

impl ScrollConfig {
    /// Preset tuned for laptop and standalone multi-touch trackpads.
    pub const fn trackpad() -> Self {
        Self {
            step_px: 24.0,
            line_px: 24.0,
            ignore_momentum: false,
            jitter_deadzone_px: 0.0,
            axis_lock_ratio: None,
            invert_x: false,
            invert_y: false,
        }
    }

    /// Preset tuned for Apple Magic Mouse (filters momentum tails, click-time
    /// micro-slips, and accidental diagonal drift).
    pub const fn magic_mouse() -> Self {
        Self {
            step_px: 24.0,
            line_px: 24.0,
            ignore_momentum: true,
            jitter_deadzone_px: 1.5,
            axis_lock_ratio: Some(2.0),
            invert_x: false,
            invert_y: false,
        }
    }
}

/// Dual-representation scroll result emitted by [`ScrollNormalizer::push`].
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ScrollOutput {
    /// Whole discrete scroll steps `(dx, dy)` suitable for lists or zoom ticks.
    pub discrete: (f32, f32),
    /// Continuous scroll deltas `(dx, dy)` in pixels/points suitable for smooth panning.
    pub continuous: (f64, f64),
}

/// Stateful 2D scroll normalizer unifying notched mice, trackpads, and Magic Mouse.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ScrollNormalizer {
    config: ScrollConfig,
    accum_x: ScrollAccumulator,
    accum_y: ScrollAccumulator,
}

impl Default for ScrollNormalizer {
    fn default() -> Self {
        Self::new(ScrollConfig::default())
    }
}

impl ScrollNormalizer {
    /// Create a new normalizer using `config`.
    pub const fn new(config: ScrollConfig) -> Self {
        Self {
            config,
            accum_x: ScrollAccumulator::new(config.step_px),
            accum_y: ScrollAccumulator::new(config.step_px),
        }
    }

    /// Borrow the active scroll configuration.
    pub const fn config(&self) -> &ScrollConfig {
        &self.config
    }

    /// Update configuration and sync accumulator step sizes.
    pub fn set_config(&mut self, config: ScrollConfig) {
        self.config = config;
        self.accum_x.set_step_pt(config.step_px);
        self.accum_y.set_step_pt(config.step_px);
    }

    /// Clear residual sub-step scroll accumulation on both axes.
    pub fn reset(&mut self) {
        self.accum_x.reset();
        self.accum_y.reset();
    }

    /// Normalize a single scroll event into both discrete steps and continuous deltas.
    pub fn push(&mut self, dx: f64, dy: f64, unit: ScrollUnit, phase: ScrollPhase) -> ScrollOutput {
        if phase == ScrollPhase::Cancelled {
            self.reset();
            return ScrollOutput::default();
        }
        if self.config.ignore_momentum && phase == ScrollPhase::Momentum {
            return ScrollOutput::default();
        }

        let mut x = if dx.is_finite() { dx } else { 0.0 };
        let mut y = if dy.is_finite() { dy } else { 0.0 };
        if self.config.invert_x {
            x = -x;
        }
        if self.config.invert_y {
            y = -y;
        }

        let out = match unit {
            ScrollUnit::DiscreteLines => {
                let scale = if self.config.line_px.is_finite() && self.config.line_px > 0.0 {
                    self.config.line_px
                } else {
                    0.0
                };
                ScrollOutput {
                    discrete: (x as f32, y as f32),
                    continuous: (x * scale, y * scale),
                }
            }
            ScrollUnit::ContinuousPixels => {
                if self.config.jitter_deadzone_px.is_finite()
                    && self.config.jitter_deadzone_px > 0.0
                {
                    if x.abs() < self.config.jitter_deadzone_px {
                        x = 0.0;
                    }
                    if y.abs() < self.config.jitter_deadzone_px {
                        y = 0.0;
                    }
                }
                if let Some(ratio) = self.config.axis_lock_ratio {
                    if ratio.is_finite() && ratio > 0.0 {
                        if x.abs() > y.abs() * ratio {
                            y = 0.0;
                        } else if y.abs() > x.abs() * ratio {
                            x = 0.0;
                        }
                    }
                }
                ScrollOutput {
                    discrete: (self.accum_x.push(x), self.accum_y.push(y)),
                    continuous: (x, y),
                }
            }
        };

        if phase == ScrollPhase::Ended {
            self.reset();
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clamp_advance_discards_overshoot_and_rejects_invalid_inputs() {
        let rect = ViewportRect {
            x: 160,
            y: 0,
            width: 1600,
            height: 900,
        };
        let pushed = clamp_advance(rect, (1280, 960), 1.0, (800.0, 450.0), (5000.0, 5000.0))
            .expect("valid advance");
        assert!(pushed.0 > 1759.0 && pushed.0 < 1760.0);
        assert!(pushed.1 > 899.0 && pushed.1 < 900.0);

        let back =
            clamp_advance(rect, (1280, 960), 1.0, pushed, (-1.0, -2.0)).expect("reverse from edge");
        assert!((back.0 - (pushed.0 - 1.0)).abs() < 1e-9);
        assert!((back.1 - (pushed.1 - 2.0)).abs() < 1e-9);

        assert_eq!(
            clamp_advance(rect, (1280, 960), 0.0, (0.0, 0.0), (1.0, 1.0)),
            None
        );
        assert_eq!(
            clamp_advance(rect, (1280, 960), 1.0, (0.0, 0.0), (f64::NAN, 0.0)),
            None
        );
    }

    #[test]
    fn pointer_lock_policy_transitions_and_device_kinds() {
        let base = PointerLockInputs {
            live_input: true,
            measuring: false,
            finished: false,
            running: true,
            cursor_painted: true,
            has_pointer_pos: true,
            super_held: false,
        };
        let mut policy = PointerLockPolicy::default();
        assert_eq!(policy.sync(base), None);

        policy.on_pointer_kind(PointerKind::Trackpad);
        assert_eq!(policy.sync(base), Some(true));
        assert_eq!(policy.sync(base), None);

        policy.on_lock_changed(true);
        assert!(policy.locked());

        policy.toggle_user_disabled();
        assert_eq!(policy.sync(base), Some(false));
        policy.set_user_disabled(false);
        assert_eq!(policy.sync(base), Some(true));

        let with_super = PointerLockInputs {
            super_held: true,
            ..base
        };
        assert_eq!(policy.sync(with_super), Some(false));
        assert_eq!(policy.sync(base), Some(true));

        policy.on_pointer_kind(PointerKind::Pen);
        assert_eq!(policy.sync(base), Some(false));
    }

    #[test]
    fn scroll_accumulator_steps_and_resets_on_reversal() {
        let mut scroll = ScrollAccumulator::default();
        assert_eq!(scroll.push(10.0), 0.0);
        assert_eq!(scroll.push(16.0), 1.0);
        assert_eq!(scroll.push(-24.0), -1.0);
        assert_eq!(scroll.push(f64::NAN), 0.0);
        scroll.reset();
        assert_eq!(scroll.push(23.0), 0.0);
        assert_eq!(scroll.push(1.0), 1.0);
    }

    #[test]
    fn scroll_normalizer_handles_magic_mouse_and_discrete_lines() {
        let mut norm = ScrollNormalizer::new(ScrollConfig::magic_mouse());

        // Micro-jitter below deadzone is dropped.
        assert_eq!(
            norm.push(
                1.0,
                -1.2,
                ScrollUnit::ContinuousPixels,
                ScrollPhase::Changed
            ),
            ScrollOutput::default()
        );

        // Dominant-axis lock removes minor horizontal drift.
        let locked = norm.push(
            2.0,
            10.0,
            ScrollUnit::ContinuousPixels,
            ScrollPhase::Changed,
        );
        assert_eq!(locked.continuous, (0.0, 10.0));
        assert_eq!(locked.discrete, (0.0, 0.0));

        // Momentum is ignored on Magic Mouse preset.
        assert_eq!(
            norm.push(
                0.0,
                30.0,
                ScrollUnit::ContinuousPixels,
                ScrollPhase::Momentum
            ),
            ScrollOutput::default()
        );

        // Crossing step_px emits discrete tick; Ended resets residual accumulator.
        let stepped = norm.push(0.0, 16.0, ScrollUnit::ContinuousPixels, ScrollPhase::Ended);
        assert_eq!(stepped.discrete, (0.0, 1.0));
        assert_eq!(stepped.continuous, (0.0, 16.0));
        assert_eq!(
            norm.push(
                0.0,
                22.0,
                ScrollUnit::ContinuousPixels,
                ScrollPhase::Changed
            )
            .discrete,
            (0.0, 0.0)
        );

        // Discrete wheel lines convert cleanly to continuous pixels.
        let wheel = norm.push(0.0, 2.0, ScrollUnit::DiscreteLines, ScrollPhase::Changed);
        assert_eq!(wheel.discrete, (0.0, 2.0));
        assert_eq!(wheel.continuous, (0.0, 48.0));

        // Cancelled resets accumulation.
        assert_eq!(
            norm.push(
                0.0,
                20.0,
                ScrollUnit::ContinuousPixels,
                ScrollPhase::Cancelled
            ),
            ScrollOutput::default()
        );
        assert_eq!(
            norm.push(0.0, 4.0, ScrollUnit::ContinuousPixels, ScrollPhase::Changed)
                .discrete,
            (0.0, 0.0)
        );
    }
}
