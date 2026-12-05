//! Publish a mounted component handle through callback and mutable object refs.
use super::node_content::{RetainedJsValue, retain_js_value};
use crate::CallbackProp;
use nsh_core::{
    element::{Class, Instance, JsHost, JsIn, JsKind, JsOwned, PropError, Ret, TsTypes},
    prelude::*,
};

struct RefUpdate<C: Class> {
    object: Option<RetainedJsValue>,
    handle: Option<Instance<C>>,
}
impl<C: Class> JsValue for RefUpdate<C> {
    fn ts_type(t: &mut TsTypes) -> String {
        format!("{} | null", t.class(C::DEF))
    }
    fn from_js(v: JsIn<'_>) -> Result<Self, PropError> {
        Err(v.expected("a mounted ref update"))
    }
    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        let handle = self.handle.clone().into_js(host)?;
        if let Some(object) = &self.object {
            host.set_field(
                object.to_js(host)?.get().raw(),
                "current",
                handle.into_raw(),
            )?;
            Ok(JsOwned::new(host, host.undefined()))
        } else {
            Ok(handle)
        }
    }
}
pub struct ControlRef<C: Class> {
    source: RetainedJsValue,
    object: bool,
    handler: CallbackProp<RefUpdate<C>>,
}
impl<C: Class> Clone for ControlRef<C> {
    fn clone(&self) -> Self {
        Self {
            source: self.source.clone(),
            object: self.object,
            handler: self.handler.clone(),
        }
    }
}
impl<C: Class> PartialEq for ControlRef<C> {
    fn eq(&self, other: &Self) -> bool {
        self.source == other.source
    }
}
impl<C: Class> std::fmt::Debug for ControlRef<C> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("ControlRef").field(&self.source).finish()
    }
}
impl<C: Class> JsValue for ControlRef<C> {
    fn ts_type(t: &mut TsTypes) -> String {
        let handle = t.class(C::DEF);
        format!("((handle: {handle} | null) => void) | {{ current: {handle} | null }}")
    }
    fn from_js(v: JsIn<'_>) -> Result<Self, PropError> {
        let source = retain_js_value(v)?;
        let object = v.kind() == JsKind::Object;
        let handler = match v.kind() {
            JsKind::Function => CallbackProp::from_js(v)?,
            JsKind::Object => {
                let dispatch = JsOwned::new(v.host(), v.host().new_function(Box::new(|| {}))?);
                CallbackProp::from_js(dispatch.get())?
            }
            _ => return Err(v.expected("a callback or mutable ref object")),
        };
        Ok(Self {
            source,
            object,
            handler,
        })
    }
    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        self.source.to_js(host)
    }
}
impl<C: Class> ControlRef<C> {
    pub(super) fn attach(&self, handle: Option<Instance<C>>) {
        // Posting queues the write now, including the null write during cleanup.
        drop(self.handler.call(RefUpdate {
            object: self.object.then(|| self.source.clone()),
            handle,
        }));
    }
    pub(super) fn install(prop: Prop<Option<Self>>, make: impl Fn() -> C + 'static) {
        effect(move || {
            if let Some(target) = prop.get() {
                target.attach(Some(Instance::new(make())));
                cleanup(move || target.attach(None));
            }
        });
    }
}
