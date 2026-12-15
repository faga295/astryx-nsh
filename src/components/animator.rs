//! `createAnimator`: a channel-based animator on top of NSH's animation graph.
//!
//! The handle drives five channels — `x`, `y`, `scale`, `rotate` and
//! `opacity` — backed by NSH `AnimatedValue`s, so a TSX view binds the same
//! values in its style or a Rust view binds them with `bind_translate_x`,
//! `bind_translate_y`, `bind_scale`, `bind_rotate` and `bind_opacity`.

use super::utility_support::{
    AllAnimationEnds, AnimatedValueHandle, DECAY_FACTOR, REST, decay_rest, dev_warn, finite_f32,
    is_unit_channel,
};
use nsh_core::{
    element::{AnimatedValue as CoreAnimatedValue, JsObject, PropEnum, Spring, reduce_motion},
    prelude::*,
};
use std::cell::RefCell;
use std::rc::Rc;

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

struct AnimatorState {
    current: [f32; 5],
    velocity: [f32; 5],
    offset: [f32; 5],
    generation: u64,
    destroyed: bool,
}

/// The handle `createAnimator` returns. Bind its channel values to a view
/// and drive it with `animate`, `decay`, `set`, `shift`, `stop` and
/// `destroy`.
#[class(interface)]
#[derive(Clone)]
pub struct Animator {
    values: [CoreAnimatedValue; 5],
    state: Rc<RefCell<AnimatorState>>,
}

impl Animator {
    fn snapshot(&self) -> AnimatorSnapshot {
        let state = self.state.borrow();
        let current = state.current;
        AnimatorSnapshot {
            x: current[0],
            y: current[1],
            scale: current[2],
            rotate: current[3],
            opacity: current[4],
        }
    }

    /// The underlying NSH animated value for `channel`, for direct binding in
    /// Rust views.
    pub fn animated(&self, channel: AnimatorChannel) -> CoreAnimatedValue {
        self.values[channel.index()]
    }

    fn begin_animate(
        &self,
        target: AnimatorValues,
        options: Option<AnimatorAnimateOptions>,
    ) -> AllAnimationEnds {
        let entries = target.entries();
        let (destroyed, offsets) = {
            let state = self.state.borrow();
            (state.destroyed, state.offset)
        };
        if destroyed || entries.is_empty() {
            return AllAnimationEnds::new(Vec::new());
        }
        let velocities = options
            .and_then(|options| options.velocity)
            .map(|velocity| velocity.entries())
            .unwrap_or_default();
        let reduced = reduce_motion();
        {
            let mut state = self.state.borrow_mut();
            state.generation = state.generation.wrapping_add(1);
            for (index, value) in &entries {
                state.current[*index] = *value;
                if let Some(v) = velocities
                    .iter()
                    .find(|(i, _)| i == index)
                    .map(|(_, v)| *v)
                {
                    state.velocity[*index] = v;
                }
            }
        }
        if reduced {
            let mut state = self.state.borrow_mut();
            for (index, value) in &entries {
                self.values[*index].set(*value - offsets[*index]);
                state.velocity[*index] = 0.0;
            }
            return AllAnimationEnds::new(Vec::new());
        }
        let mut ends = Vec::new();
        for (index, value) in entries {
            let start_velocity = velocities
                .iter()
                .find(|(i, _)| *i == index)
                .map(|(_, v)| *v);
            let spring = Spring {
                velocity: start_velocity,
                ..Default::default()
            };
            let end = self.values[index].spring(value - offsets[index], spring);
            ends.push(end);
        }
        AllAnimationEnds::new(ends)
    }

    fn begin_decay(&self, velocity: AnimatorValues) -> AllAnimationEnds {
        let entries = velocity.entries();
        let destroyed = self.state.borrow().destroyed;
        if destroyed || entries.is_empty() {
            return AllAnimationEnds::new(Vec::new());
        }
        let reduced = reduce_motion();
        let (offsets, currents) = {
            let mut state = self.state.borrow_mut();
            state.generation = state.generation.wrapping_add(1);
            (state.offset, state.current)
        };
        let mut ends = Vec::new();
        for (index, v0) in entries {
            self.state.borrow_mut().velocity[index] = v0;
            if reduced && index != 0 && index != 1 {
                let mut rest = decay_rest(currents[index], v0);
                if is_unit_channel(index) {
                    rest = rest.clamp(0.0, 1.0);
                }
                self.values[index].set(rest - offsets[index]);
                let mut state = self.state.borrow_mut();
                state.current[index] = rest;
                state.velocity[index] = 0.0;
                continue;
            }
            let end = if is_unit_channel(index) {
                self.values[index].decay_within(
                    Some(v0),
                    DECAY_FACTOR,
                    (-offsets[index], 1.0 - offsets[index]),
                    0.0,
                )
            } else {
                self.values[index].decay(Some(v0), DECAY_FACTOR)
            };
            let mut rest = decay_rest(currents[index], v0);
            if is_unit_channel(index) {
                rest = rest.clamp(0.0, 1.0);
            }
            self.state.borrow_mut().current[index] = rest;
            ends.push(end);
        }
        AllAnimationEnds::new(ends)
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
        let settle = self.begin_animate(target, options);
        let state = self.state.clone();
        let generation = self.state.borrow().generation;
        Later::new(async move {
            settle.await;
            let mut state = state.borrow_mut();
            if state.generation == generation {
                state.velocity = [0.0; 5];
            }
            Ok::<(), String>(())
        })
    }

    /// Coasts the given channels from a release velocity, slowing as a scroll
    /// view's momentum does. Opacity stops at 0 or 1.
    pub fn decay(&self, velocity: AnimatorValues) -> Later<()> {
        let settle = self.begin_decay(velocity);
        let state = self.state.clone();
        let generation = self.state.borrow().generation;
        Later::new(async move {
            settle.await;
            let mut state = state.borrow_mut();
            if state.generation == generation {
                state.velocity = [0.0; 5];
            }
            Ok::<(), String>(())
        })
    }

    /// Puts the given channels at these values at once, ending their motion.
    pub fn set(&self, values: AnimatorValues) {
        let mut state = self.state.borrow_mut();
        if state.destroyed {
            return;
        }
        state.generation = state.generation.wrapping_add(1);
        for (index, value) in values.entries() {
            self.values[index].flatten_offset();
            self.values[index].set(value);
            state.current[index] = value;
            state.velocity[index] = 0.0;
            state.offset[index] = 0.0;
        }
    }

    /// Moves the given channels by these amounts at once, keeping motion.
    pub fn shift(&self, offsets: AnimatorValues) {
        let mut state = self.state.borrow_mut();
        if state.destroyed {
            return;
        }
        for (index, amount) in offsets.entries() {
            state.offset[index] += amount;
            state.current[index] += amount;
            self.values[index].set_offset(state.offset[index]);
        }
    }

    /// Every channel's value on screen now.
    pub fn get(&self) -> AnimatorSnapshot {
        self.snapshot()
    }

    /// Every channel's velocity on screen now, in units per second.
    pub fn get_velocity(&self) -> AnimatorSnapshot {
        let state = self.state.borrow();
        let velocity = state.velocity;
        AnimatorSnapshot {
            x: velocity[0],
            y: velocity[1],
            scale: velocity[2],
            rotate: velocity[3],
            opacity: velocity[4],
        }
    }

    /// Halts every channel where it is on screen.
    pub fn stop(&self) {
        let mut state = self.state.borrow_mut();
        if state.destroyed {
            return;
        }
        state.generation = state.generation.wrapping_add(1);
        state.velocity = [0.0; 5];
        for value in &self.values {
            value.stop();
        }
    }

    /// Stops every motion and lets go of the element; the animator does
    /// nothing after this.
    pub fn destroy(&self) {
        let mut state = self.state.borrow_mut();
        if state.destroyed {
            return;
        }
        state.destroyed = true;
        state.generation = state.generation.wrapping_add(1);
        state.velocity = [0.0; 5];
        for value in &self.values {
            value.stop();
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
        let settle = self.begin_animate(target, options);
        settle.await;
        let mut state = self.state.borrow_mut();
        state.velocity = [0.0; 5];
    }

    /// Rust-friendly async form of `decay`.
    pub async fn decay_async(&self, velocity: AnimatorValues) {
        let settle = self.begin_decay(velocity);
        settle.await;
        let mut state = self.state.borrow_mut();
        state.velocity = [0.0; 5];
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
/// and drive them with `animate`, `decay`, `set`, `shift`, `stop` and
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
            current: initial,
            velocity: [0.0; 5],
            offset: [0.0; 5],
            generation: 0,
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
