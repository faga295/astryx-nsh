//! `createDragToSnapPoints`: drag-to-snap-points on NSH's animation runtime.
//!
//! A controller drives one offset channel (`value`) and a companion opacity
//! channel used for Reduce Motion cross-fades. Bind `value` to a view's
//! translation and to the platform's native `pan` values, then report the
//! drag's begin/translation/release velocity from the view's handlers. The
//! release policy matches upstream Core: the nearest snap point, the next
//! point in the release direction past `flickThreshold`, and the starting
//! snap point when a release moves back toward where the drag began.

use super::callback::CallbackProp;
use super::utility_support::{AnimatedValueHandle, SpringCurve, dev_warn, finite_f32};
use nsh_core::{
    element::{
        AnimatedValue as CoreAnimatedValue, Easing, JsObject, PropEnum, Spring, reduce_motion,
        spawn,
    },
    prelude::*,
    time::Instant,
};
use std::cell::RefCell;
use std::rc::Rc;

/// The default release speed, in points/s, above which a drag carries to the
/// next snap point: the flick speed measured for UIKit's sheet.
pub const DEFAULT_FLICK_THRESHOLD: f32 = 1008.0;

/// The axis the dragged element moves along.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PropEnum)]
pub enum SnapAxis {
    /// Horizontal movement.
    #[prop(rename = "x")]
    X,
    /// Vertical movement.
    #[prop(rename = "y")]
    Y,
}

/// Options of `createDragToSnapPoints`.
#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct DragToSnapPointsOptions {
    /// The axis the element moves along.
    pub axis: SnapAxis,
    /// Offsets in points along `axis` from the resting position, sorted
    /// before use (`onSettle` and `settleTo` count in that order).
    pub snap_points: Vec<f32>,
    /// A release faster than this, in points/s, carries to the next snap
    /// point in its direction. Defaults to 1008.
    pub flick_threshold: Option<f32>,
    /// Called with the snap point's index once the element settles on it.
    pub on_settle: CallbackProp<i32>,
    /// Apply iOS-style rubber-band resistance when a drag moves past the
    /// first or last snap point (off by default, preserving one-for-one drag
    /// travel).
    pub rubber_band: Option<bool>,
}

/// A controller that lets a drag move an element along one axis and settles
/// it on its snap points when released.
#[class(interface)]
#[derive(Clone)]
pub struct DragToSnapPoints {
    axis: SnapAxis,
    points: Rc<RefCell<Vec<f32>>>,
    flick_threshold: f32,
    on_settle: CallbackProp<i32>,
    value: CoreAnimatedValue,
    opacity: CoreAnimatedValue,
    state: Rc<RefCell<SnapState>>,
}

#[derive(Debug, Clone, Copy)]
enum SnapMotion {
    Rest(f32),
    Spring(SpringCurve),
}

impl SnapMotion {
    fn sample(&self, now: Instant) -> (f32, f32) {
        match self {
            Self::Rest(value) => (*value, 0.0),
            Self::Spring(curve) => curve.sample(now),
        }
    }
}

struct SnapState {
    target_index: usize,
    motion: SnapMotion,
    start_value: f32,
    start_position: f32,
    start_index: usize,
    dragging: bool,
    generation: u64,
    destroyed: bool,
    rubber_band: bool,
}

fn sorted_snap_points(points: &[f32]) -> Vec<f32> {
    let usable: Vec<f32> = points.iter().copied().filter_map(finite_f32).collect();
    if usable.len() < points.len() {
        dev_warn(
            "createDragToSnapPoints",
            "snapPoints must be numbers; the others are ignored.",
        );
    }
    let mut sorted = usable;
    sorted.sort_by(|a, b| a.total_cmp(b));
    sorted
}

fn nearest_index(points: &[f32], position: f32) -> usize {
    let mut best = 0;
    let mut best_distance = f32::INFINITY;
    for (index, point) in points.iter().enumerate() {
        let distance = (*point - position).abs();
        if distance < best_distance {
            best = index;
            best_distance = distance;
        }
    }
    best
}

fn release_index(
    points: &[f32],
    position: f32,
    velocity: f32,
    flick_threshold: f32,
    start: f32,
) -> usize {
    let mut index = nearest_index(points, position);
    if velocity.abs() >= flick_threshold {
        if velocity > 0.0 {
            if let Some(next) = points.iter().position(|point| *point > position)
                && next > index
            {
                index = next;
            }
        } else if let Some(next) = points.iter().rposition(|point| *point < position)
            && next < index
        {
            index = next;
        }
    }
    if velocity != 0.0
        && ((velocity > 0.0 && start > position) || (velocity < 0.0 && start < position))
    {
        index = nearest_index(points, start);
    }
    index
}

/// iOS-style rubber-band resistance for drag overflow past a bound:
/// `b = (1 - 1 / (x * c / d + 1)) * d` with UIKit's coefficient 0.55.
fn rubber_band(overshoot: f32, dimension: f32) -> f32 {
    if dimension <= 0.0 || overshoot == 0.0 {
        return 0.0;
    }
    let x = overshoot.abs();
    let banded = (1.0 - 1.0 / ((x * 0.55) / dimension + 1.0)) * dimension;
    if overshoot < 0.0 { -banded } else { banded }
}

fn rubber_band_inverse(displayed: f32, dimension: f32) -> f32 {
    if !(dimension > 0.0) {
        return displayed;
    }
    let b = displayed.abs();
    if b >= dimension {
        return if displayed < 0.0 {
            f32::NEG_INFINITY
        } else {
            f32::INFINITY
        };
    }
    let x = ((dimension / 0.55) * b) / (dimension - b);
    if displayed < 0.0 { -x } else { x }
}

fn unclamp_bounds(points: &[f32], position: f32, resistance: bool) -> f32 {
    if !resistance || points.is_empty() {
        return position;
    }
    let first = points[0];
    let last = points[points.len() - 1];
    let span = (last - first).max(1.0);
    if position < first {
        first + rubber_band_inverse(position - first, span)
    } else if position > last {
        last + rubber_band_inverse(position - last, span)
    } else {
        position
    }
}

fn apply_bounds(points: &[f32], position: f32, resistance: bool) -> f32 {
    if !resistance || points.is_empty() {
        return position;
    }
    let first = points[0];
    let last = points[points.len() - 1];
    let span = (last - first).max(1.0);
    if position < first {
        first + rubber_band(position - first, span)
    } else if position > last {
        last + rubber_band(position - last, span)
    } else {
        position
    }
}

fn settle_spring(velocity: f32) -> Spring {
    Spring {
        stiffness: 157.9,
        damping: 25.13,
        mass: 1.0,
        velocity: Some(velocity),
        frame_rate: None,
    }
}

impl DragToSnapPoints {
    fn position_now(&self, now: Instant) -> f32 {
        self.state.borrow().motion.sample(now).0
    }

    fn report_settle(&self, index: usize, generation: u64) {
        let callback = self.on_settle.clone();
        let this = self.clone();
        spawn(async move {
            if this.state.borrow().destroyed || this.state.borrow().generation != generation {
                return;
            }
            if let Err(error) = callback.call(index as i32).await {
                dev_warn("createDragToSnapPoints", &error);
            }
        });
    }

    fn settle(&self, index: usize, velocity: f32, touch_release: bool) {
        let points = self.points.borrow().clone();
        if points.is_empty() || index >= points.len() {
            return;
        }
        let target = points[index];
        let release_velocity = if velocity.is_finite() { velocity } else { 0.0 };
        let now = Instant::now();
        let (from, current_velocity) = self.state.borrow().motion.sample(now);
        let generation = {
            let mut state = self.state.borrow_mut();
            if state.destroyed {
                return;
            }
            state.target_index = index;
            state.dragging = false;
            state.generation = state.generation.wrapping_add(1);
            state.generation
        };
        if reduce_motion() {
            self.state.borrow_mut().motion = SnapMotion::Rest(target);
            self.value.set(target);
            if touch_release {
                self.opacity.set(0.0);
                let end = self.opacity.timing(1.0, 180.0, Easing::EaseOut);
                let this = self.clone();
                spawn(async move {
                    let finished = end.await;
                    let expired = {
                        let state = this.state.borrow();
                        !finished || state.destroyed || state.generation != generation
                    };
                    if !expired {
                        this.opacity.set(1.0);
                        this.report_settle(index, generation);
                    }
                });
            } else {
                self.opacity.set(1.0);
                self.report_settle(index, generation);
            }
            return;
        }
        self.opacity.set(1.0);
        let effective_velocity = if release_velocity != 0.0 {
            release_velocity
        } else {
            current_velocity
        };
        let spring = settle_spring(effective_velocity);
        {
            let mut state = self.state.borrow_mut();
            state.motion = SnapMotion::Spring(SpringCurve::from_spring(
                from,
                target,
                effective_velocity,
                now,
                &spring,
            ));
        }
        let end = self.value.spring(target, spring);
        let this = self.clone();
        spawn(async move {
            let finished = end.await;
            let expired = {
                let state = this.state.borrow();
                !finished || state.destroyed || state.generation != generation
            };
            if !expired {
                this.state.borrow_mut().motion = SnapMotion::Rest(target);
                this.report_settle(index, generation);
            }
        });
    }
}

#[class]
impl DragToSnapPoints {
    /// Settles the element on the snap point at `index` without a drag (the
    /// keyboard path), then calls `onSettle`. An index outside the snap points
    /// does nothing and warns in development.
    pub fn settle_to(&self, index: i32) {
        if self.state.borrow().destroyed {
            return;
        }
        let len = self.points.borrow().len();
        if index < 0 || index as usize >= len {
            dev_warn(
                "createDragToSnapPoints",
                &format!(
                    "settleTo({index}) is outside the {len} snap points, so it does nothing."
                ),
            );
            return;
        }
        self.settle(index as usize, 0.0, false);
    }

    /// Records the drag's start position and snap point. Call from the view's
    /// pan start or touch start handler.
    pub fn begin(&self) {
        let points = self.points.borrow().clone();
        if points.is_empty() {
            return;
        }
        let now = Instant::now();
        let caught = self.position_now(now);
        {
            let mut state = self.state.borrow_mut();
            if state.destroyed {
                return;
            }
            state.generation = state.generation.wrapping_add(1);
            state.start_index = state.target_index.min(points.len() - 1);
            state.start_position = caught;
            state.start_value = unclamp_bounds(&points, caught, state.rubber_band);
            state.motion = SnapMotion::Rest(caught);
            state.dragging = true;
        }
        self.value.set(caught);
        self.opacity.set(1.0);
    }

    /// Draws the element at the drag's start plus `translation`. Native pan
    /// values already move the bound value; call this when driving the drag
    /// from touch events instead.
    pub fn move_to(&self, translation: f32) {
        let points = self.points.borrow().clone();
        if points.is_empty() {
            return;
        }
        let position = {
            let mut state = self.state.borrow_mut();
            if state.destroyed || !state.dragging {
                return;
            }
            let raw = state.start_value + translation;
            let position = apply_bounds(&points, raw, state.rubber_band);
            state.motion = SnapMotion::Rest(position);
            position
        };
        self.value.set(position);
    }

    /// Ends the drag at `translation` with `velocity` (points/s), settles on
    /// the resolved snap point and calls `onSettle` once it arrives.
    pub fn end(&self, translation: f32, velocity: f32) {
        let points = self.points.borrow().clone();
        if points.is_empty() {
            return;
        }
        let now = Instant::now();
        let (position, start_value) = {
            let mut state = self.state.borrow_mut();
            if state.destroyed {
                return;
            }
            if !state.dragging {
                let caught = state.motion.sample(now).0;
                state.start_position = caught;
                state.start_value = unclamp_bounds(&points, caught, state.rubber_band);
                state.start_index = state.target_index.min(points.len() - 1);
            }
            let raw = state.start_value + translation;
            let position = apply_bounds(&points, raw, state.rubber_band);
            state.motion = SnapMotion::Rest(position);
            state.dragging = false;
            (position, state.start_position)
        };
        let release_velocity = if velocity.is_finite() { velocity } else { 0.0 };
        let index = release_index(
            &points,
            position,
            release_velocity,
            self.flick_threshold,
            start_value,
        );
        self.value.set(position);
        self.settle(index, release_velocity, true);
    }

    /// Cancels a drag in progress and settles back on the snap point it
    /// started from.
    pub fn cancel(&self) {
        let (start_index, dragging, destroyed, len) = {
            let state = self.state.borrow();
            (
                state.start_index,
                state.dragging,
                state.destroyed,
                self.points.borrow().len(),
            )
        };
        if destroyed || len == 0 {
            return;
        }
        let index = if dragging {
            start_index.min(len - 1)
        } else {
            self.state.borrow().target_index.min(len - 1)
        };
        self.settle(index, 0.0, true);
    }

    /// Replaces the snap points (for a layout change), keeping the nearest
    /// snapped index. An in-flight settle re-aims at the nearest new point.
    pub fn set_snap_points(&self, snap_points: Vec<f32>) {
        if self.state.borrow().destroyed {
            return;
        }
        let now = Instant::now();
        let (dragging, in_flight, start_point, heading) = {
            let state = self.state.borrow();
            let pts = self.points.borrow();
            let in_flight = !state.dragging && matches!(state.motion, SnapMotion::Spring(_));
            (
                state.dragging,
                in_flight,
                state.dragging.then(|| pts[state.start_index.min(pts.len().saturating_sub(1))]),
                in_flight.then(|| pts[state.target_index.min(pts.len().saturating_sub(1))]),
            )
        };
        let sorted = sorted_snap_points(&snap_points);
        *self.points.borrow_mut() = sorted;
        if self.points.borrow().is_empty() {
            let position = self.position_now(now);
            {
                let mut state = self.state.borrow_mut();
                state.target_index = 0;
                state.generation = state.generation.wrapping_add(1);
                state.dragging = false;
                state.motion = SnapMotion::Rest(position);
            }
            self.value.set(position);
            self.opacity.set(1.0);
            return;
        }
        if in_flight && heading.is_some() {
            let next = {
                let points = self.points.borrow();
                nearest_index(&points, heading.unwrap_or(0.0))
            };
            self.settle(next, 0.0, false);
            return;
        }
        let anchor = if dragging {
            start_point.unwrap_or_else(|| self.state.borrow().start_value)
        } else {
            self.position_now(now)
        };
        let next = {
            let points = self.points.borrow();
            nearest_index(&points, anchor)
        };
        let mut state = self.state.borrow_mut();
        state.target_index = next;
        if dragging {
            state.start_index = next;
        }
    }

    /// The dragged element's offset value, bound to its translation.
    #[getter]
    pub fn value(&self) -> AnimatedValueHandle {
        AnimatedValueHandle::new(self.value)
    }

    /// The companion opacity value used for Reduce Motion cross-fades.
    #[getter]
    pub fn opacity(&self) -> AnimatedValueHandle {
        AnimatedValueHandle::new(self.opacity)
    }

    /// The snap points, ascending.
    #[getter]
    pub fn snap_points(&self) -> Vec<f32> {
        self.points.borrow().clone()
    }

    /// The axis the element moves along.
    #[getter]
    pub fn axis(&self) -> SnapAxis {
        self.axis
    }

    /// The snap point index the element rests on or is settling toward.
    #[getter]
    pub fn target_index(&self) -> i32 {
        let state = self.state.borrow();
        let len = self.points.borrow().len();
        if len == 0 {
            0
        } else {
            state.target_index.min(len - 1) as i32
        }
    }

    /// Where the element is on screen now, along the axis.
    #[getter]
    pub fn position(&self) -> f32 {
        self.position_now(Instant::now())
    }

    /// Whether a drag is in progress.
    #[getter]
    pub fn is_dragging(&self) -> bool {
        self.state.borrow().dragging
    }

    /// Removes every listener and stops the element where it is.
    pub fn destroy(&self) {
        let now = Instant::now();
        let position = {
            let mut state = self.state.borrow_mut();
            if state.destroyed {
                return;
            }
            state.destroyed = true;
            state.dragging = false;
            state.generation = state.generation.wrapping_add(1);
            let position = state.motion.sample(now).0;
            state.motion = SnapMotion::Rest(position);
            position
        };
        self.value.set(position);
        self.opacity.stop();
    }
}

impl DragToSnapPoints {
    /// The underlying NSH animated offset value, for direct Rust binding.
    pub fn animated_value(&self) -> CoreAnimatedValue {
        self.value
    }

    /// The underlying NSH opacity value.
    pub fn animated_opacity(&self) -> CoreAnimatedValue {
        self.opacity
    }

    /// Compute the release index for the current snap points; exposed for Rust
    /// callers that drive their own motion.
    pub fn resolve_release(&self, position: f32, velocity: f32, start: f32) -> usize {
        let points = self.points.borrow();
        if points.is_empty() {
            0
        } else {
            release_index(&points, position, velocity, self.flick_threshold, start)
        }
    }

    /// Kick off a settle in Rust without a JS promise wrapper.
    pub fn settle_to_rust(&self, index: i32) {
        self.settle_to(index);
    }
}

/// Lets a drag move an element along `axis` and settles it on `snapPoints` at
/// the release, then calls `onSettle(index)`.
pub fn create_drag_to_snap_points(options: DragToSnapPointsOptions) -> DragToSnapPoints {
    let points = sorted_snap_points(&options.snap_points);
    if points.is_empty() {
        dev_warn(
            "createDragToSnapPoints",
            "snapPoints is empty, so the drag does nothing.",
        );
    }
    let value = nsh_core::element::animated_value(0.0);
    let opacity = nsh_core::element::animated_value(1.0);
    let target_index = if points.is_empty() {
        0
    } else {
        nearest_index(&points, 0.0)
    };
    DragToSnapPoints {
        axis: options.axis,
        flick_threshold: options
            .flick_threshold
            .filter(|value| value.is_finite() && *value >= 0.0)
            .unwrap_or(DEFAULT_FLICK_THRESHOLD),
        on_settle: options.on_settle,
        points: Rc::new(RefCell::new(points)),
        value,
        opacity,
        state: Rc::new(RefCell::new(SnapState {
            target_index,
            motion: SnapMotion::Rest(0.0),
            start_value: 0.0,
            start_position: 0.0,
            start_index: target_index,
            dragging: false,
            generation: 0,
            destroyed: false,
            rubber_band: options.rubber_band.unwrap_or(false),
        })),
    }
}

#[module]
pub struct DragToSnapPointsFunctions;

#[module(flat)]
impl DragToSnapPointsFunctions {
    /// Create a drag-to-snap-points controller that settles on snap points at
    /// release.
    pub fn create_drag_to_snap_points(options: DragToSnapPointsOptions) -> DragToSnapPoints {
        create_drag_to_snap_points(options)
    }
}
