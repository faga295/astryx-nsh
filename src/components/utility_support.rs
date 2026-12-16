//! Shared support for the motion and gesture utility primitives.
//!
//! The utilities expose NSH's native animation values and synchronous event
//! callbacks to both Rust and TSX callers. Animation values cross to JS as
//! `AnimatedValue` handles that style bindings, drag values and nested
//! animations understand; Rust callers keep the underlying
//! [`nsh_core::element::AnimatedValue`] handle and can bind it directly.

use crate::components::callback::SyncCallbackProp;
use nsh_core::element::{
    Animated, AnimatedNode, AnimatedRef, CallbackArgs, CallbackRet, JsHost, JsIn, JsOwned,
    JsValue, PropError, TsTypes,
};
use nsh_core::prelude::AnimatedValue as CoreAnimatedValue;
use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll};

/// A JS `AnimatedValue` backed by an NSH animation graph value.
///
/// It is both a Rust [`Animated`] handle (so `bind_translate_x`,
/// `bind_opacity`, `bind_scale` and `bind_rotate` accept it directly) and a
/// JS value that receives the runtime's animated-value methods and can be
/// placed into a TSX style or `pan` prop.
#[derive(Clone, Copy, Debug)]
pub struct AnimatedValueHandle(CoreAnimatedValue);

impl AnimatedValueHandle {
    /// Wrap an NSH animation value.
    pub fn new(value: CoreAnimatedValue) -> Self {
        Self(value)
    }

    /// The underlying NSH animation value.
    pub fn value(self) -> CoreAnimatedValue {
        self.0
    }
}

impl From<CoreAnimatedValue> for AnimatedValueHandle {
    fn from(value: CoreAnimatedValue) -> Self {
        Self(value)
    }
}

impl Animated for AnimatedValueHandle {
    fn animated_node(&self) -> AnimatedNode {
        *self.0.node()
    }
}

impl JsValue for AnimatedValueHandle {
    fn ts_type(types: &mut TsTypes) -> String {
        types.declare("AnimatedValue", |_| {
            "/** An NSH animation value that can be bound into a style or gesture prop. */\n\
export interface AnimatedValue {\n\
  /** Sets the value at once, stopping its animation. */\n\
  set(value: number): void;\n\
  /** Stops its animation where it is, resolving with the value it stopped at. */\n\
  stop(): Promise<{ value: number }>;\n\
  /** Reads the value now. */\n\
  getValue(): Promise<number>;\n\
  /** Sets an additive offset applied to the value bindings see. */\n\
  setOffset(value: number): void;\n\
  /** Folds the offset into the value and clears it. */\n\
  flattenOffset(): void;\n\
  /** Moves the value into the offset, leaving the value at zero. */\n\
  extractOffset(): void;\n\
}"
                .into()
        })
    }

    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        // JS-created animated values cannot be reconstructed as a Rust
        // AnimatedValue; props that accept them use `AnimatedRef` directly.
        let _ = value;
        Err(PropError("AnimatedValue is returned by utilities, not accepted here".into()))
    }

    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        let animated = AnimatedRef::from(self.0);
        // QuickJS hosts wrap the node as a full `AnimatedValue` object. Web
        // hosts currently only decode `{__av}` animated-value references, so
        // fall back to a reference object carrying the node id (which style,
        // pan, pinch and rotation decoders read).
        if let Ok(value) = animated.to_js(host) {
            return Ok(value);
        }
        let id = animated.id();
        if id == 0 {
            return Ok(JsOwned::new(host, host.undefined()));
        }
        let object = JsOwned::new(host, host.new_object()?);
        let raw = JsOwned::new(host, host.new_number(id as f64)).into_raw();
        host.set_field(object.get().raw(), "__av", raw)?;
        Ok(object)
    }
}

/// Run a synchronous callback now from Rust or an active JS call.
///
/// Script callbacks run inline during a synchronous JS call (the utility's
/// gesture and reorder methods) so values and decisions take effect in the
/// same frame. Native Rust callbacks complete immediately when polled.
pub(crate) fn call_sync<A, R>(callback: &SyncCallbackProp<A, R>, args: A) -> Result<R, String>
where
    A: CallbackArgs + Clone + 'static,
    R: CallbackRet + 'static,
{
    if let Some(result) = callback.call_script_now(args.clone()) {
        return result;
    }
    let mut future = callback.call(args);
    let waker = std::task::Waker::noop();
    let mut cx = Context::from_waker(waker);
    match Pin::new(&mut future).poll(&mut cx) {
        Poll::Ready(result) => result,
        Poll::Pending => Err("the synchronous callback did not complete".into()),
    }
}

/// Ignore the result of a synchronous callback (used for event callbacks).
/// Whether a number is usable as an animation channel value.
pub(crate) fn finite_f32(value: f32) -> Option<f32> {
    value.is_finite().then_some(value)
}

/// The rest values of the animator channels: x, y, scale, rotate, opacity.
pub(crate) const REST: [f32; 5] = [0.0, 0.0, 1.0, 0.0, 1.0];

/// A live spring curve, sampled against the same clock the native animation
/// runtime uses.
#[derive(Debug, Clone, Copy)]
pub(crate) struct SpringCurve {
    pub from: f32,
    pub to: f32,
    pub velocity: f32,
    pub start: nsh_core::time::Instant,
    pub stiffness: f32,
    pub damping: f32,
    pub mass: f32,
}

impl SpringCurve {
    pub fn new(
        from: f32,
        to: f32,
        velocity: f32,
        start: nsh_core::time::Instant,
        stiffness: f32,
        damping: f32,
        mass: f32,
    ) -> Self {
        Self {
            from,
            to,
            velocity,
            start,
            stiffness,
            damping,
            mass,
        }
    }

    pub fn from_spring(
        from: f32,
        to: f32,
        velocity: f32,
        start: nsh_core::time::Instant,
        spring: &nsh_core::element::Spring,
    ) -> Self {
        Self::new(
            from,
            to,
            velocity,
            start,
            spring.stiffness,
            spring.damping,
            spring.mass,
        )
    }

    pub fn sample(&self, now: nsh_core::time::Instant) -> (f32, f32) {
        let elapsed = now.duration_since(self.start).as_secs_f64() as f32;
        sample_spring(
            self.from,
            self.to,
            self.velocity,
            self.stiffness,
            self.damping,
            self.mass,
            elapsed,
        )
    }
}

/// A live decay curve in display units, with optional [lo, hi] bounds and
/// a per-channel rest velocity threshold.
#[derive(Debug, Clone, Copy)]
pub(crate) struct DecayCurve {
    pub from: f32,
    pub velocity: f32,
    pub start: nsh_core::time::Instant,
    pub clamp: Option<(f32, f32)>,
    pub duration_ms: f32,
    pub rest_value: f32,
}

impl DecayCurve {
    pub fn new(
        from: f32,
        velocity: f32,
        start: nsh_core::time::Instant,
        clamp: Option<(f32, f32)>,
        threshold: f32,
    ) -> Self {
        let (duration_ms, rest_value) = simulate_decay(from, velocity, threshold, clamp);
        Self {
            from,
            velocity,
            start,
            clamp,
            duration_ms,
            rest_value,
        }
    }

    pub fn sample(&self, now: nsh_core::time::Instant) -> (f32, f32) {
        if self.duration_ms <= 0.0 {
            return (self.rest_value, 0.0);
        }
        let elapsed_ms =
            (now.duration_since(self.start).as_secs_f64().max(0.0) * 1000.0) as f32;
        if elapsed_ms >= self.duration_ms {
            return (self.rest_value, 0.0);
        }
        let t = elapsed_ms.max(0.0);
        let decay = (-(1.0 - DECAY_FACTOR) * t).exp();
        let mut value = self.from + (self.velocity / 2.0) * (1.0 - decay);
        if let Some((a, b)) = self.clamp {
            value = value.clamp(a.min(b), a.max(b));
        }
        let speed = self.velocity * decay;
        (value, speed)
    }

    pub fn rest(&self) -> f32 {
        self.rest_value
    }
}

/// Compute a channel's decay duration and endpoint for its rest threshold and
/// optional bounds: `value(t) = from + (v / 2) * (1 - e^(-2t))`.
pub(crate) fn simulate_decay(
    from: f32,
    velocity: f32,
    threshold: f32,
    clamp: Option<(f32, f32)>,
) -> (f32, f32) {
    let bounds = clamp.map(|(a, b)| (a.min(b), a.max(b)));
    if let Some((lo, hi)) = bounds
        && (from < lo || from > hi)
    {
        return (0.0, from.clamp(lo, hi));
    }
    let speed = velocity.abs();
    if !speed.is_finite() || !threshold.is_finite() || threshold <= 0.0 || speed <= threshold {
        return (0.0, from);
    }
    let rate = 1.0 - DECAY_FACTOR;
    let mut settle_ms = (speed / threshold).ln() / rate;
    let mut rest = from + (velocity / 2.0) * (1.0 - threshold / speed);
    if let Some((lo, hi)) = bounds {
        let bound = if velocity > 0.0 { hi } else { lo };
        let hits = if velocity > 0.0 {
            rest > bound
        } else {
            rest < bound
        };
        if hits {
            let distance = (bound - from).abs();
            let reach = 1.0 - (2.0 * distance) / speed;
            if reach <= 0.0 {
                return (0.0, bound);
            }
            let hit_ms = -reach.ln() / rate;
            if hit_ms < settle_ms {
                settle_ms = hit_ms;
                rest = bound;
            } else {
                rest = rest.clamp(lo, hi);
            }
        } else {
            rest = rest.clamp(lo, hi);
        }
    }
    (settle_ms.max(0.0), rest)
}

/// Sample the closed-form damped spring used by the native animation graph.
pub(crate) fn sample_spring(
    from: f32,
    to: f32,
    velocity: f32,
    stiffness: f32,
    damping: f32,
    mass: f32,
    elapsed_seconds: f32,
) -> (f32, f32) {
    let t = elapsed_seconds.max(0.0) as f64;
    let x0 = (from - to) as f64;
    let v0 = velocity as f64;
    let k = stiffness.max(0.0) as f64;
    let c = damping as f64;
    let m = mass.max(1e-6) as f64;
    let w0 = (k / m).sqrt();
    let zeta = c / (2.0 * (k * m).sqrt());
    let (x, v) = if zeta < 1.0 {
        let wd = w0 * (1.0 - zeta * zeta).sqrt();
        let a = x0;
        let b = (v0 + zeta * w0 * x0) / wd;
        let e = (-zeta * w0 * t).exp();
        let (s, co) = (wd * t).sin_cos();
        let x = e * (a * co + b * s);
        let v = e * ((b * wd - zeta * w0 * a) * co - (a * wd + zeta * w0 * b) * s);
        (x, v)
    } else if (zeta - 1.0).abs() < 1e-9 {
        let e = (-w0 * t).exp();
        let b = v0 + w0 * x0;
        (e * (x0 + b * t), e * (b - w0 * (x0 + b * t)))
    } else {
        let s = (zeta * zeta - 1.0).sqrt();
        let r1 = -w0 / (zeta + s);
        let r2 = -w0 * (zeta + s);
        let c1 = (v0 - r2 * x0) / (r1 - r2);
        let c2 = x0 - c1;
        let (e1, e2) = ((r1 * t).exp(), (r2 * t).exp());
        (c1 * e1 + c2 * e2, c1 * r1 * e1 + c2 * r2 * e2)
    };
    if x.abs() < 0.001 && v.abs() < 0.001 {
        (to, 0.0)
    } else {
        ((to as f64 + x) as f32, v as f32)
    }
}

/// Whether a channel is unit-bounded (opacity).
pub(crate) fn is_unit_channel(index: usize) -> bool {
    index == 4
}

/// The default velocity decay used by `decay`: scroll-view momentum.
pub(crate) const DECAY_FACTOR: f32 = 0.998;

/// Format a developer warning for a misconfigured utility option.
pub(crate) fn dev_warn(owner: &str, message: &str) {
    eprintln!("{owner}: {message}");
}
