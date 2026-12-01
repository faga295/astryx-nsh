use crate::NodeContent;
use nsh_core::{NodeId, element::locale, prelude::*};

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum ChatDensity {
    Compact,
    #[default]
    Balanced,
    Spacious,
}
impl JsValue for ChatDensity {
    fn ts_type(t: &mut nsh_core::element::TsTypes) -> String {
        t.declare("ChatComposerDensity", |_| {
            "export type ChatComposerDensity = ChatDensity;".into()
        });
        t.declare("ChatDensity", |_| {
            "export type ChatDensity = 'compact' | 'balanced' | 'spacious';".into()
        })
    }
    fn from_js(v: nsh_core::element::JsIn<'_>) -> Result<Self, nsh_core::element::PropError> {
        match String::from_js(v)?.as_str() {
            "compact" => Ok(Self::Compact),
            "balanced" => Ok(Self::Balanced),
            "spacious" => Ok(Self::Spacious),
            _ => Err(v.expected("compact, balanced or spacious")),
        }
    }
    fn to_js<'a>(
        &self,
        h: &'a dyn nsh_core::element::JsHost,
    ) -> Result<nsh_core::element::JsOwned<'a>, nsh_core::element::PropError> {
        let name = match self {
            Self::Compact => "compact",
            Self::Balanced => "balanced",
            Self::Spacious => "spacious",
        };
        String::from(name).to_js(h)
    }
}
impl ChatDensity {
    pub(crate) fn spacing(self, compact: f32, balanced: f32, spacious: f32) -> Points {
        px(match self {
            Self::Compact => compact,
            Self::Balanced => balanced,
            Self::Spacious => spacious,
        })
    }
}

pub(crate) fn words(en: &'static str, zh: &'static str) -> &'static str {
    if locale().language() == "zh" { zh } else { en }
}

pub(crate) fn visible(content: &NodeContent) -> bool {
    match content {
        NodeContent::Empty | NodeContent::Bool(_) => false,
        NodeContent::Text(s) => !s.is_empty(),
        NodeContent::List(items) => items.iter().any(visible),
        _ => true,
    }
}

pub(crate) fn slot(prop: Prop<Option<NodeContent>>, host: NodeId, key: &'static str) -> AnyElement {
    dynamic(move || prop.get().filter(visible).map(|c| c.render(host, key)))
}

pub(crate) fn content_or_empty(
    content: Prop<NodeContent>,
    empty: Prop<Option<NodeContent>>,
    host: NodeId,
) -> AnyElement {
    dynamic(move || {
        let value = content.get();
        if visible(&value) {
            value.render(host, "children")
        } else {
            empty.get().unwrap_or_default().render(host, "emptyState")
        }
    })
}

macro_rules! chat_children {
    ($($element:ident),+ $(,)?) => {$(
        impl $element {
            /// Append content in reading order.
            pub fn child(mut self, child: impl IntoElement) -> Self {
                let previous = self.0.__props_mut().children;
                let child = NodeContent::element(child);
                self.children(move || NodeContent::List(vec![previous.get(), child.clone()]))
            }
        }
    )+};
}
pub(crate) use chat_children;

/// An action required by an upstream component's TSX declaration.
/// NSH constructs Rust props before applying their setters.
#[derive(Clone, Debug, PartialEq)]
pub struct ChatRequiredHandler<A>(Option<crate::SyncCallbackProp<A>>);
impl<A> Default for ChatRequiredHandler<A> {
    fn default() -> Self {
        Self(None)
    }
}
impl<A: nsh_core::element::CallbackArgs + 'static> ChatRequiredHandler<A> {
    pub fn new(f: impl Fn(A) + 'static) -> Self {
        Self(Some(crate::SyncCallbackProp::new(f)))
    }
    pub(crate) fn call(&self, args: A, after: impl FnOnce() + 'static) {
        if let Some(handler) = &self.0 {
            let reply = handler.call(args);
            spawn(async move {
                let _ = reply.await;
                after();
            });
        } else {
            after();
        }
    }
}
impl<A: nsh_core::element::CallbackArgs + 'static> JsValue for ChatRequiredHandler<A> {
    fn ts_type(t: &mut nsh_core::element::TsTypes) -> String {
        crate::SyncCallbackProp::<A>::ts_type(t)
    }
    fn from_js(v: nsh_core::element::JsIn<'_>) -> Result<Self, nsh_core::element::PropError> {
        crate::SyncCallbackProp::from_js(v).map(|f| Self(Some(f)))
    }
    fn to_js<'a>(
        &self,
        h: &'a dyn nsh_core::element::JsHost,
    ) -> Result<nsh_core::element::JsOwned<'a>, nsh_core::element::PropError> {
        match &self.0 {
            Some(f) => f.to_js(h),
            None => Ok(nsh_core::element::JsOwned::new(h, h.undefined())),
        }
    }
}
