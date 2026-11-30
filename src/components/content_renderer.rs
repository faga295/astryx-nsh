//! Keep JavaScript renderer ownership while normalizing ReactNode primitives.
use super::node_content::{NodeContent, RetainedJsValue, retain_js_value};
use nsh_core::{
    NodeId,
    element::{
        Arg, Callback, CallbackHandle, Instance, JsHost, JsIn, JsOwned, PropError, RenderValue,
        Renderer, Ret, TsTypes,
    },
    prelude::*,
};
use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    fmt,
    rc::{Rc, Weak},
    task::{Poll, Waker},
};

/// A renderer whose text and number results become native text nodes.
#[derive(Clone)]
pub enum ContentRenderer<T> {
    Native(Renderer<T>),
    #[doc(hidden)]
    Script(ScriptRenderer),
}
impl<T> From<Renderer<T>> for ContentRenderer<T> {
    fn from(renderer: Renderer<T>) -> Self {
        Self::Native(renderer)
    }
}
impl<T> fmt::Debug for ContentRenderer<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ContentRenderer")
    }
}
impl<T> PartialEq for ContentRenderer<T> {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Native(a), Self::Native(b)) => a == b,
            (Self::Script(a), Self::Script(b)) => a.function == b.function,
            _ => false,
        }
    }
}
impl<T: JsValue + Clone + PartialEq + 'static> ContentRenderer<T> {
    pub fn new<E: IntoElement>(render: impl Fn(&T) -> E + 'static) -> Self {
        Self::Native(Renderer::new(render))
    }
    pub fn render(&self, host: NodeId, key: String, value: T) -> AnyElement {
        match self {
            Self::Native(renderer) => renderer.render(key, value).into_element(),
            Self::Script(script) => content_render_host()
                .key(format!("{key}:{}", script.identity()))
                .source(Some(RenderSource {
                    script: script.clone(),
                    value: ErasedValue(Rc::new(value)),
                    host,
                    key,
                }))
                .into_element(),
        }
    }
}
impl<T: JsValue> JsValue for ContentRenderer<T> {
    fn ts_type(types: &mut TsTypes) -> String {
        format!(
            "((props: {}) => JSX.Element)",
            <T as JsValue>::ts_type(types)
        )
    }
    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        if value.kind() != nsh_core::element::JsKind::Function {
            return Err(value.expected("a renderer function"));
        }
        let bridge = Instance::new(NativeRendererBridge).into_js(value.host())?;
        let constructor = bridge.get().field("constructor")?;
        let render = constructor.get().field("render")?;
        let bridge = value
            .host()
            .callback(render.get().raw())
            .ok_or_else(|| render.get().expected("renderer bridge"))?;
        Ok(Self::Script(ScriptRenderer {
            function: retain_js_value(value)?,
            bridge,
            adapter: None,
        }))
    }
    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        match self {
            Self::Script(script) => script.to_js(host),
            Self::Native(_) => Err(PropError(
                "Native renderers cannot be exported as JavaScript".into(),
            )),
        }
    }
}

#[doc(hidden)]
#[derive(Clone)]
pub struct ScriptRenderer {
    function: RetainedJsValue,
    bridge: Rc<dyn CallbackHandle>,
    adapter: Option<Rc<dyn CallbackHandle>>,
}
impl ScriptRenderer {
    pub(crate) fn identity(&self) -> u64 {
        self.function.identity()
    }
    pub(crate) fn retained(&self) -> RetainedJsValue {
        self.function.clone()
    }
    pub(crate) fn with_adapter(&self, adapter: Rc<dyn CallbackHandle>) -> Self {
        Self {
            adapter: Some(adapter),
            ..self.clone()
        }
    }
    pub(crate) fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        if let Some(adapter) = &self.adapter {
            adapter
                .value(host)
                .map(|raw| JsOwned::new(host, raw))
                .ok_or_else(|| PropError("Renderer adapter is unavailable".into()))
        } else {
            self.function.to_js(host)
        }
    }
}
impl PartialEq for ScriptRenderer {
    fn eq(&self, other: &Self) -> bool {
        self.function == other.function
    }
}
impl fmt::Debug for ScriptRenderer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.function.fmt(f)
    }
}

#[derive(Clone)]
struct ErasedValue(Rc<dyn RenderValue>);
impl PartialEq for ErasedValue {
    fn eq(&self, other: &Self) -> bool {
        self.0.same(&*other.0)
    }
}
impl fmt::Debug for ErasedValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RendererArgs")
    }
}
#[derive(Clone, Debug, PartialEq)]
struct RenderSource {
    script: ScriptRenderer,
    value: ErasedValue,
    host: NodeId,
    key: String,
}
impl JsValue for RenderSource {
    fn ts_type(_: &mut TsTypes) -> String {
        "never".into()
    }
    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        Err(value.expected("internal native renderer state"))
    }
    fn to_js<'a>(&self, _: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        Err(PropError("internal native renderer state".into()))
    }
}

#[derive(Default)]
struct Dispatch {
    pending: RefCell<Option<NodeContent>>,
    last: RefCell<NodeContent>,
    scalar: Cell<bool>,
    waker: RefCell<Option<Waker>>,
    closed: Cell<bool>,
}
type StateKey = (NodeId, String, u64);
struct RenderState {
    sink: u64,
    dispatch: Rc<Dispatch>,
    users: Cell<usize>,
    previous: RefCell<Option<ErasedValue>>,
    revision: Cell<u64>,
}
thread_local! {
    static NEXT: Cell<u64> = const { Cell::new(1) };
    static SINKS: RefCell<HashMap<u64, Weak<Dispatch>>> = RefCell::new(HashMap::new());
    static STATES: RefCell<HashMap<StateKey, Weak<RenderState>>> = RefCell::new(HashMap::new());
}
#[derive(Clone, Debug, PartialEq)]
struct RenderPayload {
    source: RenderSource,
    sink: u64,
}
impl JsValue for RenderPayload {
    fn ts_type(_: &mut TsTypes) -> String {
        "unknown".into()
    }
    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        Err(value.expected("outgoing renderer props"))
    }
    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        // The user receives this live proxy itself. Nesting under `args`
        // would turn subsequent field reads into an obsolete snapshot.
        let value = self.source.value.0.render_js(host)?;
        let fields = host.keys(value.get().raw())?;
        host.set_field(
            value.get().raw(),
            "__astryxFields",
            fields.to_js(host)?.into_raw(),
        )?;
        host.set_field(
            value.get().raw(),
            "__astryxRenderer",
            self.source.script.to_js(host)?.into_raw(),
        )?;
        host.set_field(
            value.get().raw(),
            "__astryxSink",
            JsValue::to_js(&self.sink, host)?.into_raw(),
        )?;
        Ok(value)
    }
}
/// Decoded while JavaScript's renderer owner is current.
pub struct RendererCall {
    callback: Callback<RetainedJsValue, NodeContent>,
    value: RetainedJsValue,
    sink: u64,
}
impl JsValue for RendererCall {
    fn ts_type(_: &mut TsTypes) -> String {
        "unknown".into()
    }
    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        // NSH's live renderer proxy forwards reads but enumerates its empty
        // target. JS spread reads through the proxy; the native TSX compiler's
        // merge also copies property descriptors directly from the target.
        let fields: Vec<String> = JsValue::from_js(value.field("__astryxFields")?.get())?;
        let host = value.host();
        for field in fields {
            host.set_field(value.raw(), &field, value.field(&field)?.into_raw())?;
        }
        Ok(Self {
            callback: Arg::from_js(value.field("__astryxRenderer")?.get())?,
            value: retain_js_value(value)?,
            sink: JsValue::from_js(value.field("__astryxSink")?.get())?,
        })
    }
    fn to_js<'a>(&self, _: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        Err(PropError("incoming renderer call".into()))
    }
}

/// Internal bridge; its mounted renderer keeps the user's JavaScript owner alive.
#[class]
#[doc(hidden)]
pub struct NativeRendererBridge;
#[class]
impl NativeRendererBridge {
    /// Evaluate under the renderer's owner and transfer its content to the UI task.
    pub fn render(call: RendererCall) -> Result<(), String> {
        let result = call.callback.call(call.value)?;
        if let Some(sink) =
            SINKS.with(|sinks| sinks.borrow().get(&call.sink).and_then(Weak::upgrade))
            && !sink.closed.get()
        {
            sink.scalar.set(scalar_only(&result));
            sink.last.replace(result.clone());
            sink.pending.replace(Some(result));
            let waker = sink.waker.borrow_mut().take();
            if let Some(waker) = waker {
                waker.wake();
            }
        }
        Ok(())
    }
}

#[derive(Clone, Debug, PartialEq, Props)]
struct ContentRenderHostProps {
    source: Prop<Option<RenderSource>>,
}

#[component]
fn ContentRenderHost(props: ContentRenderHostProps) -> impl IntoElement {
    let initial = props.source.get().expect("renderer source");
    let key = (initial.host, initial.key.clone(), initial.script.identity());
    // Native dynamic owners can be replaced even while JS keeps the same
    // renderer key. Retain its last result through that commit's handoff.
    let state = STATES.with(|states| {
        let mut states = states.borrow_mut();
        if let Some(state) = states.get(&key).and_then(Weak::upgrade) {
            return state;
        }
        let sink = NEXT.with(|next| {
            let id = next.get();
            next.set(id + 1);
            id
        });
        let dispatch = Rc::new(Dispatch::default());
        SINKS.with(|sinks| sinks.borrow_mut().insert(sink, Rc::downgrade(&dispatch)));
        let state = Rc::new(RenderState {
            sink,
            dispatch,
            users: Cell::new(0),
            previous: RefCell::new(None),
            revision: Cell::new(0),
        });
        states.insert(key.clone(), Rc::downgrade(&state));
        state
    });
    state.users.set(state.users.get() + 1);
    let sink = state.sink;
    let content = signal(state.dispatch.last.borrow().clone());
    let revision = signal(state.revision.get());
    let dispatch = state.dispatch.clone();
    let disposed = state.clone();
    cleanup(move || {
        disposed.users.set(disposed.users.get().saturating_sub(1));
        // after_render is unowned; cleanup's owner is already disposed.
        nsh_core::element::after_render(move || {
            if disposed.users.get() == 0 {
                disposed.dispatch.closed.set(true);
                disposed.dispatch.pending.borrow_mut().take();
                disposed.dispatch.waker.borrow_mut().take();
                SINKS.with(|sinks| sinks.borrow_mut().remove(&sink));
                STATES.with(|states| states.borrow_mut().remove(&key));
            }
        });
    });
    spawn(async move {
        loop {
            let result = std::future::poll_fn(|cx| {
                if let Some(value) = dispatch.pending.borrow_mut().take() {
                    Poll::Ready(value)
                } else {
                    dispatch.waker.replace(Some(cx.waker().clone()));
                    Poll::Pending
                }
            })
            .await;
            content.set(result);
        }
    });
    effect(move || {
        let value = props.source.get().expect("renderer source").value;
        if state
            .previous
            .replace(Some(value.clone()))
            .is_some_and(|old| old != value)
            && state.dispatch.scalar.get()
        {
            let next = state.revision.get() + 1;
            state.revision.set(next);
            revision.set(next);
        }
    });
    view()
        .child(
            view()
                .absolute()
                .size(px(0.))
                .invisible()
                .accessibility_elements_hidden(true)
                .pointer_events(PointerEvents::None)
                .child(dynamic(move || {
                    let source = props.source.get().expect("renderer source");
                    Renderer::__js_fn("contentRenderer", source.host, source.script.bridge.clone())
                        .render(
                            format!(
                                "{}:{}:{}",
                                source.key,
                                source.script.identity(),
                                revision.get()
                            ),
                            RenderPayload { source, sink },
                        )
                })),
        )
        .child(dynamic(move || {
            content.get().render(
                initial.host,
                format!("{}:output:{}", initial.key, initial.script.identity()),
            )
        }))
}
fn scalar_only(content: &NodeContent) -> bool {
    match content {
        NodeContent::Native(_) | NodeContent::Script(_) => false,
        NodeContent::List(values) => values.iter().all(scalar_only),
        _ => true,
    }
}
