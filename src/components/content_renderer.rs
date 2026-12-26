//! Keep JavaScript renderer ownership while normalizing ReactNode primitives.
mod observed;
use super::node_content::{NodeContent, RetainedJsValue, retain_js_value};
use nsh_core::{
    NodeId,
    element::{
        Arg, Callback, CallbackHandle, Instance, JsHost, JsIn, JsOwned, PropError, RenderValue,
        Renderer, Ret, TsTypes,
    },
    prelude::*,
};
pub(crate) use observed::ObservedRenderer;
use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    fmt,
    rc::{Rc, Weak},
    task::{Poll, Waker},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Arguments {
    LiveProps,
    ClassProps {
        fields: &'static [&'static str],
        method: &'static str,
    },
    Value,
    Snapshot,
    Observed,
    Pair,
}

impl Arguments {
    fn is_observed(self) -> bool {
        matches!(self, Self::Observed | Self::ClassProps { .. })
    }
}

#[derive(Clone, PartialEq)]
struct Pair<A, B> {
    first: A,
    second: B,
}
impl<A: JsValue, B: JsValue> JsValue for Pair<A, B> {
    fn ts_type(_: &mut TsTypes) -> String {
        "unknown".into()
    }
    fn from_js(v: JsIn<'_>) -> Result<Self, PropError> {
        Ok(Self {
            first: A::from_js(v.field("first")?.get())?,
            second: B::from_js(v.field("second")?.get())?,
        })
    }
    fn to_js<'a>(&self, h: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        let obj = JsOwned::new(h, h.new_object()?);
        h.set_field(obj.get().raw(), "first", self.first.to_js(h)?.into_raw())?;
        h.set_field(obj.get().raw(), "second", self.second.to_js(h)?.into_raw())?;
        Ok(obj)
    }
}

/// A content renderer accepting two positional arguments.
#[derive(Debug, Clone, PartialEq)]
pub struct PairRenderer<A, B>(ContentRenderer<Pair<A, B>>);
impl<A: JsValue + Clone + PartialEq + 'static, B: JsValue + Clone + PartialEq + 'static>
    PairRenderer<A, B>
{
    pub fn new<E: IntoElement>(render: impl Fn(&A, &B) -> E + 'static) -> Self {
        Self(ContentRenderer::new(move |pair: &Pair<A, B>| {
            render(&pair.first, &pair.second)
        }))
    }
    pub fn render(&self, host: NodeId, key: String, first: A, second: B) -> AnyElement {
        self.0
            .mount(host, key, Pair { first, second }, Arguments::Pair)
    }
}
impl<A: JsValue, B: JsValue> JsValue for PairRenderer<A, B> {
    fn ts_type(t: &mut TsTypes) -> String {
        format!(
            "((value: {}, detail: {}) => JSX.Element)",
            A::ts_type(t),
            B::ts_type(t)
        )
    }
    fn from_js(v: JsIn<'_>) -> Result<Self, PropError> {
        <ContentRenderer<Pair<A, B>> as JsValue>::from_js(v).map(Self)
    }
    fn to_js<'a>(&self, h: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        JsValue::to_js(&self.0, h)
    }
}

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
        self.mount(host, key, value, Arguments::LiveProps)
    }
    /// Keep a single `ContentRenderHost` mounted while updating its live props reactively.
    pub(crate) fn render_reactive(
        &self,
        host: NodeId,
        key: String,
        props: impl Fn() -> T + 'static,
    ) -> AnyElement {
        match self.clone() {
            Self::Native(renderer) => {
                dynamic(move || renderer.render(key.clone(), props())).into_element()
            }
            Self::Script(script) => content_render_host()
                .key(format!("{key}:{}", script.identity()))
                .source(move || {
                    Some(RenderSource {
                        arguments: Arguments::LiveProps,
                        script: script.clone(),
                        value: ErasedValue(Rc::new(props())),
                        host,
                        key: key.clone(),
                    })
                })
                .into_element(),
        }
    }
    pub(crate) fn render_observed(&self, host: NodeId, key: String, value: T) -> AnyElement {
        self.mount(host, key, value, Arguments::Observed)
    }
    /// Expose a native props object's getters and bound action to the live JS renderer.
    pub(crate) fn render_class_props(
        &self,
        host: NodeId,
        key: String,
        props: impl Fn() -> T + 'static,
        fields: &'static [&'static str],
        method: &'static str,
    ) -> AnyElement {
        match self.clone() {
            Self::Native(renderer) => {
                dynamic(move || renderer.render(key.clone(), props())).into_element()
            }
            Self::Script(script) => content_render_host()
                .key(format!("{key}:{}", script.identity()))
                .source(move || {
                    Some(RenderSource {
                        arguments: Arguments::ClassProps { fields, method },
                        script: script.clone(),
                        value: ErasedValue(Rc::new(props())),
                        host,
                        key: key.clone(),
                    })
                })
                .into_element(),
        }
    }
    /// Pass a value directly to a renderer, preserving its scalar type or object identity.
    pub fn render_value(&self, host: NodeId, key: String, value: T) -> AnyElement {
        self.mount(host, key, value, Arguments::Value)
    }
    /// Re-evaluate a renderer that destructures immutable props when its inputs change.
    pub(crate) fn render_snapshot(&self, host: NodeId, key: String, value: T) -> AnyElement {
        self.mount(host, key, value, Arguments::Snapshot)
    }
    fn mount(&self, host: NodeId, key: String, value: T, arguments: Arguments) -> AnyElement {
        match self {
            Self::Native(renderer) => renderer.render(key, value).into_element(),
            Self::Script(script) => content_render_host()
                .key(format!("{key}:{}", script.identity()))
                .source(Some(RenderSource {
                    arguments,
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
        Self::script(value, "render")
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

impl<T> ContentRenderer<T> {
    fn script(value: JsIn<'_>, method: &str) -> Result<Self, PropError> {
        if value.kind() != nsh_core::element::JsKind::Function {
            return Err(value.expected("a renderer function"));
        }
        let instance = Instance::new(NativeRendererBridge).into_js(value.host())?;
        let constructor = instance.get().field("constructor")?;
        let render = constructor.get().field(method)?;
        let render = render.get();
        let bridge = value
            .host()
            .callback(render.raw())
            .ok_or_else(|| render.expected("renderer bridge"))?;
        Ok(Self::Script(ScriptRenderer {
            function: retain_js_value(value)?,
            bridge,
            adapter: None,
        }))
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
    arguments: Arguments,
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
        let value = if let Arguments::ClassProps { fields, method } = self.source.arguments {
            let props = JsOwned::new(host, host.new_object()?);
            for &field in fields {
                host.set_field(
                    props.get().raw(),
                    field,
                    value.get().field(field)?.into_raw(),
                )?;
            }
            let action = value.get().field(method)?;
            let bound = super::js_method::invoke(action.get(), "bind", vec![value])?;
            host.set_field(props.get().raw(), method, bound.into_raw())?;
            props
        } else {
            value
        };
        let (value, fields, by_value) = match self.source.arguments {
            Arguments::LiveProps => {
                let fields = value.get().keys()?;
                (value, fields, false)
            }
            _ => {
                let envelope = JsOwned::new(host, host.new_object()?);
                host.set_field(envelope.get().raw(), "__astryxArgument", value.into_raw())?;
                (envelope, Vec::new(), true)
            }
        };
        host.set_field(
            value.get().raw(),
            "__astryxPair",
            (self.source.arguments == Arguments::Pair)
                .to_js(host)?
                .into_raw(),
        )?;
        host.set_field(
            value.get().raw(),
            "__astryxByValue",
            by_value.to_js(host)?.into_raw(),
        )?;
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
    invoke: Box<dyn FnOnce() -> Result<NodeContent, String>>,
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
        type Value = crate::ChatToolCallData;
        let callback = value.field("__astryxRenderer")?;
        let arg = value.field("__astryxArgument")?;
        let invoke: Box<dyn FnOnce() -> Result<NodeContent, String>> =
            if value.field("__astryxPair")?.get().as_bool() == Some(true) {
                let f: Callback<(Value, Value), NodeContent> = Arg::from_js(callback.get())?;
                let a = <Value as JsValue>::from_js(arg.get().field("first")?.get())?;
                let b = <Value as JsValue>::from_js(arg.get().field("second")?.get())?;
                Box::new(move || f.call((a, b)))
            } else {
                let f: Callback<Value, NodeContent> = Arg::from_js(callback.get())?;
                let argument = if value.field("__astryxByValue")?.get().as_bool() == Some(true) {
                    <Value as JsValue>::from_js(arg.get())?
                } else {
                    Value::Script(retain_js_value(value)?)
                };
                Box::new(move || f.call(argument))
            };
        Ok(Self {
            invoke,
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
    /// Bind evaluation of a render function to reads of its current record fields.
    pub fn observe(payload: RetainedJsValue) -> observed::ObservedCall {
        observed::ObservedCall(payload)
    }

    /// Read through the live renderer argument when a nested JSX expression runs.
    pub fn observed_field(payload: RetainedJsValue, key: String) -> observed::ObservedField {
        observed::ObservedField(payload, key)
    }

    /// Evaluate under the renderer's owner and transfer its content to the UI task.
    pub fn render(call: RendererCall) -> Result<(), String> {
        let result = (call.invoke)()?;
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

/// Preserves text-entry focus across ContentRenderHost output replacements
/// (e.g. custom editors that destructure `value` eagerly in their parameters).
/// Thread-local because JS-mounted subtrees (`NodeContent::Script`) do not
/// inherit Rust `provide_context` owners from `ContentRenderHost`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct TextEntryFocusKey {
    label: SharedString,
    placeholder: Option<SharedString>,
}

impl TextEntryFocusKey {
    pub(crate) fn new(label: SharedString, placeholder: Option<SharedString>) -> Self {
        Self { label, placeholder }
    }
}

thread_local! {
    static NEXT_ENTRY_FOCUS_ID: Cell<u64> = const { Cell::new(0) };
    static FOCUSED_TEXT_ENTRY: RefCell<Option<(u64, TextEntryFocusKey)>> = const { RefCell::new(None) };
    static RESTORE_TEXT_ENTRY: RefCell<Option<(u64, TextEntryFocusKey)>> = const { RefCell::new(None) };
}

pub(crate) fn alloc_text_entry_focus_id() -> u64 {
    NEXT_ENTRY_FOCUS_ID.with(|next| {
        let id = next.get() + 1;
        next.set(id);
        id
    })
}

pub(crate) fn note_text_entry_focus(id: u64, key: TextEntryFocusKey) {
    RESTORE_TEXT_ENTRY.with(|slot| {
        slot.borrow_mut().take();
    });
    FOCUSED_TEXT_ENTRY.with(|slot| *slot.borrow_mut() = Some((id, key)));
}

pub(crate) fn note_text_entry_blur(id: u64) {
    let restoring = RESTORE_TEXT_ENTRY.with(|slot| slot.borrow().is_some());
    if restoring {
        return;
    }
    FOCUSED_TEXT_ENTRY.with(|slot| {
        let mut slot = slot.borrow_mut();
        if slot.as_ref().is_some_and(|(cur, _)| *cur == id) {
            *slot = None;
        }
    });
}

fn arm_text_entry_focus_restore(sink: u64) {
    let key = FOCUSED_TEXT_ENTRY.with(|slot| slot.borrow().as_ref().map(|(_, k)| k.clone()));
    if let Some(key) = key {
        RESTORE_TEXT_ENTRY.with(|slot| *slot.borrow_mut() = Some((sink, key)));
    }
}

fn disarm_text_entry_focus_restore(sink: u64) {
    RESTORE_TEXT_ENTRY.with(|slot| {
        let mut slot = slot.borrow_mut();
        if slot.as_ref().is_some_and(|(s, _)| *s == sink) {
            slot.take();
        }
    });
}

pub(crate) fn take_text_entry_focus_restore(id: u64, key: &TextEntryFocusKey) -> bool {
    RESTORE_TEXT_ENTRY.with(|slot| {
        let mut slot = slot.borrow_mut();
        if slot.as_ref().is_some_and(|(_, k)| k == key) {
            let (_, restored) = slot.take().unwrap();
            FOCUSED_TEXT_ENTRY.with(|focused| *focused.borrow_mut() = Some((id, restored)));
            true
        } else {
            false
        }
    })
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
    let bridge = if initial.arguments.is_observed() {
        observed::bridge(initial.script.bridge.clone())
    } else {
        initial.script.bridge.clone()
    };
    let sink = state.sink;
    let content = signal(state.dispatch.last.borrow().clone());
    let revision = signal(state.revision.get());
    let dispatch = state.dispatch.clone();
    let disposed = state.clone();
    cleanup(move || {
        disarm_text_entry_focus_restore(sink);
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
            arm_text_entry_focus_restore(sink);
            content.set(result);
        }
    });
    effect(move || {
        let source = props.source.get().expect("renderer source");
        let value = source.value;
        if state
            .previous
            .replace(Some(value.clone()))
            .is_some_and(|old| old != value)
            && !source.arguments.is_observed()
            && (state.dispatch.scalar.get() || source.arguments == Arguments::Snapshot)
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
                    Renderer::__js_fn("contentRenderer", source.host, bridge.clone()).render(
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
