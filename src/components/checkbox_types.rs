use super::{
    action_lifecycle::Cancellation,
    callback::{CallbackProp, SyncCallbackProp},
};
use nsh_core::{
    element::{
        Arg, Class, Instance, JsHost, JsIn, JsOwned, JsValue, PropError, Ret, Settles, TsTypes,
    },
    prelude::*,
};
use std::{fmt, future::Future};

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
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum InputStatusType {
    Warning,
    #[default]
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

mod events {
    use super::*;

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
    #[class]
    pub struct CheckboxChangeEvent {
        pub target: Instance<CheckboxEventTarget>,
        pub cancellation: Cancellation,
    }

    #[class]
    impl CheckboxChangeEvent {
        /// Cancels the action following onChange, without undoing caller state.
        pub fn prevent_default(&self) {
            self.cancellation.prevent();
        }
        /// Whether preventDefault has been called, including after dispatch.
        #[getter]
        pub fn default_prevented(&self) -> bool {
            self.cancellation.is_prevented()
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
            cancellation: Cancellation::default(),
        }))
    }
    pub fn prevent_default(&self) {
        self.0.with(|event| event.cancellation.prevent());
    }
    pub fn default_prevented(&self) -> bool {
        self.0.with(|event| event.cancellation.is_prevented())
    }
    pub(crate) fn seal_action(&self) {
        self.0.with(|event| event.cancellation.seal());
    }
    pub(crate) fn seal_callback(&self) -> Box<dyn FnOnce()> {
        let event = self.clone();
        Box::new(move || event.seal_action())
    }
    pub(crate) fn action_prevented(&self) -> bool {
        self.0
            .with(|event| event.cancellation.is_action_prevented())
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

pub(crate) fn register_checkbox_types(registry: &mut Registry) {
    registry
        .class::<events::CheckboxChangeEvent>()
        .class::<events::CheckboxFocusEvent>()
        .register::<super::indicator::NativeIndicatorProvider>();
}

/// The onChange callback, called before changeAction.
#[derive(Clone, PartialEq)]
pub struct CheckboxChangeHandler(SyncCallbackProp<(bool, CheckboxChangeEvent)>);

impl CheckboxChangeHandler {
    pub fn new(handler: impl Fn(bool, CheckboxChangeEvent) + 'static) -> Self {
        Self(SyncCallbackProp::new(move |(checked, event)| {
            handler(checked, event)
        }))
    }
    pub async fn call(&self, checked: bool, event: CheckboxChangeEvent) -> Result<(), String> {
        let seal = event.seal_callback();
        self.0.call_with_after((checked, event), Some(seal)).await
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
        <SyncCallbackProp<_, _> as JsValue>::from_js(value).map(Self)
    }
    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        self.0.to_js(host)
    }
}

/// A change action whose completion restores controlled rendering, including
/// when the action throws or its Promise rejects.
#[derive(Clone, PartialEq)]
pub struct CheckboxChangeAction(CallbackProp<(bool, CheckboxChangeEvent), Settles>);

impl CheckboxChangeAction {
    pub fn new<F: Future<Output = Result<(), String>> + 'static>(
        action: impl Fn(bool, CheckboxChangeEvent) -> F + 'static,
    ) -> Self {
        Self(CallbackProp::new(move |(checked, event)| {
            let fut = action(checked, event);
            async move { fut.await.map(|()| Settles) }
        }))
    }
    pub async fn call(&self, checked: bool, event: CheckboxChangeEvent) -> Result<(), String> {
        self.0.call((checked, event)).await.map(|_| ())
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
        <CallbackProp<_, _> as JsValue>::from_js(value).map(Self)
    }
    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        self.0.to_js(host)
    }
}

/// Receives the focus and blur events delivered by the native platform.
#[derive(Clone, PartialEq)]
pub struct CheckboxFocusHandler(SyncCallbackProp<CheckboxFocusEvent>);

impl CheckboxFocusHandler {
    pub fn new(handler: impl Fn(CheckboxFocusEvent) + 'static) -> Self {
        Self(SyncCallbackProp::new(handler))
    }
    pub async fn call(&self, event: CheckboxFocusEvent) -> Result<(), String> {
        self.0.call(event).await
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
        <SyncCallbackProp<_, _> as JsValue>::from_js(value).map(Self)
    }
    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        self.0.to_js(host)
    }
}

macro_rules! callback_debug {
    ($($name:ident),*) => {$(
        impl fmt::Debug for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(stringify!($name))
            }
        }
    )*};
}
callback_debug!(
    CheckboxChangeHandler,
    CheckboxChangeAction,
    CheckboxFocusHandler
);
