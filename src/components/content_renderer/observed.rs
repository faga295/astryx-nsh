//! The render function runs under a JS observation. Fields read in nested JSX
//! keep their own subscriptions; fields read eagerly invalidate the outer call.
use super::{ContentRenderer, NativeRendererBridge, RetainedJsValue};
use crate::components::js_method::invoke;
use nsh_core::{
    NodeId,
    element::{
        CallbackHandle, Instance, JsCall, JsHost, JsIn, JsOwned, JsRaw, PropError, Ret, TsTypes,
    },
    prelude::*,
};

use std::rc::Rc;

struct ObserverBridge(Rc<dyn CallbackHandle>);

pub(super) fn bridge(callback: Rc<dyn CallbackHandle>) -> Rc<dyn CallbackHandle> {
    Rc::new(ObserverBridge(callback))
}

impl CallbackHandle for ObserverBridge {
    fn post(&self, call: JsCall) {
        self.0.post(call)
    }

    fn call_now(&self, call: JsCall) {
        self.0.call_now(call)
    }

    fn value(&self, host: &dyn JsHost) -> Option<JsRaw> {
        let bridge = Instance::new(NativeRendererBridge).into_js(host).ok()?;
        bridge
            .get()
            .field("constructor")
            .ok()?
            .get()
            .field("observe")
            .ok()
            .map(JsOwned::into_raw)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct ObservedRenderer<T>(ContentRenderer<T>);

impl<T: JsValue> JsValue for ObservedRenderer<T> {
    fn ts_type(types: &mut TsTypes) -> String {
        <ContentRenderer<T> as JsValue>::ts_type(types)
    }
    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        ContentRenderer::from_js(value).map(Self)
    }
    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        self.0.to_js(host)
    }
}
impl<T: JsValue + PartialEq + Clone + 'static> ObservedRenderer<T> {
    pub(crate) fn render(&self, host: NodeId, key: &str, value: T) -> AnyElement {
        self.0.render_observed(host, key.to_owned(), value)
    }
}

pub(crate) struct ObservedField(pub(super) RetainedJsValue, pub(super) String);
impl Ret for ObservedField {
    fn ts_type(_: &mut TsTypes) -> String {
        "unknown".into()
    }
    fn into_js<'a>(self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        let props = self.0.to_js(host)?;
        let appearance = props.get().field("__astryxArgument")?;
        appearance.get().field(&self.1)
    }
}

pub(crate) struct ObservedCall(pub(super) RetainedJsValue);
impl Ret for ObservedCall {
    fn ts_type(_: &mut TsTypes) -> String {
        "() => JSX.Element".into()
    }
    fn into_js<'a>(self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        let instance = Instance::new(NativeRendererBridge).into_js(host)?;
        let bridge = instance.get().field("constructor")?;
        let props = self.0.to_js(host)?;
        let call = JsOwned::new(host, host.new_object()?);
        for name in [
            "__astryxRenderer",
            "__astryxSink",
            "__astryxFields",
            "__astryxByValue",
            "__astryxPair",
        ] {
            host.set_field(call.get().raw(), name, props.get().field(name)?.into_raw())?;
        }
        let appearance = props.get().field("__astryxArgument")?;
        let argument = if appearance.get().is_nullish() {
            JsOwned::new(host, host.null())
        } else {
            let object = JsOwned::new(host, host.new_object()?);
            let constructor = object.get().field("constructor")?;
            let descriptors = JsOwned::new(host, host.new_object()?);
            let field = bridge.get().field("observedField")?;
            for key in appearance.get().keys()? {
                let descriptor = JsOwned::new(host, host.new_object()?);
                let getter = invoke(
                    field.get(),
                    "bind",
                    vec![
                        JsOwned::new(host, host.undefined()),
                        self.0.to_js(host)?,
                        key.to_js(host)?,
                    ],
                )?;
                host.set_field(descriptor.get().raw(), "get", getter.into_raw())?;
                host.set_field(descriptor.get().raw(), "enumerable", host.new_bool(true))?;
                host.set_field(descriptors.get().raw(), &key, descriptor.into_raw())?;
            }
            invoke(
                constructor.get(),
                "defineProperties",
                vec![object, descriptors],
            )?
        };
        host.set_field(call.get().raw(), "__astryxArgument", argument.into_raw())?;
        let render = bridge.get().field("render")?;
        invoke(
            render.get(),
            "bind",
            vec![JsOwned::new(host, host.undefined()), call],
        )
    }
}
