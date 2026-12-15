//! Shared support for the motion and gesture utility primitives.
//!
//! The utilities expose NSH's native animation values and synchronous event
//! callbacks to both Rust and TSX callers. Animation values cross to JS as
//! `AnimatedValue` handles that style bindings, drag values and nested
//! animations understand; Rust callers keep the underlying
//! [`nsh_core::element::AnimatedValue`] handle and can bind it directly.

use crate::components::callback::SyncCallbackProp;
use nsh_core::element::{
    Animated, AnimatedNode, AnimatedRef, AnimationEnd, CallbackArgs, CallbackRet, JsHost, JsIn,
    JsOwned, JsValue, PropError, TsTypes,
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

/// Await a collection of animation ends, completing when all arrive or as
/// soon as any is interrupted (`false`).
pub(crate) struct AllAnimationEnds {
    pending: Vec<Option<Pin<Box<dyn Future<Output = bool>>>>>,
}

impl AllAnimationEnds {
    pub(crate) fn new(ends: Vec<AnimationEnd>) -> Self {
        Self {
            pending: ends
                .into_iter()
                .map(|end| {
                    let future: Pin<Box<dyn Future<Output = bool>>> = Box::pin(end.into_future());
                    Some(future)
                })
                .collect(),
        }
    }
}

impl Future for AllAnimationEnds {
    type Output = ();

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        let mut any_pending = false;
        for slot in &mut self.pending {
            let Some(future) = slot else {
                continue;
            };
            match future.as_mut().poll(cx) {
                Poll::Ready(true) => *slot = None,
                Poll::Ready(false) => {
                    self.pending.clear();
                    return Poll::Ready(());
                }
                Poll::Pending => any_pending = true,
            }
        }
        if any_pending {
            Poll::Pending
        } else {
            Poll::Ready(())
        }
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

/// Whether a channel is unit-bounded (opacity).
pub(crate) fn is_unit_channel(index: usize) -> bool {
    index == 4
}

/// The default velocity decay used by `decay`: scroll-view momentum.
pub(crate) const DECAY_FACTOR: f32 = 0.998;

/// The resting position a decay reaches from `from` at `velocity` (units per
/// second) on the NSH decay curve.
pub(crate) fn decay_rest(from: f32, velocity: f32) -> f32 {
    let rate = 1.0 - DECAY_FACTOR.clamp(0.0, 0.999_999);
    from + (velocity / 1000.0) / rate
}

/// Format a developer warning for a misconfigured utility option.
pub(crate) fn dev_warn(owner: &str, message: &str) {
    eprintln!("{owner}: {message}");
}
