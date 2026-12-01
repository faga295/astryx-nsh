use std::{
    cell::{Cell, RefCell},
    collections::VecDeque,
    fmt,
    future::Future,
    pin::Pin,
    rc::Rc,
};

use nsh_core::element::{
    Arg, Callback, CallbackArgs, CallbackHandle, CallbackRet, JsHost, JsIn, JsOwned, JsValue,
    PropError, TsTypes,
};
#[cfg(not(target_arch = "wasm32"))]
use nsh_core::prelude::*;

type Reply<R> = Pin<Box<dyn Future<Output = Result<R, String>>>>;

enum Callable<A, R> {
    Native(Box<dyn Fn(A) -> Reply<R>>),
    Script(Callback<A, R>, Rc<dyn CallbackHandle>),
}

/// A component callback shared by native Rust and TSX callers.
/// Script promises are awaited on the engine thread, without blocking it.
pub struct CallbackProp<A = (), R = ()>(Rc<Callable<A, R>>);

impl<A, R> Clone for CallbackProp<A, R> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}

impl<A, R> PartialEq for CallbackProp<A, R> {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

impl<A, R> fmt::Debug for CallbackProp<A, R> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CallbackProp")
    }
}

impl<A: 'static, R: 'static> CallbackProp<A, R> {
    /// Make an asynchronous Rust callback. Errors are returned to its caller.
    pub fn new<F, Fut>(callback: F) -> Self
    where
        F: Fn(A) -> Fut + 'static,
        Fut: Future<Output = Result<R, String>> + 'static,
    {
        Self(Rc::new(Callable::Native(Box::new(move |args| {
            Box::pin(callback(args))
        }))))
    }

    /// Make a synchronous Rust callback.
    pub fn sync(callback: impl Fn(A) -> R + 'static) -> Self {
        Self::new(move |args| {
            let result = callback(args);
            async move { Ok(result) }
        })
    }
}

impl<A: CallbackArgs + 'static, R: CallbackRet + 'static> CallbackProp<A, R> {
    /// Module calls have an active JS frame. Component effects post to the engine.
    pub(crate) fn call_in_frame(&self, immediate: bool, args: A) -> Reply<R> {
        if immediate && let Callable::Script(callback, _) = &*self.0 {
            let result = callback.call(args);
            return Box::pin(async move { result });
        }
        self.call(args)
    }

    /// Invoke the current callback, waiting for any returned JavaScript promise.
    pub fn call(&self, args: A) -> Reply<R> {
        match &*self.0 {
            Callable::Native(callback) => callback(args),
            Callable::Script(callback, _) => Box::pin(callback.call_async(args)),
        }
    }
}

impl<A: CallbackArgs + 'static, R: CallbackRet + 'static> JsValue for CallbackProp<A, R> {
    fn ts_type(types: &mut TsTypes) -> String {
        format!("({})", <Callback<A, R> as Arg>::ts_type(types))
    }

    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        let handle = value
            .host()
            .callback(value.raw())
            .ok_or_else(|| value.expected("a function"))?;
        let callback = <Callback<A, R> as Arg>::from_js(value)?;
        Ok(Self(Rc::new(Callable::Script(callback, handle))))
    }

    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        match &*self.0 {
            Callable::Script(_, handle) => Ok(JsOwned::new(
                host,
                handle.value(host).unwrap_or_else(|| host.undefined()),
            )),
            Callable::Native(_) => Err(PropError(
                "Rust callbacks cannot be exported as JavaScript functions".into(),
            )),
        }
    }
}

type Completion<R> = Rc<RefCell<Option<Result<R, String>>>>;
type AfterCallback = Option<Box<dyn FnOnce()>>;
type SyncQueue<A, R> = Rc<RefCell<VecDeque<(A, Completion<R>, AfterCallback, Rc<Cell<bool>>)>>>;

pub(crate) struct CallbackGuard(Rc<Cell<bool>>);
impl CallbackGuard {
    pub(crate) fn new() -> Self {
        Self(Rc::new(Cell::new(false)))
    }
    pub(crate) fn cancelled(&self) -> Rc<Cell<bool>> {
        self.0.clone()
    }
}
impl Drop for CallbackGuard {
    fn drop(&mut self) {
        self.0.set(true);
    }
}

#[cfg(not(target_arch = "wasm32"))]
#[class(interface)]
struct CallbackDispatch {
    invoke: Box<dyn Fn()>,
}

#[cfg(not(target_arch = "wasm32"))]
#[class]
impl CallbackDispatch {
    pub fn run(&self) {
        (self.invoke)();
    }
}

enum Synchronous<A, R> {
    Native(Box<dyn Fn(A) -> R>),
    Script {
        callback: Callback<A, R>,
        dispatch: Callback<()>,
        queue: SyncQueue<A, R>,
        original: Rc<dyn CallbackHandle>,
    },
}

/// A handler whose JavaScript return value is read without awaiting a Promise.
/// Decisions made immediately after the callback are sealed before microtasks.
pub struct SyncCallbackProp<A, R = ()>(Rc<Synchronous<A, R>>);

impl<A, R> Clone for SyncCallbackProp<A, R> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}
impl<A, R> PartialEq for SyncCallbackProp<A, R> {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}
impl<A, R> fmt::Debug for SyncCallbackProp<A, R> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SyncCallbackProp")
    }
}
impl<A: CallbackArgs + 'static, R: CallbackRet + 'static> SyncCallbackProp<A, R> {
    /// Make a synchronous native handler.
    pub fn new(handler: impl Fn(A) -> R + 'static) -> Self {
        Self(Rc::new(Synchronous::Native(Box::new(handler))))
    }
    /// Alias for constructing a synchronous native handler.
    pub fn sync(handler: impl Fn(A) -> R + 'static) -> Self {
        Self::new(handler)
    }
    /// Run the handler and decode its immediate return value, without awaiting it.
    pub fn call(&self, args: A) -> Reply<R> {
        self.call_with_after(args, None)
    }
    /// Dispatch while already inside the script caller's synchronous frame.
    pub(crate) fn call_script_now(&self, args: A) -> Option<Result<R, String>> {
        match &*self.0 {
            Synchronous::Script { callback, .. } => Some(callback.call(args)),
            Synchronous::Native(_) => None,
        }
    }
    pub(crate) fn call_with_after(&self, args: A, after: AfterCallback) -> Reply<R> {
        match &*self.0 {
            Synchronous::Native(handler) => {
                let result = handler(args);
                if let Some(after) = after {
                    after();
                }
                Box::pin(async move { Ok(result) })
            }
            Synchronous::Script {
                dispatch, queue, ..
            } => {
                let dispatch = dispatch.clone();
                let queue = queue.clone();
                Box::pin(async move {
                    // A never-polled future must not occupy a queue slot.
                    // A dropped waiting future leaves a cancelled ticket for
                    // its posted dispatcher to consume, preserving FIFO pairs.
                    let guard = CallbackGuard::new();
                    let result: Completion<R> = Rc::default();
                    queue
                        .borrow_mut()
                        .push_back((args, result.clone(), after, guard.cancelled()));
                    dispatch.call_async(()).await?;
                    result
                        .borrow_mut()
                        .take()
                        .unwrap_or_else(|| Err("Synchronous callback was not dispatched".into()))
                })
            }
        }
    }
}
impl<A: CallbackArgs + 'static, R: CallbackRet + 'static> JsValue for SyncCallbackProp<A, R> {
    fn ts_type(types: &mut TsTypes) -> String {
        format!("({})", <Callback<A, R> as Arg>::ts_type(types))
    }
    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        let original = value
            .host()
            .callback(value.raw())
            .ok_or_else(|| value.expected("a function"))?;
        let callback = <Callback<A, R> as Arg>::from_js(value)?;
        let queue: SyncQueue<A, R> = Rc::default();
        let pending = queue.clone();
        let queued_callback = callback.clone();
        let invoke: Box<dyn Fn()> = Box::new(move || {
            let item = pending.borrow_mut().pop_front();
            if let Some((args, result, after, cancelled)) = item {
                if cancelled.get() {
                    return;
                }
                let called = queued_callback.call(args);
                // Run while still in the native call frame: a Promise
                // microtask must not change the already-made decision.
                if let Some(after) = after {
                    after();
                }
                *result.borrow_mut() = Some(called);
            }
        });
        #[cfg(not(target_arch = "wasm32"))]
        let bound = {
            use nsh_core::element::{Instance, Ret};
            let trampoline = Instance::new(CallbackDispatch { invoke }).into_js(value.host())?;
            trampoline
                .get()
                .field("run")?
                .get()
                .invoke("bind", &[trampoline.get()])?
        };
        #[cfg(target_arch = "wasm32")]
        let bound = JsOwned::new(value.host(), value.host().new_function(invoke)?);
        let dispatch = <Callback<()> as Arg>::from_js(bound.get())?;
        Ok(Self(Rc::new(Synchronous::Script {
            callback,
            dispatch,
            queue,
            original,
        })))
    }
    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        match &*self.0 {
            Synchronous::Script { original, .. } => original
                .value(host)
                .map(|raw| JsOwned::new(host, raw))
                .ok_or_else(|| PropError("Callback's JavaScript host has stopped".into())),
            Synchronous::Native(_) => Err(PropError(
                "Rust callback cannot be exported as a JavaScript function".into(),
            )),
        }
    }
}

/// Routes a call from a JavaScript class method back to the component owner.
/// Disposing the owner cancels both queued work and future calls.
pub(crate) struct UiCommand<T>(Rc<dyn Fn(T)>);
impl<T> Clone for UiCommand<T> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}
impl<T> PartialEq for UiCommand<T> {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}
impl<T> fmt::Debug for UiCommand<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("UiCommand")
    }
}
impl<T: 'static> UiCommand<T> {
    pub(crate) fn new(run: impl Fn(T) + 'static) -> Self {
        use std::task::{Poll, Waker};
        let queue = Rc::new(RefCell::new(Some((VecDeque::<T>::new(), None::<Waker>))));
        let pending = queue.clone();
        nsh_core::element::cleanup(move || {
            pending.borrow_mut().take();
        });
        let receiver = queue.clone();
        nsh_core::element::spawn(async move {
            while let Some(value) = std::future::poll_fn(|cx| {
                let mut state = receiver.borrow_mut();
                let Some((items, waker)) = state.as_mut() else {
                    return Poll::Ready(None);
                };
                if let Some(value) = items.pop_front() {
                    return Poll::Ready(Some(value));
                }
                *waker = Some(cx.waker().clone());
                Poll::Pending
            })
            .await
            {
                run(value);
            }
        });
        Self(Rc::new(move |value| {
            let wake = queue.borrow_mut().as_mut().and_then(|(items, waker)| {
                items.push_back(value);
                waker.take()
            });
            if let Some(waker) = wake {
                waker.wake();
            }
        }))
    }
    pub(crate) fn send(&self, value: T) {
        (self.0)(value);
    }
}
