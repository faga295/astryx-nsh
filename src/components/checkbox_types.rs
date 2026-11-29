//! Values and callback bridges shared by Rust and TSX CheckboxInput callers.

use super::callback::CallbackGuard;
use nsh_core::{
    element::{
        Arg, CallbackArgs, CallbackHandle, Class, Instance, JsHost, JsIn, JsOwned, JsValue,
        PropError, Ret, Settles, TsTypes,
    },
    prelude::*,
};
use std::{
    cell::{Cell, RefCell},
    collections::VecDeque,
    fmt,
    future::Future,
    pin::Pin,
    rc::Rc,
};

/// The controlled value of a CheckboxInput.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum CheckboxValue {
    #[default]
    Unchecked,
    Checked,
    Indeterminate,
}

impl From<bool> for CheckboxValue {
    fn from(value: bool) -> Self {
        if value {
            Self::Checked
        } else {
            Self::Unchecked
        }
    }
}

impl CheckboxValue {
    /// The boolean requested by activating this value.
    pub fn next_checked(self) -> bool {
        self != Self::Checked
    }
}

impl JsValue for CheckboxValue {
    fn ts_type(types: &mut TsTypes) -> String {
        types.declare("CheckboxValue", |_| {
            "export type CheckboxValue = boolean | 'indeterminate';".into()
        })
    }
    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        if let Some(value) = value.as_bool() {
            return Ok(value.into());
        }
        if value.as_string().as_deref() == Some("indeterminate") {
            return Ok(Self::Indeterminate);
        }
        Err(value.expected("a boolean or 'indeterminate'"))
    }
    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        match self {
            Self::Unchecked => false.to_js(host),
            Self::Checked => true.to_js(host),
            Self::Indeterminate => SharedString::from("indeterminate").to_js(host),
        }
    }
}

/// Indicator size: sm is 20 points, md is 24 points.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CheckboxInputSize {
    Sm,
    #[default]
    Md,
}

/// The kind of input validation feedback.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PropEnum)]
pub enum InputStatusType {
    Warning,
    Error,
    Success,
}

/// Validation state and an optional message below the field.
#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct InputStatus {
    pub r#type: InputStatusType,
    pub message: Option<SharedString>,
}

/// A platform-neutral snapshot of the checkbox input that emitted an event.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckboxEventTarget {
    pub checked: bool,
    pub indeterminate: bool,
    pub name: SharedString,
    /// The native checkbox form value, matching HTML's default value.
    pub value: SharedString,
}

impl CheckboxEventTarget {
    fn new(value: CheckboxValue, name: Option<SharedString>) -> Self {
        Self {
            checked: value == CheckboxValue::Checked,
            indeterminate: value == CheckboxValue::Indeterminate,
            name: name.unwrap_or_default(),
            value: "on".into(),
        }
    }
}

// The wrapper types below keep one Instance for the entire dispatch. Both
// handlers therefore receive the same JS event and the same target object.
mod events {
    use super::*;

    // Internal trampoline; never exposed to app code or referenced by its
    // public declarations. JsHost::wrap builds its class on first use.
    #[cfg(not(target_arch = "wasm32"))]
    #[class(interface)]
    pub struct CheckboxCallbackDispatch {
        pub invoke: Box<dyn Fn()>,
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[class]
    impl CheckboxCallbackDispatch {
        pub fn run(&self) {
            (self.invoke)();
        }
    }

    /// A snapshot of the input. Native Shell has no HTMLInputElement.
    #[class(interface)]
    pub struct CheckboxEventTarget {
        pub snapshot: super::CheckboxEventTarget,
    }

    #[class]
    impl CheckboxEventTarget {
        /// Whether the input snapshot is checked.
        #[getter]
        pub fn checked(&self) -> bool {
            self.snapshot.checked
        }
        /// Whether the input snapshot is mixed.
        #[getter]
        pub fn indeterminate(&self) -> bool {
            self.snapshot.indeterminate
        }
        /// The form field name, empty when no name is attached.
        #[getter]
        pub fn name(&self) -> SharedString {
            self.snapshot.name.clone()
        }
        /// The HTML-compatible form value, on.
        #[getter]
        pub fn value(&self) -> SharedString {
            self.snapshot.value.clone()
        }
    }

    /// A cancellable checkbox change. preventDefault skips changeAction.
    // NSH materializes interface getters as immutable own-property snapshots.
    // This is a class so defaultPrevented stays live after preventDefault().
    #[class]
    pub struct CheckboxChangeEvent {
        pub target: Instance<CheckboxEventTarget>,
        pub prevented: Cell<bool>,
        pub action_prevented: Cell<Option<bool>>,
    }

    #[class]
    impl CheckboxChangeEvent {
        /// Cancels the action following onChange, without undoing caller state.
        pub fn prevent_default(&self) {
            self.prevented.set(true);
        }
        /// Whether preventDefault has been called, including after dispatch.
        #[getter]
        pub fn default_prevented(&self) -> bool {
            self.prevented.get()
        }
        /// The input snapshot for this event.
        #[getter]
        pub fn target(&self) -> Instance<CheckboxEventTarget> {
            self.target.clone()
        }
        /// The same input snapshot as target.
        #[getter]
        pub fn current_target(&self) -> Instance<CheckboxEventTarget> {
            self.target.clone()
        }
    }

    /// Focus information for a native checkbox, with an input snapshot.
    #[class(interface)]
    pub struct CheckboxFocusEvent {
        pub target: Instance<CheckboxEventTarget>,
    }

    #[class]
    impl CheckboxFocusEvent {
        /// The input snapshot for this event.
        #[getter]
        pub fn target(&self) -> Instance<CheckboxEventTarget> {
            self.target.clone()
        }
        /// The same input snapshot as target.
        #[getter]
        pub fn current_target(&self) -> Instance<CheckboxEventTarget> {
            self.target.clone()
        }
    }
}

/// A shared change event. Clones retain cancellation and JS object identity.
#[derive(Clone, Debug)]
pub struct CheckboxChangeEvent(Instance<events::CheckboxChangeEvent>);

impl CheckboxChangeEvent {
    pub fn new(checked: bool, name: Option<SharedString>) -> Self {
        Self(Instance::new(events::CheckboxChangeEvent {
            target: Instance::new(events::CheckboxEventTarget {
                snapshot: CheckboxEventTarget::new(checked.into(), name),
            }),
            prevented: Cell::new(false),
            action_prevented: Cell::new(None),
        }))
    }
    pub fn prevent_default(&self) {
        self.0.with(|event| event.prevented.set(true));
    }
    pub fn default_prevented(&self) -> bool {
        self.0.with(|event| event.prevented.get())
    }
    // Seal while still inside the onChange JS turn. Looking at the live flag
    // after await would let a Promise microtask cancel an already-decided action.
    fn seal_action(&self) {
        self.0
            .with(|event| event.action_prevented.set(Some(event.prevented.get())));
    }
    pub(crate) fn action_prevented(&self) -> bool {
        self.0.with(|event| {
            event
                .action_prevented
                .get()
                .unwrap_or_else(|| event.prevented.get())
        })
    }
    pub fn target(&self) -> CheckboxEventTarget {
        self.0
            .with(|event| event.target.with(|target| target.snapshot.clone()))
    }
}

/// A shared focus event containing the checkbox's current input snapshot.
#[derive(Clone, Debug)]
pub struct CheckboxFocusEvent(Instance<events::CheckboxFocusEvent>);

impl CheckboxFocusEvent {
    pub fn new(value: CheckboxValue, name: Option<SharedString>) -> Self {
        Self(Instance::new(events::CheckboxFocusEvent {
            target: Instance::new(events::CheckboxEventTarget {
                snapshot: CheckboxEventTarget::new(value, name),
            }),
        }))
    }
    pub fn target(&self) -> CheckboxEventTarget {
        self.0
            .with(|event| event.target.with(|target| target.snapshot.clone()))
    }
}

macro_rules! event_value {
    ($name:ident) => {
        impl PartialEq for $name {
            fn eq(&self, other: &Self) -> bool {
                self.0.ptr_eq(&other.0)
            }
        }
        impl JsValue for $name {
            fn ts_type(types: &mut TsTypes) -> String {
                types.class(events::$name::DEF)
            }
            fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
                <Instance<events::$name> as Arg>::from_js(value).map(Self)
            }
            fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
                self.0.clone().into_js(host)
            }
        }
    };
}
event_value!(CheckboxChangeEvent);
event_value!(CheckboxFocusEvent);

/// Register the event interfaces used in CheckboxInput callback signatures.
pub(crate) fn register_checkbox_types(registry: &mut Registry) {
    registry
        .class::<events::CheckboxChangeEvent>()
        .class::<events::CheckboxFocusEvent>();
}

type Completion = Rc<RefCell<Option<Result<(), String>>>>;
type AfterCallback = Option<Box<dyn FnOnce()>>;
type SyncQueue<A> = Rc<RefCell<VecDeque<(A, Completion, AfterCallback, Rc<Cell<bool>>)>>>;

/// Dispatches a void callback in a JS turn, ignoring any returned Promise as
/// React does for onChange/onFocus/onBlur. call_async on the original callback
/// would incorrectly await that Promise before allowing changeAction to run.
struct JsSync<A> {
    dispatch: Callback<()>,
    queue: SyncQueue<A>,
    original: Rc<dyn CallbackHandle>,
}

impl<A: CallbackArgs + 'static> JsSync<A> {
    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        let original = value
            .host()
            .callback(value.raw())
            .ok_or_else(|| value.expected("a function"))?;
        let callback = <Callback<A> as Arg>::from_js(value)?;
        let queue: SyncQueue<A> = Rc::new(RefCell::new(VecDeque::new()));
        let pending = queue.clone();
        let invoke: Box<dyn Fn()> = Box::new(move || {
            let item = pending.borrow_mut().pop_front();
            if let Some((args, result, after, cancelled)) = item {
                if cancelled.get() {
                    return;
                }
                let called = callback.call(args);
                if let Some(after) = after {
                    after();
                }
                *result.borrow_mut() = Some(called);
            }
        });
        // QuickJS requires the context of a class's synchronous call for
        // Callback::call. Bind the native method to enter that context.
        #[cfg(not(target_arch = "wasm32"))]
        let bound = {
            let trampoline =
                Instance::new(events::CheckboxCallbackDispatch { invoke }).into_js(value.host())?;
            trampoline
                .get()
                .field("run")?
                .get()
                .invoke("bind", &[trampoline.get()])?
        };
        // The browser host allows call_now from its function callbacks and
        // does not implement JsHost::invoke (so Function.bind is unavailable).
        #[cfg(target_arch = "wasm32")]
        let bound = JsOwned::new(value.host(), value.host().new_function(invoke)?);
        let dispatch = <Callback<()> as Arg>::from_js(bound.get())?;
        Ok(Self {
            dispatch,
            queue,
            original,
        })
    }
    async fn call(&self, args: A) -> Result<(), String> {
        self.call_with_after(args, None).await
    }
    async fn call_with_after(&self, args: A, after: AfterCallback) -> Result<(), String> {
        let guard = CallbackGuard::new();
        let result = Rc::new(RefCell::new(None));
        self.queue
            .borrow_mut()
            .push_back((args, result.clone(), after, guard.cancelled()));
        // NSH drains JS microtasks before delivering this completion to Rust
        // (nsh-js/src/host.rs:986-1000, run_posted -> run_jobs). Cancellation is sealed
        // above before that drain. The following changeAction still begins in
        // a subsequent bridge turn, unlike React's same-stack invocation.
        self.dispatch.call_async(()).await?;
        result
            .borrow_mut()
            .take()
            .unwrap_or_else(|| Err("Checkbox callback was not dispatched".into()))
    }
    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        self.original
            .value(host)
            .map(|raw| JsOwned::new(host, raw))
            .ok_or_else(|| PropError("Checkbox callback's JS host has stopped".into()))
    }
}

enum ChangeHandlerKind {
    Rust(Box<dyn Fn(bool, CheckboxChangeEvent)>),
    Js(JsSync<(bool, CheckboxChangeEvent)>),
}

/// The onChange callback, called before changeAction.
#[derive(Clone)]
pub struct CheckboxChangeHandler(Rc<ChangeHandlerKind>);

impl CheckboxChangeHandler {
    pub fn new(handler: impl Fn(bool, CheckboxChangeEvent) + 'static) -> Self {
        Self(Rc::new(ChangeHandlerKind::Rust(Box::new(handler))))
    }
    pub async fn call(&self, checked: bool, event: CheckboxChangeEvent) -> Result<(), String> {
        match &*self.0 {
            ChangeHandlerKind::Rust(handler) => {
                handler(checked, event.clone());
                event.seal_action();
                Ok(())
            }
            ChangeHandlerKind::Js(handler) => {
                let decision = event.clone();
                handler
                    .call_with_after(
                        (checked, event),
                        Some(Box::new(move || decision.seal_action())),
                    )
                    .await
            }
        }
    }
}

impl JsValue for CheckboxChangeHandler {
    fn ts_type(types: &mut TsTypes) -> String {
        format!(
            "((checked: boolean, event: {}) => void)",
            <CheckboxChangeEvent as JsValue>::ts_type(types)
        )
    }
    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        Ok(Self(Rc::new(ChangeHandlerKind::Js(JsSync::from_js(
            value,
        )?))))
    }
    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        match &*self.0 {
            ChangeHandlerKind::Js(handler) => handler.to_js(host),
            _ => Err(PropError(
                "Rust checkbox callbacks cannot be exported as JS functions".into(),
            )),
        }
    }
}

type ActionFuture = Pin<Box<dyn Future<Output = Result<(), String>>>>;
enum ChangeActionKind {
    Rust(Box<dyn Fn(bool, CheckboxChangeEvent) -> ActionFuture>),
    Js {
        callback: Callback<(bool, CheckboxChangeEvent), Settles>,
        original: Rc<dyn CallbackHandle>,
    },
}

/// A change action whose completion restores controlled rendering, including
/// when the action throws or its Promise rejects.
#[derive(Clone)]
pub struct CheckboxChangeAction(Rc<ChangeActionKind>);

impl CheckboxChangeAction {
    pub fn new<F: Future<Output = Result<(), String>> + 'static>(
        action: impl Fn(bool, CheckboxChangeEvent) -> F + 'static,
    ) -> Self {
        Self(Rc::new(ChangeActionKind::Rust(Box::new(
            move |checked, event| Box::pin(action(checked, event)),
        ))))
    }
    pub async fn call(&self, checked: bool, event: CheckboxChangeEvent) -> Result<(), String> {
        match &*self.0 {
            ChangeActionKind::Rust(action) => action(checked, event).await,
            ChangeActionKind::Js { callback, .. } => {
                callback.call_async((checked, event)).await.map(|_| ())
            }
        }
    }
}

impl JsValue for CheckboxChangeAction {
    fn ts_type(types: &mut TsTypes) -> String {
        format!(
            "((checked: boolean, event: {}) => void | Promise<void>)",
            <CheckboxChangeEvent as JsValue>::ts_type(types)
        )
    }
    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        let original = value
            .host()
            .callback(value.raw())
            .ok_or_else(|| value.expected("a function"))?;
        Ok(Self(Rc::new(ChangeActionKind::Js {
            callback: <Callback<(bool, CheckboxChangeEvent), Settles> as Arg>::from_js(value)?,
            original,
        })))
    }
    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        match &*self.0 {
            ChangeActionKind::Js { original, .. } => original
                .value(host)
                .map(|raw| JsOwned::new(host, raw))
                .ok_or_else(|| PropError("Checkbox callback's JS host has stopped".into())),
            _ => Err(PropError(
                "Rust checkbox callbacks cannot be exported as JS functions".into(),
            )),
        }
    }
}

enum FocusHandlerKind {
    Rust(Box<dyn Fn(CheckboxFocusEvent)>),
    Js(JsSync<CheckboxFocusEvent>),
}

/// Receives the focus and blur events delivered by the native platform.
#[derive(Clone)]
pub struct CheckboxFocusHandler(Rc<FocusHandlerKind>);

impl CheckboxFocusHandler {
    pub fn new(handler: impl Fn(CheckboxFocusEvent) + 'static) -> Self {
        Self(Rc::new(FocusHandlerKind::Rust(Box::new(handler))))
    }
    pub async fn call(&self, event: CheckboxFocusEvent) -> Result<(), String> {
        match &*self.0 {
            FocusHandlerKind::Rust(handler) => {
                handler(event);
                Ok(())
            }
            FocusHandlerKind::Js(handler) => handler.call(event).await,
        }
    }
}

impl JsValue for CheckboxFocusHandler {
    fn ts_type(types: &mut TsTypes) -> String {
        format!(
            "((event: {}) => void)",
            <CheckboxFocusEvent as JsValue>::ts_type(types)
        )
    }
    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        Ok(Self(Rc::new(FocusHandlerKind::Js(JsSync::from_js(value)?))))
    }
    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        match &*self.0 {
            FocusHandlerKind::Js(handler) => handler.to_js(host),
            _ => Err(PropError(
                "Rust checkbox callbacks cannot be exported as JS functions".into(),
            )),
        }
    }
}

macro_rules! callback_traits {
    ($($name:ident),*) => {$(
        impl PartialEq for $name { fn eq(&self, other: &Self) -> bool { Rc::ptr_eq(&self.0, &other.0) } }
        impl fmt::Debug for $name { fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { f.write_str(stringify!($name)) } }
    )*};
}
callback_traits!(
    CheckboxChangeHandler,
    CheckboxChangeAction,
    CheckboxFocusHandler
);
