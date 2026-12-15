//! `createPanGesture`: a pan gesture reporter with UIKit's 10-point claim,
//! axis locking, delta/velocity tracking, cancellation and cleanup.
//!
//! NSH's platform pans already drive native animated values. This controller
//! is for surfaces that need the gesture's values in application state: feed
//! it pointer/touch positions through `start`, `move` and `end` (or cancel it)
//! and it reports `{state, translation, velocity}` on each phase. The claim
//! travel is excluded from `translation`, so an element following it never
//! jumps when the drag begins.

use super::callback::SyncCallbackProp;
use super::utility_support::{call_sync, dev_warn};
use nsh_core::{element::{JsObject, PropEnum}, prelude::*, time::Instant};
use std::cell::RefCell;
use std::rc::Rc;

/// The default travel that begins a pan, matching UIKit's
/// `UIPanGestureRecognizer`.
pub const DEFAULT_HYSTERESIS: f32 = 10.0;

/// The axis a pan is limited to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PropEnum)]
pub enum PanAxis {
    /// Horizontal movement.
    #[prop(rename = "x")]
    X,
    /// Vertical movement.
    #[prop(rename = "y")]
    Y,
}

/// Where a drag is: it began, moved, ended at the release, or was cancelled.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PropEnum)]
pub enum PanGestureState {
    /// The drag claimed the contact.
    Began,
    /// The drag moved after claiming.
    Changed,
    /// The drag released.
    Ended,
    /// The drag was cancelled or destroyed.
    Cancelled,
}

/// A point in points.
#[derive(Debug, Clone, Copy, Default, PartialEq, JsObject)]
pub struct PanPoint {
    /// Horizontal coordinate.
    pub x: f32,
    /// Vertical coordinate.
    pub y: f32,
}

impl PanPoint {
    fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }
}

/// One report of a drag.
#[derive(Debug, Clone, Copy, PartialEq, JsObject)]
pub struct PanGestureEvent {
    /// `began`, `changed`, `ended` or `cancelled`.
    pub state: PanGestureState,
    /// Movement since the drag began, without the travel that claimed it.
    pub translation: PanPoint,
    /// Velocity in points/s; release velocity at `ended`, zero at
    /// `cancelled`.
    pub velocity: PanPoint,
}

/// Options of `createPanGesture`.
#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct PanGestureOptions {
    /// Limit the drag to one axis. A drag along the other axis is not
    /// reported, and that component of every value reads 0.
    pub axis: Option<PanAxis>,
    /// Called as the drag begins, changes, ends, or is cancelled.
    pub on_pan: SyncCallbackProp<PanGestureEvent>,
    /// The travel in points that begins the pan. Defaults to 10, matching
    /// UIKit's pan recognizer.
    pub hysteresis: Option<f32>,
    /// How much movement along the pan's axis must exceed movement across it
    /// to begin. Defaults to 1.
    pub axis_ratio: Option<f32>,
    /// With no fixed axis, report movement along the axis that dominated at
    /// the start only (directional lock).
    pub lock_axis: Option<bool>,
}

#[derive(Debug, Clone, Copy)]
struct Sample {
    time: f64,
    x: f32,
    y: f32,
}

/// iOS's measured pan velocity filter over the newest moved samples.
#[derive(Debug, Default)]
struct VelocityTrackerState {
    newest: Option<Sample>,
    moved: Vec<Sample>,
    moves: usize,
    pan_x: f32,
    pan_y: f32,
}

impl VelocityTrackerState {
    fn reset(&mut self) {
        self.newest = None;
        self.moved.clear();
        self.moves = 0;
        self.pan_x = 0.0;
        self.pan_y = 0.0;
    }

    fn add(&mut self, x: f32, y: f32, time: f64) {
        let time = if time.is_finite() { time } else { 0.0 };
        if self.newest.is_some_and(|newest| time < newest.time) {
            return;
        }
        self.newest = Some(Sample { time, x, y });
        let last = self.moved.last().copied();
        if let Some(last) = last
            && last.x == x
            && last.y == y
        {
            return;
        }
        let sample = Sample { time, x, y };
        if let Some(last) = last {
            if time == last.time {
                if let Some(slot) = self.moved.last_mut() {
                    *slot = sample;
                }
            } else {
                self.moved.push(sample);
                if self.moved.len() > 3 {
                    self.moved.remove(0);
                }
                self.moves += 1;
            }
        } else {
            self.moved.push(sample);
        }
        let (pan_x, pan_y) = pan_velocity(&self.moved);
        self.pan_x = pan_x;
        self.pan_y = pan_y;
    }

    fn pan(&self, axis: Option<PanAxis>) -> PanPoint {
        filter_point(self.pan_x, self.pan_y, axis)
    }

    fn release_velocity(&self, release_time: f64, axis: Option<PanAxis>) -> PanPoint {
        let last = self.moved.last();
        if self.moves < 2 || !last.is_some_and(|sample| release_time - sample.time <= 40.0) {
            return PanPoint::default();
        }
        self.pan(axis)
    }
}

fn pair_velocity(start: Sample, end: Sample) -> (f32, f32) {
    let dt = end.time - start.time;
    if dt <= 0.0 {
        return (0.0, 0.0);
    }
    let dt = dt as f32;
    (
        (end.x - start.x) / dt * 1000.0,
        (end.y - start.y) / dt * 1000.0,
    )
}

fn pan_velocity(moved: &[Sample]) -> (f32, f32) {
    let n = moved.len();
    if n < 2 {
        return (0.0, 0.0);
    }
    let current = pair_velocity(moved[n - 2], moved[n - 1]);
    if n == 2 {
        return current;
    }
    let previous = pair_velocity(moved[n - 3], moved[n - 2]);
    (
        0.2 * current.0 + 0.8 * previous.0,
        0.2 * current.1 + 0.8 * previous.1,
    )
}

struct PanState {
    pressed: bool,
    began: bool,
    failed: bool,
    destroyed: bool,
    origin_x: f32,
    origin_y: f32,
    last_x: f32,
    last_y: f32,
    travel_x: f32,
    travel_y: f32,
    filter_axis: Option<PanAxis>,
    tracker: VelocityTrackerState,
    started: Instant,
}

impl PanState {
    fn elapsed(&self, now: Instant) -> f64 {
        now.duration_since(self.started).as_secs_f64() * 1000.0
    }

    fn clear_gesture(&mut self) {
        self.pressed = false;
        self.began = false;
        self.failed = false;
        self.tracker.reset();
        self.travel_x = 0.0;
        self.travel_y = 0.0;
        self.filter_axis = None;
    }
}

/// A pan gesture controller returned by `createPanGesture`.
#[class]
#[derive(Clone)]
pub struct PanGesture {
    axis: Option<PanAxis>,
    hysteresis: f32,
    axis_ratio: f32,
    lock_axis: bool,
    on_pan: SyncCallbackProp<PanGestureEvent>,
    state: Rc<RefCell<PanState>>,
}

fn filter_point(x: f32, y: f32, axis: Option<PanAxis>) -> PanPoint {
    match axis {
        Some(PanAxis::X) => PanPoint::new(x, 0.0),
        Some(PanAxis::Y) => PanPoint::new(0.0, y),
        None => PanPoint::new(x, y),
    }
}

impl PanGesture {
    fn emit(&self, event: PanGestureEvent) {
        if let Err(error) = call_sync(&self.on_pan, event) {
            dev_warn("createPanGesture", &error);
        }
    }

    fn time_or_elapsed(&self, state: &PanState, time: Option<f64>) -> f64 {
        time.filter(|value| value.is_finite())
            .unwrap_or_else(|| state.elapsed(Instant::now()))
    }
}

#[class]
impl PanGesture {
    /// Begins tracking a contact at `(x, y)` in the surface's points. `time`
    /// is an optional timestamp in milliseconds; when omitted, engine time is
    /// used.
    pub fn start(&self, x: f32, y: f32, time: Option<f64>) {
        let mut state = self.state.borrow_mut();
        if state.destroyed {
            return;
        }
        state.clear_gesture();
        state.pressed = true;
        state.origin_x = x;
        state.origin_y = y;
        state.last_x = x;
        state.last_y = y;
        state.travel_x = 0.0;
        state.travel_y = 0.0;
        state.filter_axis = self.axis;
        state.started = Instant::now();
        state.tracker.reset();
        let stamp = self.time_or_elapsed(&state, time);
        state.tracker.add(x, y, stamp);
    }

    /// Reports a pointer movement to `(x, y)`. The pan claims at the
    /// configured hysteresis and filters by axis; events are delivered from
    /// `start`, `move`, `end` and `cancel`.
    pub fn move_to(&self, x: f32, y: f32, time: Option<f64>) {
        let (emit_began, emit_changed, event_begin, event_change) = {
            let mut state = self.state.borrow_mut();
            if state.destroyed || !state.pressed || state.failed {
                return;
            }
            let stamp = self.time_or_elapsed(&state, time);
            state.tracker.add(x, y, stamp);
            state.last_x = x;
            state.last_y = y;
            let dx = x - state.origin_x;
            let dy = y - state.origin_y;
            if !state.began {
                let threshold = self.hysteresis.max(0.0);
                let ratio = self.axis_ratio.max(0.0001);
                if dx.abs().max(dy.abs()) < threshold {
                    return;
                }
                let (begin, mut filter_axis) = match self.axis.or(state.filter_axis) {
                    Some(PanAxis::X) => (dx.abs() > ratio * dy.abs(), Some(PanAxis::X)),
                    Some(PanAxis::Y) => (dy.abs() > ratio * dx.abs(), Some(PanAxis::Y)),
                    None => {
                        let mut axis = state.filter_axis;
                        if self.lock_axis && axis.is_none() {
                            axis = Some(if dx.abs() >= dy.abs() {
                                PanAxis::X
                            } else {
                                PanAxis::Y
                            });
                        }
                        (true, axis)
                    }
                };
                if !begin {
                    state.failed = true;
                    return;
                }
                if filter_axis.is_none() {
                    filter_axis = self.axis;
                }
                state.filter_axis = filter_axis;
                state.began = true;
                let swallowed_x = if dx == 0.0 {
                    0.0
                } else {
                    dx.signum() * dx.abs().min(threshold)
                };
                let swallowed_y = if dy == 0.0 {
                    0.0
                } else {
                    dy.signum() * dy.abs().min(threshold)
                };
                state.travel_x = swallowed_x;
                state.travel_y = swallowed_y;
                let translation = filter_point(
                    dx - swallowed_x,
                    dy - swallowed_y,
                    state.filter_axis.or(self.axis),
                );
                let event = PanGestureEvent {
                    state: PanGestureState::Began,
                    translation,
                    velocity: PanPoint::default(),
                };
                (true, false, event, None)
            } else {
                let tx = dx - state.travel_x;
                let ty = dy - state.travel_y;
                let translation =
                    filter_point(tx, ty, state.filter_axis.or(self.axis));
                let velocity = state.tracker.pan(state.filter_axis.or(self.axis));
                let event = PanGestureEvent {
                    state: PanGestureState::Changed,
                    translation,
                    velocity,
                };
                (
                    false,
                    true,
                    PanGestureEvent {
                        state: PanGestureState::Began,
                        translation: PanPoint::default(),
                        velocity: PanPoint::default(),
                    },
                    Some(event),
                )
            }
        };
        if emit_began {
            self.emit(event_begin);
        }
        if emit_changed && let Some(event) = event_change {
            self.emit(event);
        }
    }

    /// Ends the drag at the last reported position and time (or `time` when
    /// given), reporting the release velocity. The lift's travel is not part
    /// of `translation`; a contact at rest releases at zero velocity.
    pub fn end(&self, time: Option<f64>) {
        let event = {
            let mut state = self.state.borrow_mut();
            if state.destroyed || !state.pressed {
                return;
            }
            let stamp = self.time_or_elapsed(&state, time);
            let began = state.began && !state.failed;
            let translation = if began {
                let dx = state.last_x - state.origin_x - state.travel_x;
                let dy = state.last_y - state.origin_y - state.travel_y;
                filter_point(dx, dy, state.filter_axis.or(self.axis))
            } else {
                PanPoint::default()
            };
            let velocity = if began {
                state
                    .tracker
                    .release_velocity(stamp, state.filter_axis.or(self.axis))
            } else {
                PanPoint::default()
            };
            state.clear_gesture();
            began.then_some(PanGestureEvent {
                state: PanGestureState::Ended,
                translation,
                velocity,
            })
        };
        if let Some(event) = event {
            self.emit(event);
        }
    }

    /// Cancels a drag in progress. `onPan` hears `cancelled` with zero
    /// velocity when the drag had claimed the contact.
    pub fn cancel(&self) {
        let event = {
            let mut state = self.state.borrow_mut();
            if state.destroyed {
                return;
            }
            let began = state.began && state.pressed && !state.failed;
            let translation = if began {
                let dx = state.last_x - state.origin_x - state.travel_x;
                let dy = state.last_y - state.origin_y - state.travel_y;
                filter_point(dx, dy, state.filter_axis.or(self.axis))
            } else {
                PanPoint::default()
            };
            state.clear_gesture();
            began.then_some(PanGestureEvent {
                state: PanGestureState::Cancelled,
                translation,
                velocity: PanPoint::default(),
            })
        };
        if let Some(event) = event {
            self.emit(event);
        }
    }

    /// Removes every listener the pan owns and cancels a drag in progress.
    pub fn destroy(&self) {
        let event = {
            let mut state = self.state.borrow_mut();
            if state.destroyed {
                return;
            }
            let began = state.began && state.pressed && !state.failed;
            let translation = if began {
                let dx = state.last_x - state.origin_x - state.travel_x;
                let dy = state.last_y - state.origin_y - state.travel_y;
                filter_point(dx, dy, state.filter_axis.or(self.axis))
            } else {
                PanPoint::default()
            };
            state.destroyed = true;
            state.clear_gesture();
            began.then_some(PanGestureEvent {
                state: PanGestureState::Cancelled,
                translation,
                velocity: PanPoint::default(),
            })
        };
        if let Some(event) = event {
            self.emit(event);
        }
    }

    /// The configured axis, if the pan is limited to one.
    #[getter]
    pub fn axis(&self) -> Option<PanAxis> {
        self.axis
    }

    /// Whether a drag has claimed the contact.
    #[getter]
    pub fn is_active(&self) -> bool {
        self.state.borrow().began
    }

    /// Movement since the drag began, without the claim travel.
    #[getter]
    pub fn translation(&self) -> PanPoint {
        let state = self.state.borrow();
        if state.began {
            filter_point(
                state.last_x - state.origin_x - state.travel_x,
                state.last_y - state.origin_y - state.travel_y,
                state.filter_axis.or(self.axis),
            )
        } else {
            PanPoint::default()
        }
    }
}

/// Report drags on a surface as `{state, translation, velocity}` values,
/// claiming at UIKit's 10-point hysteresis. A drag limited to `axis` ignores
/// movement across it; a drag along the other axis fails rather than jumping.
pub fn create_pan_gesture(options: PanGestureOptions) -> PanGesture {
    let hysteresis = options
        .hysteresis
        .filter(|value| value.is_finite() && *value >= 0.0)
        .unwrap_or(DEFAULT_HYSTERESIS);
    let axis_ratio = options
        .axis_ratio
        .filter(|value| value.is_finite() && *value > 0.0)
        .unwrap_or(1.0);
    PanGesture {
        axis: options.axis,
        hysteresis,
        axis_ratio,
        lock_axis: options.lock_axis.unwrap_or(false),
        on_pan: options.on_pan,
        state: Rc::new(RefCell::new(PanState {
            pressed: false,
            began: false,
            failed: false,
            destroyed: false,
            origin_x: 0.0,
            origin_y: 0.0,
            last_x: 0.0,
            last_y: 0.0,
            travel_x: 0.0,
            travel_y: 0.0,
            filter_axis: options.axis,
            tracker: VelocityTrackerState::default(),
            started: Instant::now(),
        })),
    }
}

#[module]
pub struct PanGestureFunctions;

#[module(flat)]
impl PanGestureFunctions {
    /// Create a pan gesture controller reporting state, translation and
    /// velocity values.
    pub fn create_pan_gesture(options: PanGestureOptions) -> PanGesture {
        create_pan_gesture(options)
    }
}
