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
use std::collections::VecDeque;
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
    samples: VecDeque<Sample>,
    started: Instant,
    last_time: f64,
}

impl PanState {
    fn elapsed(&self, now: Instant) -> f64 {
        now.duration_since(self.started).as_secs_f64() * 1000.0
    }

    fn clear_gesture(&mut self) {
        self.pressed = false;
        self.began = false;
        self.failed = false;
        self.samples.clear();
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

fn velocity_from_samples(
    samples: &VecDeque<Sample>,
    now: f64,
    axis: Option<PanAxis>,
) -> PanPoint {
    let Some(newest) = samples.back() else {
        return PanPoint::default();
    };
    if samples.len() < 2 || now - newest.time > 100.0 {
        return PanPoint::default();
    }
    let mut oldest = newest;
    for sample in samples.iter().rev() {
        if newest.time - sample.time <= 100.0 {
            oldest = sample;
        } else {
            break;
        }
    }
    let dt = newest.time - oldest.time;
    if dt < 1.0 {
        return PanPoint::default();
    }
    let dt = dt as f32;
    let vx = (newest.x - oldest.x) / dt * 1000.0;
    let vy = (newest.y - oldest.y) / dt * 1000.0;
    filter_point(vx, vy, axis)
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

    fn push_sample(state: &mut PanState, time: f64, x: f32, y: f32) {
        // Keep timestamps monotonic if an event source pauses/restarts.
        let time = if time.is_finite() { time } else { state.last_time };
        state.last_time = time;
        state.samples.push_back(Sample { time, x, y });
        while state.samples.len() > 16 {
            state.samples.pop_front();
        }
        // Keep a short window for release stillness and velocity.
        let cutoff = time - 400.0;
        while state.samples.len() > 2 && state.samples.front().is_some_and(|s| s.time < cutoff) {
            state.samples.pop_front();
        }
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
        state.last_time = 0.0;
        let stamp = self.time_or_elapsed(&state, time);
        PanGesture::push_sample(&mut state, stamp, x, y);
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
            PanGesture::push_sample(&mut state, stamp, x, y);
            state.last_x = x;
            state.last_y = y;
            let dx = x - state.origin_x;
            let dy = y - state.origin_y;
            if !state.began {
                let threshold = self.hysteresis.max(0.0);
                let ratio = self.axis_ratio.max(0.0001);
                let mut begin = false;
                let mut fail = false;
                match self.axis.or(state.filter_axis) {
                    Some(PanAxis::X) => {
                        if dx.abs() >= threshold && dx.abs() >= dy.abs() * ratio {
                            begin = true;
                        } else if dy.abs() >= threshold && dx.abs() < dy.abs() * ratio {
                            fail = true;
                        }
                    }
                    Some(PanAxis::Y) => {
                        if dy.abs() >= threshold && dy.abs() >= dx.abs() * ratio {
                            begin = true;
                        } else if dx.abs() >= threshold && dy.abs() < dx.abs() * ratio {
                            fail = true;
                        }
                    }
                    None => {
                        if dx.abs() >= threshold || dy.abs() >= threshold {
                            begin = true;
                            if self.lock_axis {
                                state.filter_axis = Some(if dx.abs() >= dy.abs() {
                                    PanAxis::X
                                } else {
                                    PanAxis::Y
                                });
                            }
                        }
                    }
                }
                if fail {
                    state.failed = true;
                    return;
                }
                if !begin {
                    return;
                }
                state.began = true;
                state.travel_x = dx;
                state.travel_y = dy;
                let translation = filter_point(0.0, 0.0, state.filter_axis.or(self.axis));
                let event = PanGestureEvent {
                    state: PanGestureState::Began,
                    translation,
                    velocity: PanPoint::default(),
                };
                (true, false, event, None)
            } else {
                let tx = dx - state.travel_x;
                let ty = dy - state.travel_y;
                let translation = filter_point(tx, ty, state.filter_axis.or(self.axis));
                let velocity =
                    velocity_from_samples(&state.samples, stamp, state.filter_axis.or(self.axis));
                let event = PanGestureEvent {
                    state: PanGestureState::Changed,
                    translation,
                    velocity,
                };
                (false, true, PanGestureEvent {
                    state: PanGestureState::Began,
                    translation: PanPoint::default(),
                    velocity: PanPoint::default(),
                }, Some(event))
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
                velocity_from_samples(&state.samples, stamp, state.filter_axis.or(self.axis))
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
            samples: VecDeque::new(),
            started: Instant::now(),
            last_time: 0.0,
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
