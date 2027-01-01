//! Configurable, HUD-independent multi-touch gesture router for canvas apps and games.
//!
//! Operates strictly on caller-supplied physical/logical projections, zone
//! classification, and monotonic millisecond timestamps (`u64`), with no
//! dependency on any windowing crate, clock, or mobile HUD overlay.

/// Tunable thresholds and gesture switches for [`CanvasTouch`].
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct TouchConfig {
    /// Logical drag threshold on the canvas before opening a drag gesture.
    pub drag_slop_px: i32,
    /// Logical drag threshold on minimaps before scrubbing the camera.
    pub minimap_drag_slop_px: i32,
    /// Physical/host-point vertical movement per discrete scroll step.
    pub scroll_step_px: f64,
    /// Logical midpoint movement before committing a two-finger pan.
    pub two_finger_pan_slop_px: i32,
    /// Minimum inter-finger distance before pinch zoom engages.
    pub pinch_min_distance_px: f64,
    /// Relative finger-spread change before pinch zoom engages.
    pub pinch_deadzone_ratio: f64,
    /// Minimum per-event zoom ratio delta before emitting [`TouchAction::Zoom`].
    pub pinch_step_ratio: f64,
    /// Long-press delay in milliseconds (`0` disables long-press).
    pub long_press_ms: u64,
    /// Vertical-to-horizontal ratio required to pick scrolling over slider drag
    /// inside [`TouchZone::ScrollableUi`].
    pub vertical_scroll_bias: f64,
    /// Emit [`TouchAction::SecondaryClick`] on long press outside minimaps.
    pub enable_long_press_secondary: bool,
    /// Emit [`TouchAction::SecondaryClick`] on an un-panned two-finger tap.
    pub enable_two_finger_tap_secondary: bool,
}

impl Default for TouchConfig {
    fn default() -> Self {
        Self::finger()
    }
}

impl TouchConfig {
    /// Default thresholds tuned for direct finger input on touchscreens.
    pub const fn finger() -> Self {
        Self {
            drag_slop_px: 12,
            minimap_drag_slop_px: 10,
            scroll_step_px: 28.0,
            two_finger_pan_slop_px: 10,
            pinch_min_distance_px: 20.0,
            pinch_deadzone_ratio: 0.08,
            pinch_step_ratio: 0.01,
            long_press_ms: 380,
            vertical_scroll_bias: 1.5,
            enable_long_press_secondary: true,
            enable_two_finger_tap_secondary: true,
        }
    }

    /// Tighter thresholds tuned for precision stylus / Apple Pencil input.
    pub const fn pen() -> Self {
        Self {
            drag_slop_px: 4,
            minimap_drag_slop_px: 4,
            scroll_step_px: 24.0,
            two_finger_pan_slop_px: 10,
            pinch_min_distance_px: 20.0,
            pinch_deadzone_ratio: 0.08,
            pinch_step_ratio: 0.01,
            long_press_ms: 380,
            vertical_scroll_bias: 1.5,
            enable_long_press_secondary: true,
            enable_two_finger_tap_secondary: true,
        }
    }
}

/// Lifecycle phase of a single touch or pen contact.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum TouchPhase {
    /// Contact touched down.
    Started,
    /// Contact moved.
    Moved,
    /// Contact lifted cleanly.
    Ended,
    /// Contact was cancelled by the OS.
    Cancelled,
}

/// Semantic region hit-tested by the host game before gesture dispatch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[non_exhaustive]
pub enum TouchZone {
    /// Main interactive canvas (tap, marquee drag, two-finger pan/zoom).
    Canvas,
    /// Active aiming/targeting mode (emits live `Hover` preview and `AimEnd`).
    Aim,
    /// Minimap/radar region (pan immediately or tap when an action icon applies).
    Minimap,
    /// Vertical-only scrollable list or sidebar.
    VerticalScroll,
    /// Scrollable UI surface containing horizontal drag controls such as sliders.
    ScrollableUi,
    /// Static UI button/panel (tap or long-press secondary click, no drag).
    Static,
    /// External overlay region (e.g. a virtual thumbstick or HUD shortcut bar).
    /// Contacts starting in `Ignore` are never captured by [`CanvasTouch`].
    Ignore,
}

/// High-level canvas action emitted by [`CanvasTouch`].
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub enum TouchAction {
    /// Deferred single-finger tap at logical `(lx, ly)`.
    Tap {
        /// Logical X coordinate.
        lx: i32,
        /// Logical Y coordinate.
        ly: i32,
    },
    /// Primary drag started at logical `(lx, ly)`.
    Start {
        /// Logical X coordinate.
        lx: i32,
        /// Logical Y coordinate.
        ly: i32,
    },
    /// Primary drag moved to logical `(lx, ly)`.
    Move {
        /// Logical X coordinate.
        lx: i32,
        /// Logical Y coordinate.
        ly: i32,
    },
    /// Primary drag ended at logical `(lx, ly)`.
    End {
        /// Logical X coordinate.
        lx: i32,
        /// Logical Y coordinate.
        ly: i32,
    },
    /// Live aiming hover preview at logical `(lx, ly)`.
    Hover {
        /// Logical X coordinate.
        lx: i32,
        /// Logical Y coordinate.
        ly: i32,
    },
    /// Aiming gesture committed on release at logical `(lx, ly)`.
    AimEnd {
        /// Logical X coordinate.
        lx: i32,
        /// Logical Y coordinate.
        ly: i32,
    },
    /// Secondary (context / right) click emitted by long press or two-finger tap.
    SecondaryClick {
        /// Logical X coordinate.
        lx: i32,
        /// Logical Y coordinate.
        ly: i32,
    },
    /// Two-finger camera pan in logical coordinates.
    Pan {
        /// Previous midpoint in logical coordinates.
        from: (i32, i32),
        /// New midpoint in logical coordinates.
        to: (i32, i32),
    },
    /// Anchored two-finger pinch zoom.
    Zoom {
        /// Multiplicative zoom factor (`> 1.0` zooms in).
        ratio: f64,
        /// Anchor logical X coordinate.
        lx: i32,
        /// Anchor logical Y coordinate.
        ly: i32,
    },
    /// Discrete vertical scroll step count emitted by swipe scrolling.
    Scroll {
        /// Positive scrolls down / forward along swipe direction.
        lines: f32,
    },
    /// Minimap camera scrub target at logical `(lx, ly)`.
    MinimapPan {
        /// Logical X coordinate.
        lx: i32,
        /// Logical Y coordinate.
        ly: i32,
    },
    /// Pending drag or aim capture was aborted.
    Cancel,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum TouchMode {
    #[default]
    Idle,
    Pending {
        zone: TouchZone,
        start_logical: (i32, i32),
        started_at_ms: u64,
    },
    SingleDrag {
        zone: TouchZone,
        last_logical: (i32, i32),
    },
    Aiming {
        last_logical: (i32, i32),
    },
    SwipeScroll {
        zone: TouchZone,
        last_y: f64,
        accum: f64,
    },
    MinimapDrag,
    TwoFinger {
        zone: TouchZone,
        start_logical: (i32, i32),
        last_logical: (i32, i32),
        last_midpoint_y: f64,
        scroll_accum: f64,
        start_dist: f64,
        last_dist: f64,
        engaged: bool,
    },
    Suppressed,
}

/// Pure canvas touch state machine:
/// - Defers single-finger `down` until tap/drag resolves so two-finger
///   gestures, swipe scrolling, and long-press secondary clicks never leak
///   stray clicks.
/// - Supports single-finger marquee drag, live aim preview, vertical swipe
///   scrolling (with horizontal slider passthrough), minimap scrubbing,
///   two-finger tap secondary click, 1:1 two-finger pan, and anchored pinch zoom.
/// - Ignores contacts starting in [`TouchZone::Ignore`] so external game HUD
///   overlays can own simultaneous touches independently.
#[derive(Clone, Copy, Debug, Default)]
pub struct CanvasTouch {
    config: TouchConfig,
    primary: Option<(u64, (f64, f64))>,
    secondary: Option<(u64, (f64, f64))>,
    mode: TouchMode,
}

impl CanvasTouch {
    /// Create a router with explicit [`TouchConfig`] thresholds.
    pub const fn new(config: TouchConfig) -> Self {
        Self {
            config,
            primary: None,
            secondary: None,
            mode: TouchMode::Idle,
        }
    }

    /// Borrow the active touch configuration.
    pub const fn config(&self) -> &TouchConfig {
        &self.config
    }

    /// Mutably borrow the active touch configuration.
    pub const fn config_mut(&mut self) -> &mut TouchConfig {
        &mut self.config
    }

    /// Replace the active touch configuration without dropping live contacts.
    pub fn set_config(&mut self, config: TouchConfig) {
        self.config = config;
    }

    /// Reset all tracked contacts and return to idle state.
    pub fn reset(&mut self) {
        let config = self.config;
        *self = Self::new(config);
    }

    /// True when no contacts are currently tracked by this router.
    pub const fn is_idle(&self) -> bool {
        matches!(self.mode, TouchMode::Idle) && self.primary.is_none() && self.secondary.is_none()
    }

    /// Number of active contacts currently tracked (`0`, `1`, or `2`).
    pub const fn active_finger_count(&self) -> usize {
        match (self.primary, self.secondary) {
            (None, None) => 0,
            (Some(_), None) | (None, Some(_)) => 1,
            (Some(_), Some(_)) => 2,
        }
    }

    /// Cancel the active gesture if its originating zone matches `predicate`.
    ///
    /// Useful when dynamic UI content (such as a sidebar list) rebuilds while
    /// a finger is dragging inside it. Returns `true` if state was cleared.
    pub fn cancel_if_zone(&mut self, predicate: impl Fn(TouchZone) -> bool) -> bool {
        let zone = match self.mode {
            TouchMode::Pending { zone, .. }
            | TouchMode::SingleDrag { zone, .. }
            | TouchMode::SwipeScroll { zone, .. }
            | TouchMode::TwoFinger { zone, .. } => Some(zone),
            TouchMode::Aiming { .. } => Some(TouchZone::Aim),
            TouchMode::MinimapDrag => Some(TouchZone::Minimap),
            TouchMode::Idle | TouchMode::Suppressed => None,
        };
        if let Some(z) = zone {
            if predicate(z) {
                self.reset();
                return true;
            }
        }
        false
    }

    fn midpoint_and_dist(&self) -> Option<((f64, f64), f64)> {
        let (_, (x1, y1)) = self.primary?;
        let (_, (x2, y2)) = self.secondary?;
        let mid = ((x1 + x2) * 0.5, (y1 + y2) * 0.5);
        let dist = (x2 - x1).hypot(y2 - y1);
        Some((mid, dist))
    }

    fn remove_finger(&mut self, id: u64) -> bool {
        if self.primary.is_some_and(|(p, _)| p == id) {
            self.primary = self.secondary.take();
            true
        } else if self.secondary.is_some_and(|(s, _)| s == id) {
            self.secondary = None;
            true
        } else {
            false
        }
    }

    fn moved_at_least(a: (i32, i32), b: (i32, i32), threshold: i32) -> bool {
        let dx = a.0.abs_diff(b.0) as i64;
        let dy = a.1.abs_diff(b.1) as i64;
        let t = threshold.max(0) as i64;
        dx * dx + dy * dy >= t * t
    }

    fn scroll_step(&self, accum: f64) -> (f32, f64) {
        let step = self.config.scroll_step_px;
        if !step.is_finite() || step <= 0.0 {
            return (0.0, 0.0);
        }
        let lines = (accum / step).trunc();
        let rem = accum - lines * step;
        (lines as f32, rem)
    }

    /// Monotonic timestamp (ms) when a pending long-press will trigger.
    pub fn long_press_deadline_ms(&self) -> Option<u64> {
        if self.config.long_press_ms == 0 {
            return None;
        }
        match self.mode {
            TouchMode::Pending {
                zone,
                started_at_ms,
                ..
            } => {
                if matches!(zone, TouchZone::ScrollableUi | TouchZone::Ignore) {
                    return None;
                }
                if zone != TouchZone::Minimap && !self.config.enable_long_press_secondary {
                    return None;
                }
                Some(started_at_ms.saturating_add(self.config.long_press_ms))
            }
            _ => None,
        }
    }

    /// Poll for a pending long-press secondary click or minimap scrub at `now_ms`.
    pub fn poll_long_press(&mut self, now_ms: u64) -> Vec<TouchAction> {
        if self.config.long_press_ms == 0 {
            return Vec::new();
        }
        let TouchMode::Pending {
            zone,
            start_logical: (lx, ly),
            started_at_ms,
        } = self.mode
        else {
            return Vec::new();
        };
        if matches!(zone, TouchZone::ScrollableUi | TouchZone::Ignore)
            || now_ms.saturating_sub(started_at_ms) < self.config.long_press_ms
        {
            return Vec::new();
        }
        if zone == TouchZone::Minimap {
            self.mode = TouchMode::MinimapDrag;
            vec![TouchAction::MinimapPan { lx, ly }]
        } else if self.config.enable_long_press_secondary {
            self.mode = TouchMode::Suppressed;
            vec![TouchAction::SecondaryClick { lx, ly }]
        } else {
            Vec::new()
        }
    }

    /// Feed a single contact event into the gesture state machine.
    #[allow(clippy::too_many_arguments)]
    pub fn handle(
        &mut self,
        id: u64,
        phase: TouchPhase,
        pos: (f64, f64),
        now_ms: u64,
        to_logical: impl Fn(f64, f64) -> Option<(i32, i32)>,
        zone_at: impl Fn(i32, i32) -> TouchZone,
        minimap_has_action: impl Fn(i32, i32) -> bool,
    ) -> Vec<TouchAction> {
        let mut out = Vec::new();
        match (self.mode, phase) {
            (TouchMode::Idle, TouchPhase::Started) => {
                if let Some((lx, ly)) = to_logical(pos.0, pos.1) {
                    let zone = zone_at(lx, ly);
                    if zone == TouchZone::Ignore {
                        return out;
                    }
                    self.primary = Some((id, pos));
                    self.secondary = None;
                    match zone {
                        TouchZone::Aim => {
                            self.mode = TouchMode::Aiming {
                                last_logical: (lx, ly),
                            };
                            out.push(TouchAction::Hover { lx, ly });
                        }
                        TouchZone::Minimap if !minimap_has_action(lx, ly) => {
                            self.mode = TouchMode::MinimapDrag;
                            out.push(TouchAction::MinimapPan { lx, ly });
                        }
                        _ => {
                            self.mode = TouchMode::Pending {
                                zone,
                                start_logical: (lx, ly),
                                started_at_ms: now_ms,
                            };
                        }
                    }
                }
            }
            (
                TouchMode::Pending { .. }
                | TouchMode::SingleDrag { .. }
                | TouchMode::Aiming { .. }
                | TouchMode::SwipeScroll { .. }
                | TouchMode::MinimapDrag,
                TouchPhase::Started,
            ) => {
                if let Some((lx, ly)) = to_logical(pos.0, pos.1) {
                    if zone_at(lx, ly) == TouchZone::Ignore {
                        return out;
                    }
                }
                if self.primary.is_some_and(|(p, _)| p != id) {
                    let prev_mode = self.mode;
                    if matches!(
                        prev_mode,
                        TouchMode::SingleDrag { .. } | TouchMode::Aiming { .. }
                    ) {
                        out.push(TouchAction::Cancel);
                    }
                    self.secondary = Some((id, pos));
                    let maybe_pair = self
                        .midpoint_and_dist()
                        .and_then(|((mx, my), dist)| to_logical(mx, my).map(|lp| (my, dist, lp)));
                    if let Some((my, dist, (lx, ly))) = maybe_pair {
                        let effective_zone = match prev_mode {
                            TouchMode::Pending { zone, .. } => zone,
                            _ => zone_at(lx, ly),
                        };
                        self.mode = TouchMode::TwoFinger {
                            zone: effective_zone,
                            start_logical: (lx, ly),
                            last_logical: (lx, ly),
                            last_midpoint_y: my,
                            scroll_accum: 0.0,
                            start_dist: dist,
                            last_dist: dist,
                            engaged: false,
                        };
                    } else {
                        self.mode = TouchMode::Suppressed;
                        if !matches!(
                            prev_mode,
                            TouchMode::SingleDrag { .. } | TouchMode::Aiming { .. }
                        ) {
                            out.push(TouchAction::Cancel);
                        }
                    }
                }
            }
            (
                TouchMode::Pending {
                    zone,
                    start_logical,
                    started_at_ms: _,
                },
                TouchPhase::Moved,
            ) => {
                let Some((p, saved)) = self.primary.as_mut() else {
                    return out;
                };
                if *p == id {
                    let prev_y = saved.1;
                    *saved = pos;
                    let Some((lx, ly)) = to_logical(pos.0, pos.1) else {
                        return out;
                    };
                    match zone {
                        TouchZone::Canvas => {
                            if Self::moved_at_least(
                                start_logical,
                                (lx, ly),
                                self.config.drag_slop_px,
                            ) {
                                self.mode = TouchMode::SingleDrag {
                                    zone,
                                    last_logical: (lx, ly),
                                };
                                out.push(TouchAction::Start {
                                    lx: start_logical.0,
                                    ly: start_logical.1,
                                });
                                out.push(TouchAction::Move { lx, ly });
                            }
                        }
                        TouchZone::VerticalScroll => {
                            if (ly - start_logical.1).abs() >= self.config.drag_slop_px {
                                let (lines, rem) = self.scroll_step(pos.1 - prev_y);
                                self.mode = TouchMode::SwipeScroll {
                                    zone,
                                    last_y: pos.1,
                                    accum: rem,
                                };
                                if lines != 0.0 {
                                    out.push(TouchAction::Scroll { lines });
                                }
                            }
                        }
                        TouchZone::ScrollableUi => {
                            let dx = (lx - start_logical.0).abs();
                            let dy = (ly - start_logical.1).abs();
                            if Self::moved_at_least(
                                start_logical,
                                (lx, ly),
                                self.config.drag_slop_px,
                            ) {
                                if dy as f64 > dx as f64 * self.config.vertical_scroll_bias {
                                    let (lines, rem) = self.scroll_step(pos.1 - prev_y);
                                    self.mode = TouchMode::SwipeScroll {
                                        zone,
                                        last_y: pos.1,
                                        accum: rem,
                                    };
                                    if lines != 0.0 {
                                        out.push(TouchAction::Scroll { lines });
                                    }
                                } else {
                                    self.mode = TouchMode::SingleDrag {
                                        zone,
                                        last_logical: (lx, ly),
                                    };
                                    out.push(TouchAction::Start {
                                        lx: start_logical.0,
                                        ly: start_logical.1,
                                    });
                                    out.push(TouchAction::Move { lx, ly });
                                }
                            }
                        }
                        TouchZone::Minimap => {
                            if Self::moved_at_least(
                                start_logical,
                                (lx, ly),
                                self.config.minimap_drag_slop_px,
                            ) {
                                self.mode = TouchMode::MinimapDrag;
                                out.push(TouchAction::MinimapPan { lx, ly });
                            }
                        }
                        TouchZone::Aim | TouchZone::Static | TouchZone::Ignore => {}
                    }
                }
            }
            (TouchMode::Pending { start_logical, .. }, TouchPhase::Ended) => {
                if self.primary.is_some_and(|(p, _)| p == id) {
                    self.primary = None;
                    self.secondary = None;
                    self.mode = TouchMode::Idle;
                    out.push(TouchAction::Tap {
                        lx: start_logical.0,
                        ly: start_logical.1,
                    });
                }
            }
            (TouchMode::Pending { .. }, TouchPhase::Cancelled) => {
                if self.primary.is_some_and(|(p, _)| p == id) {
                    self.primary = None;
                    self.secondary = None;
                    self.mode = TouchMode::Idle;
                    out.push(TouchAction::Cancel);
                }
            }
            (TouchMode::SingleDrag { zone, .. }, TouchPhase::Moved) => {
                if let Some((p, saved)) = self.primary.as_mut() {
                    if *p == id {
                        *saved = pos;
                        if let Some((lx, ly)) = to_logical(pos.0, pos.1) {
                            self.mode = TouchMode::SingleDrag {
                                zone,
                                last_logical: (lx, ly),
                            };
                            out.push(TouchAction::Move { lx, ly });
                        }
                    }
                }
            }
            (TouchMode::SingleDrag { .. }, TouchPhase::Ended) => {
                if self.primary.is_some_and(|(p, _)| p == id) {
                    self.primary = None;
                    self.secondary = None;
                    self.mode = TouchMode::Idle;
                    match to_logical(pos.0, pos.1) {
                        Some((lx, ly)) => out.push(TouchAction::End { lx, ly }),
                        None => out.push(TouchAction::Cancel),
                    }
                }
            }
            (TouchMode::SingleDrag { .. }, TouchPhase::Cancelled) => {
                if self.primary.is_some_and(|(p, _)| p == id) {
                    self.primary = None;
                    self.secondary = None;
                    self.mode = TouchMode::Idle;
                    out.push(TouchAction::Cancel);
                }
            }
            (TouchMode::Aiming { .. }, TouchPhase::Moved) => {
                if let Some((p, saved)) = self.primary.as_mut() {
                    if *p == id {
                        *saved = pos;
                        if let Some((lx, ly)) = to_logical(pos.0, pos.1) {
                            self.mode = TouchMode::Aiming {
                                last_logical: (lx, ly),
                            };
                            out.push(TouchAction::Hover { lx, ly });
                        }
                    }
                }
            }
            (TouchMode::Aiming { last_logical }, TouchPhase::Ended) => {
                if self.primary.is_some_and(|(p, _)| p == id) {
                    self.primary = None;
                    self.secondary = None;
                    self.mode = TouchMode::Idle;
                    let (lx, ly) = to_logical(pos.0, pos.1).unwrap_or(last_logical);
                    out.push(TouchAction::AimEnd { lx, ly });
                }
            }
            (TouchMode::Aiming { .. }, TouchPhase::Cancelled) => {
                if self.primary.is_some_and(|(p, _)| p == id) {
                    self.primary = None;
                    self.secondary = None;
                    self.mode = TouchMode::Idle;
                    out.push(TouchAction::Cancel);
                }
            }
            (
                TouchMode::SwipeScroll {
                    zone,
                    last_y,
                    accum,
                },
                TouchPhase::Moved,
            ) => {
                if let Some((p, saved)) = self.primary.as_mut() {
                    if *p == id {
                        *saved = pos;
                        let (lines, rem) = self.scroll_step(accum + (pos.1 - last_y));
                        self.mode = TouchMode::SwipeScroll {
                            zone,
                            last_y: pos.1,
                            accum: rem,
                        };
                        if lines != 0.0 {
                            out.push(TouchAction::Scroll { lines });
                        }
                    }
                }
            }
            (TouchMode::SwipeScroll { .. }, TouchPhase::Ended | TouchPhase::Cancelled) => {
                if self.primary.is_some_and(|(p, _)| p == id) {
                    self.primary = None;
                    self.secondary = None;
                    self.mode = TouchMode::Idle;
                }
            }
            (TouchMode::MinimapDrag, TouchPhase::Moved) => {
                if let Some((p, saved)) = self.primary.as_mut() {
                    if *p == id {
                        *saved = pos;
                        if let Some((lx, ly)) = to_logical(pos.0, pos.1) {
                            out.push(TouchAction::MinimapPan { lx, ly });
                        }
                    }
                }
            }
            (TouchMode::MinimapDrag, TouchPhase::Ended | TouchPhase::Cancelled) => {
                if self.primary.is_some_and(|(p, _)| p == id) {
                    self.primary = None;
                    self.secondary = None;
                    self.mode = TouchMode::Idle;
                }
            }
            (
                TouchMode::TwoFinger {
                    zone,
                    start_logical,
                    mut last_logical,
                    last_midpoint_y,
                    mut scroll_accum,
                    start_dist,
                    mut last_dist,
                    mut engaged,
                },
                TouchPhase::Moved,
            ) => {
                let updated = if let Some((p, saved)) = self.primary.as_mut() {
                    if *p == id {
                        *saved = pos;
                        true
                    } else if let Some((s, saved_s)) = self.secondary.as_mut() {
                        if *s == id {
                            *saved_s = pos;
                            true
                        } else {
                            false
                        }
                    } else {
                        false
                    }
                } else if let Some((s, saved_s)) = self.secondary.as_mut() {
                    if *s == id {
                        *saved_s = pos;
                        true
                    } else {
                        false
                    }
                } else {
                    false
                };
                if !updated {
                    return out;
                }
                let maybe_pair = self
                    .midpoint_and_dist()
                    .and_then(|((mx, my), dist)| to_logical(mx, my).map(|lp| (my, dist, lp)));
                if let Some((my, dist, (lx, ly))) = maybe_pair {
                    let is_ui = matches!(zone, TouchZone::VerticalScroll | TouchZone::ScrollableUi);
                    if is_ui {
                        let (lines, rem) = self.scroll_step(scroll_accum + (my - last_midpoint_y));
                        scroll_accum = rem;
                        if lines != 0.0 {
                            engaged = true;
                            out.push(TouchAction::Scroll { lines });
                        }
                        last_logical = (lx, ly);
                    } else {
                        let pan_ready = engaged
                            || Self::moved_at_least(
                                start_logical,
                                (lx, ly),
                                self.config.two_finger_pan_slop_px,
                            );
                        let min_d = self.config.pinch_min_distance_px;
                        let pinch_ready = start_dist >= min_d
                            && ((dist - start_dist).abs() / start_dist)
                                >= self.config.pinch_deadzone_ratio;
                        if pan_ready && last_logical != (lx, ly) {
                            engaged = true;
                            out.push(TouchAction::Pan {
                                from: last_logical,
                                to: (lx, ly),
                            });
                            last_logical = (lx, ly);
                        }
                        if (engaged || pinch_ready) && last_dist >= min_d && dist >= min_d {
                            let ratio = dist / last_dist;
                            if ratio.is_finite()
                                && (ratio - 1.0).abs() >= self.config.pinch_step_ratio
                            {
                                engaged = true;
                                out.push(TouchAction::Zoom { ratio, lx, ly });
                                last_dist = dist;
                            }
                        } else if !engaged && dist >= min_d && last_dist < min_d {
                            last_dist = dist;
                        }
                    }
                    self.mode = TouchMode::TwoFinger {
                        zone,
                        start_logical,
                        last_logical,
                        last_midpoint_y: my,
                        scroll_accum,
                        start_dist,
                        last_dist,
                        engaged,
                    };
                }
            }
            (
                TouchMode::TwoFinger {
                    start_logical,
                    engaged,
                    ..
                },
                TouchPhase::Ended,
            ) => {
                if self.remove_finger(id) {
                    if !engaged && self.config.enable_two_finger_tap_secondary {
                        out.push(TouchAction::SecondaryClick {
                            lx: start_logical.0,
                            ly: start_logical.1,
                        });
                    }
                    self.mode = if self.primary.is_some() {
                        TouchMode::Suppressed
                    } else {
                        TouchMode::Idle
                    };
                }
            }
            (TouchMode::TwoFinger { .. }, TouchPhase::Cancelled) => {
                if self.remove_finger(id) {
                    self.mode = if self.primary.is_some() {
                        TouchMode::Suppressed
                    } else {
                        TouchMode::Idle
                    };
                }
            }
            (TouchMode::Suppressed, TouchPhase::Ended | TouchPhase::Cancelled) => {
                if self.remove_finger(id) && self.primary.is_none() {
                    self.mode = TouchMode::Idle;
                }
            }
            (TouchMode::Suppressed, TouchPhase::Moved) => {
                if let Some((p, saved)) = self.primary.as_mut() {
                    if *p == id {
                        *saved = pos;
                    } else if let Some((s, saved_s)) = self.secondary.as_mut() {
                        if *s == id {
                            *saved_s = pos;
                        }
                    }
                } else if let Some((s, saved_s)) = self.secondary.as_mut() {
                    if *s == id {
                        *saved_s = pos;
                    }
                }
            }
            _ => {}
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn single_and_two_finger_canvas_gestures() {
        let mut ts = CanvasTouch::default();
        let map = |x: f64, y: f64| Some((x as i32, y as i32));
        let canvas = |_: i32, _: i32| TouchZone::Canvas;
        let aim = |_: i32, _: i32| TouchZone::Aim;
        let sidebar = |_: i32, _: i32| TouchZone::VerticalScroll;
        let scrollable_ui = |_: i32, _: i32| TouchZone::ScrollableUi;
        let minimap = |_: i32, _: i32| TouchZone::Minimap;
        let no_action = |_: i32, _: i32| false;

        // Tap defers down until release.
        assert!(
            ts.handle(
                1,
                TouchPhase::Started,
                (100.0, 200.0),
                0,
                map,
                canvas,
                no_action
            )
            .is_empty()
        );
        assert_eq!(
            ts.handle(
                1,
                TouchPhase::Ended,
                (104.0, 202.0),
                50,
                map,
                canvas,
                no_action
            ),
            vec![TouchAction::Tap { lx: 100, ly: 200 }]
        );

        // Drag >= 12px opens marquee selection.
        assert!(
            ts.handle(
                1,
                TouchPhase::Started,
                (100.0, 200.0),
                0,
                map,
                canvas,
                no_action
            )
            .is_empty()
        );
        assert_eq!(
            ts.handle(
                1,
                TouchPhase::Moved,
                (120.0, 200.0),
                20,
                map,
                canvas,
                no_action
            ),
            vec![
                TouchAction::Start { lx: 100, ly: 200 },
                TouchAction::Move { lx: 120, ly: 200 },
            ]
        );
        assert_eq!(
            ts.handle(
                1,
                TouchPhase::Ended,
                (130.0, 210.0),
                40,
                map,
                canvas,
                no_action
            ),
            vec![TouchAction::End { lx: 130, ly: 210 }]
        );

        // Long press emits secondary click and suppresses release.
        let lp_ms = ts.config().long_press_ms;
        assert!(
            ts.handle(
                1,
                TouchPhase::Started,
                (50.0, 60.0),
                100,
                map,
                canvas,
                no_action
            )
            .is_empty()
        );
        assert_eq!(ts.long_press_deadline_ms(), Some(100 + lp_ms));
        assert!(ts.poll_long_press(200).is_empty());
        assert_eq!(
            ts.poll_long_press(100 + lp_ms),
            vec![TouchAction::SecondaryClick { lx: 50, ly: 60 }]
        );
        assert!(
            ts.handle(
                1,
                TouchPhase::Ended,
                (50.0, 60.0),
                100 + lp_ms,
                map,
                canvas,
                no_action
            )
            .is_empty()
        );

        // Aiming previews Hover and commits via AimEnd.
        assert_eq!(
            ts.handle(
                1,
                TouchPhase::Started,
                (200.0, 200.0),
                0,
                map,
                aim,
                no_action
            ),
            vec![TouchAction::Hover { lx: 200, ly: 200 }]
        );
        assert_eq!(
            ts.handle(
                1,
                TouchPhase::Ended,
                (240.0, 210.0),
                30,
                map,
                aim,
                no_action
            ),
            vec![TouchAction::AimEnd { lx: 240, ly: 210 }]
        );

        // Minimap pans immediately when no action icon is under finger.
        assert_eq!(
            ts.handle(
                1,
                TouchPhase::Started,
                (1180.0, 80.0),
                0,
                map,
                minimap,
                no_action
            ),
            vec![TouchAction::MinimapPan { lx: 1180, ly: 80 }]
        );
        assert!(
            ts.handle(
                1,
                TouchPhase::Ended,
                (1180.0, 80.0),
                10,
                map,
                minimap,
                no_action
            )
            .is_empty()
        );

        // VerticalScroll swipe emits Scroll.
        assert!(
            ts.handle(
                1,
                TouchPhase::Started,
                (1180.0, 400.0),
                0,
                map,
                sidebar,
                no_action
            )
            .is_empty()
        );
        assert_eq!(
            ts.handle(
                1,
                TouchPhase::Moved,
                (1180.0, 440.0),
                10,
                map,
                sidebar,
                no_action
            ),
            vec![TouchAction::Scroll { lines: 1.0 }]
        );
        assert!(
            ts.handle(
                1,
                TouchPhase::Ended,
                (1180.0, 440.0),
                20,
                map,
                sidebar,
                no_action
            )
            .is_empty()
        );

        // ScrollableUi horizontal drag passes through as slider drag.
        assert!(
            ts.handle(
                1,
                TouchPhase::Started,
                (400.0, 400.0),
                0,
                map,
                scrollable_ui,
                no_action
            )
            .is_empty()
        );
        assert_eq!(
            ts.handle(
                1,
                TouchPhase::Moved,
                (420.0, 402.0),
                10,
                map,
                scrollable_ui,
                no_action
            ),
            vec![
                TouchAction::Start { lx: 400, ly: 400 },
                TouchAction::Move { lx: 420, ly: 402 },
            ]
        );
        assert_eq!(
            ts.handle(
                1,
                TouchPhase::Ended,
                (430.0, 402.0),
                20,
                map,
                scrollable_ui,
                no_action
            ),
            vec![TouchAction::End { lx: 430, ly: 402 }]
        );

        // Two-finger tap emits secondary click; second lift does not fire again.
        assert!(
            ts.handle(
                1,
                TouchPhase::Started,
                (300.0, 300.0),
                0,
                map,
                canvas,
                no_action
            )
            .is_empty()
        );
        assert!(
            ts.handle(
                2,
                TouchPhase::Started,
                (360.0, 300.0),
                5,
                map,
                canvas,
                no_action
            )
            .is_empty()
        );
        assert_eq!(
            ts.handle(
                2,
                TouchPhase::Ended,
                (360.0, 300.0),
                30,
                map,
                canvas,
                no_action
            ),
            vec![TouchAction::SecondaryClick { lx: 330, ly: 300 }]
        );
        assert!(
            ts.handle(
                1,
                TouchPhase::Ended,
                (300.0, 300.0),
                40,
                map,
                canvas,
                no_action
            )
            .is_empty()
        );
        assert!(ts.is_idle());
    }

    #[test]
    fn ignore_zone_and_pen_profile_and_cancel_if_zone() {
        let mut ts = CanvasTouch::new(TouchConfig::pen());
        let map = |x: f64, y: f64| Some((x as i32, y as i32));
        let no_action = |_: i32, _: i32| false;

        // Ignore zone never captures finger even during an active touch.
        assert!(
            ts.handle(
                9,
                TouchPhase::Started,
                (10.0, 10.0),
                0,
                map,
                |_, _| TouchZone::Ignore,
                no_action
            )
            .is_empty()
        );
        assert!(ts.is_idle());
        assert_eq!(ts.active_finger_count(), 0);

        // Pen drag threshold is tighter (4px).
        assert!(
            ts.handle(
                1,
                TouchPhase::Started,
                (100.0, 100.0),
                0,
                map,
                |_, _| TouchZone::Canvas,
                no_action
            )
            .is_empty()
        );
        assert_eq!(
            ts.handle(
                1,
                TouchPhase::Moved,
                (105.0, 100.0),
                10,
                map,
                |_, _| TouchZone::Canvas,
                no_action
            ),
            vec![
                TouchAction::Start { lx: 100, ly: 100 },
                TouchAction::Move { lx: 105, ly: 100 },
            ]
        );
        assert!(ts.cancel_if_zone(|z| z == TouchZone::Canvas));
        assert!(ts.is_idle());

        // Ignore zone second finger does not hijack an active single-finger drag.
        assert!(
            ts.handle(
                1,
                TouchPhase::Started,
                (100.0, 100.0),
                0,
                map,
                |_, _| TouchZone::Canvas,
                no_action
            )
            .is_empty()
        );
        assert!(
            ts.handle(
                2,
                TouchPhase::Started,
                (20.0, 500.0),
                5,
                map,
                |_, _| TouchZone::Ignore,
                no_action
            )
            .is_empty()
        );
        assert_eq!(ts.active_finger_count(), 1);
    }
}
