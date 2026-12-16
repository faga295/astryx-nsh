//! `createAnimator`: a channel-based animator on top of NSH's animation graph.
//!
//! The handle drives five channels — `x`, `y`, `scale`, `rotate` and
//! `opacity` — backed by NSH `AnimatedValue`s, so a TSX view binds the same
//! values in its style or a Rust view binds them with `bind_translate_x`,
//! `bind_translate_y`, `bind_scale`, `bind_rotate` and `bind_opacity`.

use super::utility_support::{
    AnimatedValueHandle, DECAY_FACTOR, DecayCurve, REST, SpringCurve, dev_warn, finite_f32,
    is_unit_channel, simulate_decay,
};
use nsh_core::{
    element::{
        AnimatedValue as CoreAnimatedValue, Easing, JsObject, Keyframe, KeyframeTiming, PropEnum,
        Spring, reduce_motion, spawn,
    },
    prelude::*,
    time::Instant,
};
use std::cell::RefCell;
use std::future::Future;
use std::pin::Pin;
use std::rc::Rc;
use std::task::{Context, Poll, Waker};

/// A channel the animator drives. `x` and `y` translate in points, `scale`
/// scales about the transform origin (1 is its size), `rotate` turns in
/// degrees clockwise, and `opacity` fades from 0 to 1.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PropEnum)]
pub enum AnimatorChannel {
    /// Horizontal translation in points.
    #[prop(rename = "x")]
    X,
    /// Vertical translation in points.
    #[prop(rename = "y")]
    Y,
    /// Uniform scale (1 is the element's size).
    Scale,
    /// Rotation in degrees clockwise.
    Rotate,
    /// Opacity from 0 to 1.
    Opacity,
}

impl AnimatorChannel {
    fn index(self) -> usize {
        match self {
            Self::X => 0,
            Self::Y => 1,
            Self::Scale => 2,
            Self::Rotate => 3,
            Self::Opacity => 4,
        }
    }
}

/// Values by channel for `animate`, `set`, `shift` and `decay`. A velocity
/// uses the same keys, in units per second: points/s, scale/s, degrees/s and
/// opacity/s.
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
pub struct AnimatorValues {
    /// Horizontal translation in points.
    pub x: Option<f32>,
    /// Vertical translation in points.
    pub y: Option<f32>,
    /// Uniform scale.
    pub scale: Option<f32>,
    /// Rotation in degrees clockwise.
    pub rotate: Option<f32>,
    /// Opacity from 0 to 1.
    pub opacity: Option<f32>,
}

impl AnimatorValues {
    fn entries(&self) -> Vec<(usize, f32)> {
        [
            (0, self.x),
            (1, self.y),
            (2, self.scale),
            (3, self.rotate),
            (4, self.opacity),
        ]
        .into_iter()
        .filter_map(|(index, value)| value.and_then(finite_f32).map(|v| (index, v)))
        .collect()
    }
}

/// Every channel's current value or velocity, as `get` and `getVelocity`
/// report it.
#[derive(Debug, Clone, Copy, PartialEq, JsObject)]
pub struct AnimatorSnapshot {
    /// Horizontal translation in points.
    pub x: f32,
    /// Vertical translation in points.
    pub y: f32,
    /// Uniform scale.
    pub scale: f32,
    /// Rotation in degrees clockwise.
    pub rotate: f32,
    /// Opacity from 0 to 1.
    pub opacity: f32,
}

/// Options of `Animator.animate`.
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
pub struct AnimatorAnimateOptions {
    /// Each channel's velocity at the start, such as a drag's release
    /// velocity. A channel without one keeps the velocity it has on screen.
    pub velocity: Option<AnimatorValues>,
}

/// Options of `createAnimator`. Passing no argument starts every channel at
/// its rest value: `{x: 0, y: 0, scale: 1, rotate: 0, opacity: 1}`.
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
pub struct CreateAnimatorOptions {
    /// Rest values to start from; omitted channels use their rest value.
    pub initial: Option<AnimatorValues>,
}

#[derive(Debug, Clone, Copy)]
enum Motion {
    Rest(f32),
    Spring(SpringCurve),
    Decay(DecayCurve),
}

impl Motion {
    fn sample(&self, now: Instant) -> (f32, f32) {
        match self {
            Self::Rest(value) => (*value, 0.0),
            Self::Spring(curve) => curve.sample(now),
            Self::Decay(curve) => curve.sample(now),
        }
    }
}

struct CallState {
    active: bool,
    remaining: usize,
    waker: Option<Waker>,
}

type CallRef = Rc<RefCell<CallState>>;

fn resolve_call(call: &CallRef) {
    let mut state = call.borrow_mut();
    if state.active {
        state.active = false;
        if let Some(waker) = state.waker.take() {
            waker.wake();
        }
    }
}

fn finish_channel(call: &CallRef, index: usize) {
    let mut state = call.borrow_mut();
    if !state.active {
        return;
    }
    state.remaining = state.remaining.saturating_sub(1);
    if state.remaining == 0 {
        state.active = false;
        if let Some(waker) = state.waker.take() {
            waker.wake();
        }
    }
    let _ = index;
}

struct CallWait {
    call: CallRef,
}

impl Future for CallWait {
    type Output = ();

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        let mut state = self.call.borrow_mut();
        if !state.active {
            Poll::Ready(())
        } else {
            state.waker = Some(cx.waker().clone());
            Poll::Pending
        }
    }
}

struct AnimatorState {
    motions: [Motion; 5],
    offset: [f32; 5],
    owners: [Option<CallRef>; 5],
    tokens: [u64; 5],
    destroyed: bool,
}

/// The handle `createAnimator` returns. Bind its channel values to a view
/// and drive them with `animate`, `decay`, `set`, `shift`, `get`, `stop`
/// and `destroy`.
#[class(interface)]
#[derive(Clone)]
pub struct Animator {
    values: [CoreAnimatedValue; 5],
    state: Rc<RefCell<AnimatorState>>,
}

impl Animator {
    fn snapshot(&self, source: [f32; 5]) -> AnimatorSnapshot {
        AnimatorSnapshot {
            x: source[0],
            y: source[1],
            scale: source[2],
            rotate: source[3],
            opacity: source[4],
        }
    }

    /// The underlying NSH animated value for `channel`, for direct binding in
    /// Rust views.
    pub fn animated(&self, channel: AnimatorChannel) -> CoreAnimatedValue {
        self.values[channel.index()]
    }

    fn take_over(&self, index: usize) {
        let previous = self.state.borrow_mut().owners[index].take();
        if let Some(call) = previous {
            resolve_call(&call);
        }
    }

    fn start_spring(
        &self,
        index: usize,
        from: f32,
        to: f32,
        velocity: f32,
        now: Instant,
        spring: Spring,
        owner: Option<CallRef>,
    ) {
        let (token, offset) = {
            let mut state = self.state.borrow_mut();
            state.owners[index] = owner.clone();
            state.tokens[index] = state.tokens[index].wrapping_add(1);
            state.motions[index] =
                Motion::Spring(SpringCurve::from_spring(from, to, velocity, now, &spring));
            (state.tokens[index], state.offset[index])
        };
        let end = self.values[index].spring(to - offset, spring);
        let state = self.state.clone();
        spawn(async move {
            let finished = end.await;
            if finished {
                let changed = {
                    let mut current = state.borrow_mut();
                    if current.tokens[index] == token {
                        current.motions[index] = Motion::Rest(to);
                        true
                    } else {
                        false
                    }
                };
                if changed {
                    if let Some(call) = owner {
                        finish_channel(&call, index);
                    }
                }
            }
        });
    }

    fn start_decay(
        &self,
        index: usize,
        from: f32,
        velocity: f32,
        now: Instant,
        clamp: Option<(f32, f32)>,
        owner: Option<CallRef>,
    ) {
        let threshold = channel_threshold(index);
        let curve = DecayCurve::new(from, velocity, now, clamp, threshold);
        let (token, offset) = {
            let mut state = self.state.borrow_mut();
            state.owners[index] = owner.clone();
            state.tokens[index] = state.tokens[index].wrapping_add(1);
            state.motions[index] = Motion::Decay(curve);
            (state.tokens[index], state.offset[index])
        };
        if curve.duration_ms <= 0.0 {
            self.values[index].set(curve.rest() - offset);
            let changed = {
                let mut state = self.state.borrow_mut();
                if state.tokens[index] == token {
                    state.motions[index] = Motion::Rest(curve.rest());
                    true
                } else {
                    false
                }
            };
            if changed {
                if let Some(call) = owner {
                    finish_channel(&call, index);
                }
            }
            return;
        }
        let frames = ((curve.duration_ms / 16.0).ceil() as usize).max(1);
        let mut keyframes = Vec::with_capacity(frames + 1);
        for step in 0..=frames {
            let t = curve.duration_ms * step as f32 / frames as f32;
            let decay = (-(1.0 - DECAY_FACTOR) * t).exp();
            let mut value = from + (velocity / 2.0) * (1.0 - decay);
            if let Some((a, b)) = clamp {
                value = value.clamp(a.min(b), a.max(b));
            }
            keyframes.push(Keyframe::new(value - offset));
        }
        keyframes[frames] = Keyframe::new(curve.rest() - offset);
        let timing = KeyframeTiming::new(curve.duration_ms.max(1.0)).easing(Easing::Linear);
        let end = self.values[index].keyframes(keyframes, timing);
        let state = self.state.clone();
        spawn(async move {
            let finished = end.await;
            if finished {
                let changed = {
                    let mut current = state.borrow_mut();
                    if current.tokens[index] == token {
                        let rest = match current.motions[index] {
                            Motion::Decay(curve) => curve.rest(),
                            Motion::Rest(value) => value,
                            Motion::Spring(_) => from + velocity / 2.0,
                        };
                        current.motions[index] = Motion::Rest(rest);
                        true
                    } else {
                        false
                    }
                };
                if changed {
                    if let Some(call) = owner {
                        finish_channel(&call, index);
                    }
                }
            }
        });
    }

    fn begin_animate(
        &self,
        target: AnimatorValues,
        options: Option<AnimatorAnimateOptions>,
    ) -> Option<CallWait> {
        let entries = target.entries();
        let (destroyed, now) = (self.state.borrow().destroyed, Instant::now());
        if destroyed || entries.is_empty() {
            return None;
        }
        let velocities = options
            .and_then(|options| options.velocity)
            .map(|velocity| velocity.entries())
            .unwrap_or_default();
        if reduce_motion() {
            for (index, value) in entries {
                self.take_over(index);
                let offset = {
                    let mut state = self.state.borrow_mut();
                    state.tokens[index] = state.tokens[index].wrapping_add(1);
                    state.owners[index] = None;
                    state.motions[index] = Motion::Rest(value);
                    state.offset[index]
                };
                self.values[index].set(value - offset);
            }
            return None;
        }
        let call = Rc::new(RefCell::new(CallState {
            active: true,
            remaining: entries.len(),
            waker: None,
        }));
        for (index, value) in entries {
            let (from, current_velocity) = self.state.borrow().motions[index].sample(now);
            let velocity = velocities
                .iter()
                .find(|(candidate, _)| *candidate == index)
                .map_or(current_velocity, |(_, v)| *v);
            self.take_over(index);
            let spring = Spring {
                stiffness: 130.5,
                damping: 22.85,
                mass: 1.0,
                velocity: Some(velocity),
                frame_rate: None,
            };
            self.start_spring(index, from, value, velocity, now, spring, Some(call.clone()));
        }
        Some(CallWait { call })
    }

    fn begin_decay(&self, velocity: AnimatorValues) -> Option<CallWait> {
        let entries = velocity.entries();
        let (destroyed, now, reduced) = (
            self.state.borrow().destroyed,
            Instant::now(),
            reduce_motion(),
        );
        if destroyed || entries.is_empty() {
            return None;
        }
        let mut active = Vec::new();
        for (index, v0) in entries {
            let (from, _) = self.state.borrow().motions[index].sample(now);
            if reduced && !is_translate(index) {
                self.take_over(index);
                let bounds = if is_unit_channel(index) {
                    Some((0.0, 1.0))
                } else {
                    None
                };
                let (_, rest) = simulate_decay(from, v0, channel_threshold(index), bounds);
                let offset = {
                    let mut state = self.state.borrow_mut();
                    state.tokens[index] = state.tokens[index].wrapping_add(1);
                    state.owners[index] = None;
                    state.motions[index] = Motion::Rest(rest);
                    state.offset[index]
                };
                self.values[index].set(rest - offset);
                continue;
            }
            active.push((index, from, v0));
        }
        if active.is_empty() {
            return None;
        }
        let call = Rc::new(RefCell::new(CallState {
            active: true,
            remaining: active.len(),
            waker: None,
        }));
        for (index, from, v0) in active {
            self.take_over(index);
            let bounds = is_unit_channel(index).then_some((0.0, 1.0));
            self.start_decay(index, from, v0, now, bounds, Some(call.clone()));
        }
        Some(CallWait { call })
    }

    async fn wait(call: Option<CallWait>) {
        if let Some(wait) = call {
            wait.await;
        }
    }
}

fn is_translate(index: usize) -> bool {
    index == 0 || index == 1
}

fn channel_threshold(index: usize) -> f32 {
    match index {
        0 | 1 => 0.05,
        2 => 0.0001,
        3 => 0.01,
        _ => 0.001,
    }
}

#[class]
impl Animator {
    /// Springs the given channels to `target` on the state-change motion,
    /// from wherever they are on screen. Resolves when they arrive or as soon
    /// as a later call takes them over.
    pub fn animate(
        &self,
        target: AnimatorValues,
        options: Option<AnimatorAnimateOptions>,
    ) -> Later<()> {
        let wait = self.begin_animate(target, options);
        Later::new(async move {
            Animator::wait(wait).await;
            Ok::<(), String>(())
        })
    }

    /// Coasts the given channels from a release velocity, slowing as a scroll
    /// view's momentum does. Opacity stops at 0 or 1.
    pub fn decay(&self, velocity: AnimatorValues) -> Later<()> {
        let wait = self.begin_decay(velocity);
        Later::new(async move {
            Animator::wait(wait).await;
            Ok::<(), String>(())
        })
    }

    /// Puts the given channels at these values at once, ending their motion.
    pub fn set(&self, values: AnimatorValues) {
        for (index, value) in values.entries() {
            self.take_over(index);
            let mut state = self.state.borrow_mut();
            if state.destroyed {
                return;
            }
            state.tokens[index] = state.tokens[index].wrapping_add(1);
            state.motions[index] = Motion::Rest(value);
            state.offset[index] = 0.0;
            self.values[index].flatten_offset();
            self.values[index].set(value);
        }
    }

    /// Moves the given channels by these amounts at once, keeping motion.
    pub fn shift(&self, offsets: AnimatorValues) {
        let (destroyed, now) = (self.state.borrow().destroyed, Instant::now());
        if destroyed {
            return;
        }
        for (index, amount) in offsets.entries() {
            let (motion, (before_value, before_velocity), offset) = {
                let mut state = self.state.borrow_mut();
                let motion = state.motions[index];
                let sample = motion.sample(now);
                state.offset[index] += amount;
                let offset = state.offset[index];
                (motion, sample, offset)
            };
            self.values[index].set_offset(offset);
            let shifted = before_value + amount;
            match motion {
                Motion::Rest(_) => {
                    if is_unit_channel(index) {
                        let value = shifted.clamp(0.0, 1.0);
                        self.values[index].set(value - offset);
                        self.state.borrow_mut().motions[index] = Motion::Rest(value);
                    } else {
                        self.state.borrow_mut().motions[index] = Motion::Rest(shifted);
                    }
                }
                Motion::Spring(curve) => {
                    let target = if is_unit_channel(index) {
                        curve.to.clamp(0.0, 1.0)
                    } else {
                        curve.to
                    };
                    let from = if is_unit_channel(index) {
                        shifted.clamp(0.0, 1.0)
                    } else {
                        shifted
                    };
                    if is_unit_channel(index) {
                        self.values[index].set(from - offset);
                    }
                    let owner = self.state.borrow().owners[index].clone();
                    let spring = Spring {
                        stiffness: 130.5,
                        damping: 22.85,
                        mass: 1.0,
                        velocity: Some(before_velocity),
                        frame_rate: None,
                    };
                    self.start_spring(
                        index,
                        from,
                        target,
                        before_velocity,
                        now,
                        spring,
                        owner,
                    );
                }
                Motion::Decay(curve) => {
                    if is_unit_channel(index) {
                        let from = shifted.clamp(0.0, 1.0);
                        self.values[index].set(from - offset);
                        let owner = self.state.borrow().owners[index].clone();
                        self.start_decay(
                            index,
                            from,
                            before_velocity,
                            now,
                            Some((0.0, 1.0)),
                            owner,
                        );
                    } else {
                        let mut state = self.state.borrow_mut();
                        state.motions[index] = Motion::Decay(DecayCurve {
                            from: curve.from + amount,
                            rest_value: curve.rest_value + amount,
                            ..curve
                        });
                    }
                }
            }
        }
    }

    /// Every channel's value on screen now.
    pub fn get(&self) -> AnimatorSnapshot {
        let now = Instant::now();
        let state = self.state.borrow();
        let mut values = [0.0f32; 5];
        for (index, value) in values.iter_mut().enumerate() {
            *value = state.motions[index].sample(now).0;
        }
        self.snapshot(values)
    }

    /// Every channel's velocity on screen now, in units per second.
    pub fn get_velocity(&self) -> AnimatorSnapshot {
        let now = Instant::now();
        let state = self.state.borrow();
        let mut values = [0.0f32; 5];
        for (index, value) in values.iter_mut().enumerate() {
            *value = state.motions[index].sample(now).1;
        }
        self.snapshot(values)
    }

    /// Halts every channel where it is on screen.
    pub fn stop(&self) {
        let now = Instant::now();
        for index in 0..5 {
            self.take_over(index);
            let (value, offset) = {
                let mut state = self.state.borrow_mut();
                if state.destroyed {
                    return;
                }
                state.tokens[index] = state.tokens[index].wrapping_add(1);
                let value = state.motions[index].sample(now).0;
                state.motions[index] = Motion::Rest(value);
                (value, state.offset[index])
            };
            self.values[index].set(value - offset);
        }
    }

    /// Stops every motion and lets go of the element; the animator does
    /// nothing after this.
    pub fn destroy(&self) {
        let now = Instant::now();
        for index in 0..5 {
            self.take_over(index);
            let (value, offset) = {
                let mut state = self.state.borrow_mut();
                if state.destroyed {
                    return;
                }
                state.destroyed = true;
                state.tokens[index] = state.tokens[index].wrapping_add(1);
                let value = state.motions[index].sample(now).0;
                state.motions[index] = Motion::Rest(value);
                (value, state.offset[index])
            };
            self.values[index].set(value - offset);
        }
    }

    /// Horizontal translation value, `x`.
    #[getter]
    pub fn x(&self) -> AnimatedValueHandle {
        AnimatedValueHandle::new(self.values[0])
    }

    /// Vertical translation value, `y`.
    #[getter]
    pub fn y(&self) -> AnimatedValueHandle {
        AnimatedValueHandle::new(self.values[1])
    }

    /// Uniform scale value.
    #[getter]
    pub fn scale(&self) -> AnimatedValueHandle {
        AnimatedValueHandle::new(self.values[2])
    }

    /// Rotation value in degrees clockwise.
    #[getter]
    pub fn rotate(&self) -> AnimatedValueHandle {
        AnimatedValueHandle::new(self.values[3])
    }

    /// Opacity value from 0 to 1.
    #[getter]
    pub fn opacity(&self) -> AnimatedValueHandle {
        AnimatedValueHandle::new(self.values[4])
    }

    /// The value of one channel, for a generic binding.
    pub fn channel(&self, channel: AnimatorChannel) -> AnimatedValueHandle {
        AnimatedValueHandle::new(self.values[channel.index()])
    }
}

impl Animator {
    /// Rust-friendly async form of `animate`: starts the springs at once and
    /// completes when they arrive or are taken over.
    pub async fn animate_async(
        &self,
        target: AnimatorValues,
        options: Option<AnimatorAnimateOptions>,
    ) {
        let wait = self.begin_animate(target, options);
        Animator::wait(wait).await;
    }

    /// Rust-friendly async form of `decay`.
    pub async fn decay_async(&self, velocity: AnimatorValues) {
        let wait = self.begin_decay(velocity);
        Animator::wait(wait).await;
    }
}

fn warn_unknown_channel(channel: &str) {
    dev_warn(
        "createAnimator",
        &format!("unknown animator channel `{channel}` is ignored."),
    );
}

/// Animates one element's `x`, `y`, `scale`, `rotate` and `opacity` channels
/// with NSH's animation runtime. Bind the returned channel values to a view
/// and drive them with `animate`, `decay`, `set`, `shift`, `get`, `stop` and
/// `destroy`. Under Reduce Motion, moves and non-translation coasts land at
/// once; translate coasts keep their momentum.
pub fn create_animator(options: Option<CreateAnimatorOptions>) -> Animator {
    let mut initial = REST;
    if let Some(values) = options.and_then(|options| options.initial) {
        for (index, value) in values.entries() {
            initial[index] = value;
        }
    }
    let values = [
        nsh_core::element::animated_value(initial[0]),
        nsh_core::element::animated_value(initial[1]),
        nsh_core::element::animated_value(initial[2]),
        nsh_core::element::animated_value(initial[3]),
        nsh_core::element::animated_value(initial[4]),
    ];
    Animator {
        values,
        state: Rc::new(RefCell::new(AnimatorState {
            motions: [
                Motion::Rest(initial[0]),
                Motion::Rest(initial[1]),
                Motion::Rest(initial[2]),
                Motion::Rest(initial[3]),
                Motion::Rest(initial[4]),
            ],
            offset: [0.0; 5],
            owners: std::array::from_fn(|_| None),
            tokens: [0; 5],
            destroyed: false,
        })),
    }
}

#[module]
pub struct AnimatorFunctions;

#[module(flat)]
impl AnimatorFunctions {
    /// Create an animator driving `x`, `y`, `scale`, `rotate` and `opacity`
    /// with NSH's animation runtime.
    pub fn create_animator(options: Option<CreateAnimatorOptions>) -> Animator {
        create_animator(options)
    }
}

// Keep a named channel string helper usable from Rust callers and tests.
impl Animator {
    /// Parse a channel name (`"x"`, `"y"`, `"scale"`, `"rotate"`,
    /// `"opacity"`).
    pub fn parse_channel(name: &str) -> Option<AnimatorChannel> {
        match name {
            "x" => Some(AnimatorChannel::X),
            "y" => Some(AnimatorChannel::Y),
            "scale" => Some(AnimatorChannel::Scale),
            "rotate" => Some(AnimatorChannel::Rotate),
            "opacity" => Some(AnimatorChannel::Opacity),
            other => {
                warn_unknown_channel(other);
                None
            }
        }
    }
}
