//! Native and JavaScript content held inside object-valued component props.

use super::callback::CallbackProp;
use nsh_core::{
    NodeId,
    element::{
        CallbackHandle, Instance, IntoChild, JsHost, JsIn, JsKind, JsOwned, PropError, Renderer,
        Ret, TsTypes,
    },
    prelude::*,
};
use std::{
    cell::{Cell, RefCell},
    fmt,
    rc::{Rc, Weak},
};

struct RetainedInner {
    id: u64,
    handle: Rc<dyn CallbackHandle>,
    content_renderer: RefCell<Option<Rc<dyn CallbackHandle>>>,
}

thread_local! {
    // Weak entries neither keep JS objects alive nor outlive their owners.
    // Each native JS engine runs its callbacks on its own engine thread.
    static RETAINED: RefCell<Vec<Weak<RetainedInner>>> = const { RefCell::new(Vec::new()) };
    static NEXT_ID: Cell<u64> = const { Cell::new(1) };
}

/// An identity-preserving reference, including on hosts that return a fresh
/// CallbackHandle each time the same JavaScript function is decoded.
#[derive(Clone)]
#[doc(hidden)]
pub struct RetainedJsValue(Rc<RetainedInner>);

impl fmt::Debug for RetainedJsValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("RetainedJsValue")
            .field(&self.identity())
            .finish()
    }
}
impl PartialEq for RetainedJsValue {
    fn eq(&self, other: &Self) -> bool {
        self.0.id == other.0.id
    }
}

impl JsValue for RetainedJsValue {
    fn ts_type(_: &mut TsTypes) -> String {
        "JSX.Element".into()
    }
    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        retain_js_value(value)
    }
    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        self.to_js(host)
    }
}

#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct NativeContentPayload {
    content: RetainedJsValue,
}

/// Internal bridge that returns retained content to the JavaScript renderer.
/// Registered-class return values are supported by native and Web hosts.
#[class]
#[doc(hidden)]
pub struct NativeContentBridge;

#[class]
impl NativeContentBridge {
    /// Return the original content with its JavaScript identity intact.
    pub fn render(props: NativeContentPayload) -> RetainedJsValue {
        props.content
    }
}

pub(crate) fn retain_js_value(value: JsIn<'_>) -> Result<RetainedJsValue, PropError> {
    let host = value.host();
    let handle = host
        .retain(value.raw())
        .ok_or_else(|| value.expected("retained JavaScript content"))?;
    RETAINED.with(|entries| {
        let mut entries = entries.borrow_mut();
        entries.retain(|entry| entry.strong_count() != 0);
        for entry in entries.iter().filter_map(Weak::upgrade) {
            // Browser hosts intern handles; QuickJS exposes Object.is through
            // same_value. Raw handle bits are never treated as object identity.
            let same = Rc::ptr_eq(&entry.handle, &handle)
                || entry.handle.value(host).is_some_and(|raw| {
                    let previous = JsOwned::new(host, raw);
                    host.same_value(previous.get().raw(), value.raw())
                });
            if same {
                return Ok(RetainedJsValue(entry));
            }
        }
        let id = NEXT_ID.with(|next| {
            let id = next.get();
            next.set(id + 1);
            id
        });
        let retained = Rc::new(RetainedInner {
            id,
            handle,
            content_renderer: RefCell::new(None),
        });
        entries.push(Rc::downgrade(&retained));
        Ok(RetainedJsValue(retained))
    })
}

impl RetainedJsValue {
    pub(crate) fn identity(&self) -> u64 {
        self.0.id
    }
    pub(crate) fn handle(&self) -> Rc<dyn CallbackHandle> {
        self.0.handle.clone()
    }
    pub(crate) fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        self.0
            .handle
            .value(host)
            .map(|raw| JsOwned::new(host, raw))
            .ok_or_else(|| PropError("Content belongs to an unavailable JavaScript host".into()))
    }

    fn content_renderer(&self, host: &dyn JsHost) -> Result<Rc<dyn CallbackHandle>, PropError> {
        if let Some(renderer) = self.0.content_renderer.borrow().as_ref() {
            return Ok(renderer.clone());
        }
        let bridge = Instance::new(NativeContentBridge).into_js(host)?;
        let constructor = bridge.get().field("constructor")?;
        let bound = constructor.get().field("render")?;
        let renderer = host
            .callback(bound.get().raw())
            .ok_or_else(|| bound.get().expected("NativeContentBridge.render"))?;
        self.0.content_renderer.replace(Some(renderer.clone()));
        Ok(renderer)
    }
}

/// Text, numbers, arrays or native elements inside component option objects.
/// JavaScript elements retain their identity and are mounted by NSH's renderer
/// bridge, so their event handlers, reactive state and cleanup remain intact.
#[derive(Clone, Default)]
pub enum NodeContent {
    Text(SharedString),
    Number(f64),
    Bool(bool),
    List(Vec<Self>),
    #[default]
    Empty,
    #[doc(hidden)]
    Native(Rc<dyn Fn() -> AnyElement>),
    #[doc(hidden)]
    Script(ScriptContent),
}

#[doc(hidden)]
#[derive(Clone)]
pub struct ScriptContent {
    value: RetainedJsValue,
    renderer: Rc<dyn CallbackHandle>,
    is_function: bool,
    node_id: Option<NodeId>,
    focus: Option<CallbackProp>,
    host: Option<NodeId>,
    key_prefix: Option<SharedString>,
}

#[derive(Clone, Debug, PartialEq, Props)]
struct ScriptSlotProps {
    host: Prop<NodeId>,
    render_key: Prop<SharedString>,
    content: Prop<Option<NodeContent>>,
}

#[component]
fn ScriptSlot(props: ScriptSlotProps) -> impl IntoElement {
    let Some(NodeContent::Script(content)) = props.content.get_untracked() else {
        unreachable!("ScriptSlot requires NodeContent::Script");
    };
    Renderer::__js_fn(
        "nestedContent",
        props.host.get_untracked(),
        content.renderer.clone(),
    )
    .render(
        props.render_key.get_untracked().to_string(),
        NativeContentPayload {
            content: content.value.clone(),
        },
    )
}

impl fmt::Debug for NodeContent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Text(value) => value.fmt(f),
            Self::Number(value) => value.fmt(f),
            Self::Bool(value) => value.fmt(f),
            Self::List(values) => values.fmt(f),
            Self::Empty => f.write_str("Empty"),
            Self::Native(_) => f.write_str("NativeContent"),
            Self::Script(value) => value.value.fmt(f),
        }
    }
}
impl PartialEq for NodeContent {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Text(a), Self::Text(b)) => a == b,
            (Self::Number(a), Self::Number(b)) => a == b,
            (Self::Bool(a), Self::Bool(b)) => a == b,
            (Self::List(a), Self::List(b)) => a == b,
            (Self::Empty, Self::Empty) => true,
            (Self::Native(a), Self::Native(b)) => Rc::ptr_eq(a, b),
            (Self::Script(a), Self::Script(b)) => {
                a.value == b.value && a.host == b.host && a.key_prefix == b.key_prefix
            }
            _ => false,
        }
    }
}
impl From<&str> for NodeContent {
    fn from(value: &str) -> Self {
        Self::Text(value.to_owned().into())
    }
}
impl From<String> for NodeContent {
    fn from(value: String) -> Self {
        Self::Text(value.into())
    }
}
impl From<SharedString> for NodeContent {
    fn from(value: SharedString) -> Self {
        Self::Text(value)
    }
}
impl From<f64> for NodeContent {
    fn from(value: f64) -> Self {
        Self::Number(value)
    }
}
impl From<bool> for NodeContent {
    fn from(value: bool) -> Self {
        Self::Bool(value)
    }
}

impl NodeContent {
    pub(crate) fn node_id(&self) -> Option<NodeId> {
        match self {
            Self::Script(content) => content.node_id,
            _ => None,
        }
    }
    pub(crate) fn focus_callback(&self) -> Option<CallbackProp> {
        match self {
            Self::Script(content) => content.focus.clone(),
            _ => None,
        }
    }
    pub(crate) fn is_function(&self) -> bool {
        matches!(self, Self::Script(content) if content.is_function)
    }
    /// Bind JS-projected content to the outer host component that owns it,
    /// preserving the outermost host across multi-level forwarding.
    pub(crate) fn with_host(self, host: NodeId) -> Self {
        match self {
            Self::Script(mut content) => {
                content.host.get_or_insert(host);
                Self::Script(content)
            }
            Self::List(items) => {
                Self::List(items.into_iter().map(|item| item.with_host(host)).collect())
            }
            other => other,
        }
    }
    /// Bind JS-projected content to an outer host with a scope prefix so repeated
    /// sibling child components under one host do not collide on slot keys.
    pub(crate) fn with_host_scope(self, host: NodeId, scope: impl Into<SharedString>) -> Self {
        self.bind_scope(host, &scope.into())
    }
    fn bind_scope(self, host: NodeId, scope: &SharedString) -> Self {
        match self {
            Self::Script(mut content) => {
                content.host.get_or_insert(host);
                content.key_prefix = Some(match content.key_prefix {
                    Some(existing) => format!("{existing}:{scope}").into(),
                    None => scope.clone(),
                });
                Self::Script(content)
            }
            Self::List(items) => Self::List(
                items
                    .into_iter()
                    .map(|item| item.bind_scope(host, scope))
                    .collect(),
            ),
            other => other,
        }
    }
    pub(crate) fn forward(prop: Prop<Self>, host: NodeId) -> impl Fn() -> Self + Copy + 'static {
        move || prop.get().with_host(host)
    }
    pub(crate) fn forward_opt(
        prop: Prop<Option<Self>>,
        host: NodeId,
    ) -> impl Fn() -> Option<Self> + Copy + 'static {
        move || prop.get().map(|content| content.with_host(host))
    }
    /// Place a named content input with a styled native wrapper when present.
    pub(crate) fn place(
        content: Prop<Option<Self>>,
        host: NodeId,
        key: &'static str,
        style: impl Fn(View) -> View + 'static,
    ) -> AnyElement {
        dynamic(move || {
            content
                .get()
                .map(|content| style(view().child(content.render(host, key))))
        })
    }
    /// Retain a native element builder as reusable content, like a native slot.
    /// Use `new` when each mount should construct its own component-local state.
    pub fn element(element: impl IntoElement) -> Self {
        let mut nodes = Vec::new();
        element.__push_into(&mut nodes);
        let node = nodes.pop().expect("one element builder");
        Self::new(move || {
            let mut element = view();
            *element.node() = node.clone();
            element
        })
    }
    pub fn new<E: IntoElement>(render: impl Fn() -> E + 'static) -> Self {
        Self::Native(Rc::new(move || render().into_element()))
    }
    pub fn plain_text(&self) -> String {
        match self {
            Self::Text(value) => value.to_string(),
            Self::Number(value) => value.to_string(),
            Self::List(values) => values.iter().map(Self::plain_text).collect(),
            _ => String::new(),
        }
    }
    /// `key` must be unique within this component host's content placements.
    pub fn render(&self, host: NodeId, key: impl Into<String>) -> AnyElement {
        let key = key.into();
        match self {
            Self::Text(value) if value.is_empty() => dynamic(|| ()),
            Self::Text(value) => text(value.clone()).into_element(),
            Self::Number(value) => text(value.to_string()).into_element(),
            Self::Bool(_) | Self::Empty => dynamic(|| ()),
            Self::List(values) => {
                let values = values.clone();
                // A dynamic Region is transparent in its parent's child list;
                // a View would incorrectly stack array children in a column.
                dynamic(move || {
                    values
                        .iter()
                        .enumerate()
                        .map(|(index, value)| value.render(host, format!("{key}:{index}")))
                        .collect::<Vec<_>>()
                })
            }
            Self::Native(render) => render(),
            Self::Script(content) => {
                let host = content.host.unwrap_or(host);
                let render_key: SharedString = match &content.key_prefix {
                    Some(prefix) => format!("{prefix}:{key}:{}", content.value.identity()),
                    None => format!("{key}:{}", content.value.identity()),
                }
                .into();
                script_slot()
                    .key(format!("{host:?}:{render_key}"))
                    .host(host)
                    .render_key(render_key)
                    .content(Some(Self::Script(content.clone())))
                    .into_element()
            }
        }
    }
}

impl JsValue for NodeContent {
    fn ts_type(_: &mut TsTypes) -> String {
        "JSX.Element".into()
    }
    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        match value.kind() {
            JsKind::Undefined | JsKind::Null => Ok(Self::Empty),
            JsKind::String => SharedString::from_js(value).map(Self::Text),
            JsKind::Number => f64::from_js(value).map(Self::Number),
            JsKind::Bool => bool::from_js(value).map(Self::Bool),
            JsKind::Array => Vec::<Self>::from_js(value).map(Self::List),
            JsKind::Object | JsKind::Function => {
                if value.kind() == JsKind::Object && value.host().node(value.raw()).is_none() {
                    return Err(value.expected("a native JSX element"));
                }
                let retained = retain_js_value(value)?;
                let renderer = retained.content_renderer(value.host())?;
                let focus = if value.kind() == JsKind::Object {
                    value
                        .field("focus")
                        .ok()
                        .and_then(|method| method.get().invoke("bind", &[value]).ok())
                        .and_then(|bound| CallbackProp::from_js(bound.get()).ok())
                } else {
                    None
                };
                Ok(Self::Script(ScriptContent {
                    value: retained,
                    renderer,
                    is_function: value.kind() == JsKind::Function,
                    node_id: value.host().node(value.raw()),
                    focus,
                    host: None,
                    key_prefix: None,
                }))
            }
            _ => Err(value.expected("JSX content")),
        }
    }
    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        match self {
            Self::Text(value) => value.to_js(host),
            Self::Number(value) => value.to_js(host),
            Self::Bool(value) => value.to_js(host),
            Self::List(value) => value.to_js(host),
            Self::Empty => Ok(JsOwned::new(host, host.null())),
            Self::Script(value) => value.value.to_js(host),
            Self::Native(_) => Err(PropError(
                "Native content cannot be exported as JavaScript JSX".into(),
            )),
        }
    }
}
