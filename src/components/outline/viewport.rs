//! Read a scroll viewport's origin through the same ref that receives scroll events.
use crate::CallbackProp;
use nsh_base::ScrollbarTarget;
use nsh_core::{
    NodeId,
    element::{JsHost, JsIn, JsOwned, PropError, TsTypes},
    prelude::*,
};

#[derive(Clone, Debug, Default)]
pub struct OutlineScrollContainer {
    target: ScrollbarTarget,
    measure: Option<CallbackProp<(), serde_json::Value>>,
}

impl PartialEq for OutlineScrollContainer {
    fn eq(&self, other: &Self) -> bool {
        self.target == other.target
    }
}

impl From<ElementRef> for OutlineScrollContainer {
    fn from(element: ElementRef) -> Self {
        Self {
            target: element.into(),
            measure: None,
        }
    }
}

impl OutlineScrollContainer {
    pub(super) fn node(&self) -> Option<NodeId> {
        self.target.node()
    }

    pub(super) async fn page_y(&self) -> Option<f32> {
        match self.target {
            ScrollbarTarget::Ref(element) => element.measure().await.map(|m| m.page.y.0),
            ScrollbarTarget::Node(_) => self
                .measure
                .as_ref()?
                .call(())
                .await
                .ok()?
                .pointer("/pagePosition/y")?
                .as_f64()
                .map(|y| y as f32),
            ScrollbarTarget::None => None,
        }
    }
}

impl JsValue for OutlineScrollContainer {
    fn ts_type(types: &mut TsTypes) -> String {
        ScrollbarTarget::ts_type(types)
    }

    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        let target = ScrollbarTarget::from_js(value)?;
        if target == ScrollbarTarget::None {
            return Ok(Self::default());
        }
        let host = value.host();
        let method = value.field("measure")?;
        let bound =
            crate::components::js_method::invoke(method.get(), "bind", vec![target.to_js(host)?])?;
        Ok(Self {
            target,
            measure: Some(CallbackProp::from_js(bound.get())?),
        })
    }

    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        self.target.to_js(host)
    }
}
