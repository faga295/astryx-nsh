//! Adapters for Astryx Markdown's data and callback extension protocols.
//! Parsing stays native; JavaScript callbacks run between commits.
use super::callback::CallbackProp;
use super::code_block::tokenizer::{Grammar, sticky_regex, tokenize_line};
use super::js_method::symbol_field;
use super::markdown_renderers::MarkdownRenderer;
use super::node_content::{RetainedJsValue, retain_js_value};
use nsh_base::text_view::{CustomNode, Document};
use nsh_core::{
    JsonValue, NodeId,
    element::{
        Callback, CallbackHandle, Instance, JsCall, JsHost, JsIn, JsOwned, JsRaw, JsValue,
        PropError, TsTypes,
    },
    prelude::*,
};
use std::{cell::RefCell, collections::BTreeMap, fmt, rc::Rc};

const EXTENSION_NODE: &str = "astryx-plugin-extension";
const INLINE_NODE: &str = "astryx-inline-plugin";

// Upstream transforms are synchronous. These helpers read the context set
// immediately before that callback; they never retain a JS receiver.
thread_local! {
    static TRANSFORM_CONTEXT: RefCell<(SharedString, Vec<String>)> = RefCell::new((SharedString::default(), Vec::new()));
}

/// Internal bridge for synchronous plugin diagnostics and inline rendering.
#[class]
pub(crate) struct MarkdownDiagnostics;

#[class]
impl MarkdownDiagnostics {
    /// Report a diagnostic from the currently executing Markdown transform.
    pub fn report(message: String) {
        TRANSFORM_CONTEXT
            .with(|context| eprintln!("Markdown plugin {}: {message}", context.borrow().0));
    }

    /// Whether the current transform owns a renderer with this name.
    pub fn has_renderer(name: String) -> bool {
        TRANSFORM_CONTEXT.with(|context| context.borrow().1.contains(&name))
    }

    /// Call an inline renderer with its original match and stable render key.
    pub fn render_inline(payload: InlineRenderPayload) -> Result<RetainedJsValue, String> {
        payload
            .callback
            .ok_or("Inline renderer callback was not decoded")?
            .call((payload.matched, payload.key))
    }
}

#[derive(Clone)]
struct KeptJs(RetainedJsValue);
impl fmt::Debug for KeptJs {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("JavaScript value")
    }
}
impl PartialEq for KeptJs {
    fn eq(&self, other: &Self) -> bool {
        self.0 == other.0
    }
}
impl JsValue for KeptJs {
    fn ts_type(_: &mut TsTypes) -> String {
        "unknown".into()
    }
    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        retain_js_value(value).map(Self)
    }
    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        self.0.to_js(host)
    }
}

/// Invoke a static function. Native hosts can call while serializing posted
/// arguments; the Web host instead implements synchronous Callback calls.
/// Unlike methods such as RegExp.exec, these functions need no `this` value.
fn invoke_static<'a>(
    object: JsIn<'a>,
    method: &str,
    args: &[JsIn<'a>],
) -> Result<JsOwned<'a>, PropError> {
    let host = object.host();
    match host.invoke(
        object.raw(),
        method,
        &args.iter().map(|arg| arg.raw()).collect::<Vec<_>>(),
    ) {
        Ok(value) => return Ok(JsOwned::new(host, value)),
        Err(error) if error.0 == format!("`{method}` cannot be called here") => {}
        Err(error) => return Err(error),
    }
    let function = object.field(method)?;
    let args = args
        .iter()
        .copied()
        .map(KeptJs::from_js)
        .collect::<Result<Vec<_>, _>>()?;
    let result = match args.as_slice() {
        [] => <Callback<(), KeptJs> as nsh_core::element::Arg>::from_js(function.get())?.call(()),
        [a] => <Callback<KeptJs, KeptJs> as nsh_core::element::Arg>::from_js(function.get())?
            .call(a.clone()),
        [a, b] => {
            <Callback<(KeptJs, KeptJs), KeptJs> as nsh_core::element::Arg>::from_js(function.get())?
                .call((a.clone(), b.clone()))
        }
        [a, b, c] => {
            <Callback<(KeptJs, KeptJs, KeptJs), KeptJs> as nsh_core::element::Arg>::from_js(
                function.get(),
            )?
            .call((a.clone(), b.clone(), c.clone()))
        }
        _ => return Err(PropError("Unsupported static callback arity".into())),
    }
    .map_err(PropError)?;
    result.to_js(host)
}

#[derive(Clone, Debug, PartialEq, JsObject)]
pub struct MarkdownExtensionProps {
    pub node: JsonValue,
}

#[derive(Clone, Debug, PartialEq)]
pub struct MarkdownPlugin {
    pub name: SharedString,
    pub transform: Option<CallbackProp<(JsonValue, MarkdownTransformContext), JsonValue>>,
    renderers: BTreeMap<String, MarkdownRenderer<MarkdownExtensionProps>>,
    text_renderers: BTreeMap<String, CallbackProp<JsonValue, SharedString>>,
    syntax: Vec<MarkdownSyntax>,
    source_lines: bool,
    heading_links: Option<HeadingLinks>,
    origin: Option<KeptJs>,
}
impl MarkdownPlugin {
    pub fn transform(
        name: impl Into<SharedString>,
        transform: CallbackProp<(JsonValue, MarkdownTransformContext), JsonValue>,
    ) -> Self {
        Self {
            name: name.into(),
            transform: Some(transform),
            renderers: BTreeMap::new(),
            text_renderers: BTreeMap::new(),
            syntax: Vec::new(),
            source_lines: false,
            heading_links: None,
            origin: None,
        }
    }
    pub(crate) fn has_outline_effect(&self) -> bool {
        !self.syntax.is_empty() || self.transform.is_some() || self.heading_links.is_some()
    }
    pub(crate) fn renderer_for(&self, name: &str) -> Option<MarkdownRenderer<MarkdownExtensionProps>> {
        self.renderers.get(name).cloned()
    }
    pub(crate) fn text_renderer_for(&self, name: &str) -> Option<CallbackProp<JsonValue, SharedString>> {
        self.text_renderers.get(name).cloned()
    }
    pub(crate) fn renderer_identity(&self, name: &str) -> Option<u64> {
        match self.renderers.get(name)? {
            super::content_renderer::ContentRenderer::Script(script) => Some(script.identity()),
            super::content_renderer::ContentRenderer::Native(_) => None,
        }
    }
    /// Register a native renderer for a custom extension node name.
    pub fn with_renderer(
        mut self,
        name: impl Into<SharedString>,
        render: impl Fn(&MarkdownExtensionProps) -> AnyElement + 'static,
    ) -> Self {
        self.renderers.insert(name.into().to_string(), MarkdownRenderer::new(render));
        self
    }
    /// Register a native plain-text projection for a custom extension node name.
    pub fn with_text_renderer(
        mut self,
        name: impl Into<SharedString>,
        to_text: impl Fn(&JsonValue) -> SharedString + 'static,
    ) -> Self {
        self.text_renderers.insert(
            name.into().to_string(),
            CallbackProp::sync(move |node: JsonValue| to_text(&node)),
        );
        self
    }
}
#[derive(Clone, Debug, PartialEq)]
struct MarkdownSyntax {
    display: SharedString,
    starts_with: Vec<SharedString>,
    max_span: usize,
    tokenize: CallbackProp<MarkdownTokenizerInput, JsonValue>,
}
#[derive(Clone, Debug, PartialEq, JsObject)]
pub struct MarkdownTokenizerInput {
    pub source: SharedString,
    pub offset: usize,
    pub end: usize,
    pub is_final: bool,
    pub context: SharedString,
    pub line_start: usize,
    pub column: usize,
}

#[derive(Clone, Debug, PartialEq, JsObject)]
struct HeadingLinks {
    heading_id_prefix: Option<SharedString>,
    permalink_base_url: SharedString,
}

/// A transform receives the original source and an immutable canonical AST.
#[derive(Clone, Debug, PartialEq)]
pub struct MarkdownTransformContext {
    pub source: SharedString,
    pub is_final: bool,
    pub display: SharedString,
    plugin: SharedString,
    renderers: Vec<String>,
    source_unchanged: bool,
    origin: Option<KeptJs>,
}
impl JsValue for MarkdownTransformContext {
    fn ts_type(_: &mut TsTypes) -> String {
        "{readonly source:string;readonly isFinal:boolean;readonly display:'inline'|'block';report(message:string):void}".into()
    }
    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        Err(value.expected("a native transform context"))
    }
    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        let result = JsOwned::new(host, host.new_object()?);
        for (name, value) in [
            ("source", self.source.to_js(host)?),
            ("isFinal", self.is_final.to_js(host)?),
            ("display", self.display.to_js(host)?),
        ] {
            host.set_field(result.get().raw(), name, value.into_raw())?;
        }
        if let Some(origin) = &self.origin {
            let origin = origin.to_js(host)?;
            let object = origin.get().field("constructor")?;
            TRANSFORM_CONTEXT
                .with(|context| context.replace((self.plugin.clone(), self.renderers.clone())));
            let diagnostics =
                nsh_core::element::Ret::into_js(Instance::new(MarkdownDiagnostics), host)?;
            let bridge = diagnostics.get().field("constructor")?;
            let report = bridge.get().field("report")?;
            host.set_field(result.get().raw(), "report", report.into_raw())?;
            let symbols = invoke_static(object.get(), "getOwnPropertySymbols", &[origin.get()])?;
            if symbols.get().array_len()?.unwrap_or(0) > 0 {
                let symbol = symbols.get().index(0)?;
                let constructor = symbol.get().field("constructor")?;
                let has_renderer = bridge.get().field("hasRenderer")?;
                for (name, value) in [
                    (
                        "@astryxdesign/core/markdown/protocol/transform-plugin-name/v1",
                        self.plugin.to_js(host)?,
                    ),
                    (
                        "@astryxdesign/core/markdown/protocol/transform-has-renderer/v1",
                        has_renderer,
                    ),
                    (
                        "@astryxdesign/core/markdown/protocol/transform-source-unchanged/v1",
                        self.source_unchanged.to_js(host)?,
                    ),
                ] {
                    let name = name.to_owned().to_js(host)?;
                    let key = invoke_static(constructor.get(), "for", &[name.get()])?;
                    let descriptor = JsOwned::new(host, host.new_object()?);
                    host.set_field(descriptor.get().raw(), "value", value.into_raw())?;
                    invoke_static(
                        object.get(),
                        "defineProperty",
                        &[result.get(), key.get(), descriptor.get()],
                    )?;
                }
            }
        }
        Ok(result)
    }
}

impl JsValue for MarkdownPlugin {
    fn ts_type(types: &mut TsTypes) -> String {
        types.declare("MarkdownPluginEntry", |_| "export interface MarkdownPluginEntry {readonly name:string;readonly apiVersion:1;readonly '@astryxdesign/core/markdown-plugin-node/v1'?: unknown}".into())
    }
    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        let brand = symbol_field(value, "@astryxdesign/core/MarkdownPluginEntry")?
            .ok_or_else(|| value.expected("a createMarkdownPlugin() entry"))?;
        let definition = brand.get().field("definition")?;
        let definition = definition.get();
        let name = SharedString::from_js(definition.field("name")?.get())?;
        if u32::from_js(definition.field("apiVersion")?.get())? != 1 {
            return Err(value.expected("Markdown plugin API version 1"));
        }
        let transform =
            Option::<CallbackProp<(JsonValue, MarkdownTransformContext), JsonValue>>::from_js(
                definition.field("transform")?.get(),
            )?;
        let mut renderers = BTreeMap::new();
        let mut text_renderers = BTreeMap::new();
        let configured = definition.field("renderers")?;
        if !configured.get().is_nullish() {
            for key in configured.get().keys()? {
                let item = configured.get().field(&key)?;
                renderers.insert(
                    key.clone(),
                    MarkdownRenderer::from_js(item.get().field("render")?.get())?,
                );
                text_renderers.insert(
                    key,
                    CallbackProp::from_js(item.get().field("toText")?.get())?,
                );
            }
        }
        let mut syntax = Vec::new();
        let configured = definition.field("syntax")?;
        if !configured.get().is_nullish() {
            for display in ["inline", "block"] {
                let entries = configured.get().field(display)?;
                for at in 0..entries.get().array_len()?.unwrap_or(0) {
                    let entry = entries.get().index(at)?;
                    syntax.push(MarkdownSyntax {
                        display: display.into(),
                        starts_with: Vec::<SharedString>::from_js(
                            entry.get().field("startsWith")?.get(),
                        )?,
                        max_span: usize::from_js(entry.get().field("maxSpan")?.get())?,
                        tokenize: CallbackProp::from_js(entry.get().field("tokenize")?.get())?,
                    });
                }
            }
        }
        Ok(Self {
            name,
            transform,
            renderers,
            text_renderers,
            syntax,
            source_lines: symbol_field(definition, "MarkdownSourceLines")?
                .is_some_and(|value| value.get().as_bool() == Some(true)),
            heading_links: symbol_field(
                definition,
                "@astryxdesign/core/MarkdownHeadingLinksConfig",
            )?
            .map(|value| HeadingLinks::from_js(value.get()))
            .transpose()?,
            origin: Some(KeptJs::from_js(value)?),
        })
    }
    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        self.origin
            .as_ref()
            .ok_or_else(|| PropError("Native Markdown plugin cannot be exported".into()))?
            .to_js(host)
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct MarkdownPlugins(pub Vec<MarkdownPlugin>);
impl JsValue for MarkdownPlugins {
    fn ts_type(types: &mut TsTypes) -> String {
        format!("ReadonlyArray<{}>", MarkdownPlugin::ts_type(types))
    }
    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        Vec::from_js(value).map(Self)
    }
    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        self.0.to_js(host)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct MarkdownMatch {
    pub captures: Vec<Option<SharedString>>,
    pub index: usize,
    pub input: SharedString,
    pub groups: JsonValue,
    pub indices: Option<Vec<Option<Vec<usize>>>>,
    pub index_groups: JsonValue,
}
impl MarkdownMatch {
    fn text(&self) -> &str {
        self.captures
            .first()
            .and_then(Option::as_deref)
            .unwrap_or_default()
    }
    fn data(&self) -> JsonValue {
        serde_json::json!({"captures":self.captures.iter().map(|v|v.as_deref()).collect::<Vec<_>>(),"index":self.index,"input":self.input.as_ref(),"groups":self.groups,"indices":self.indices,"indexGroups":self.index_groups})
    }
}
impl JsValue for MarkdownMatch {
    fn ts_type(_: &mut TsTypes) -> String {
        "RegExpMatchArray".into()
    }
    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        let mut captures = Vec::new();
        for i in 0..value
            .array_len()?
            .ok_or_else(|| value.expected("a RegExp match"))?
        {
            captures.push(Option::<SharedString>::from_js(value.index(i)?.get())?);
        }
        let groups = value.field("groups")?;
        let indices = value.field("indices")?;
        let index_groups = if indices.get().is_nullish() {
            JsonValue::Null
        } else {
            let groups = indices.get().field("groups")?;
            if groups.get().is_nullish() {
                JsonValue::Null
            } else {
                JsonValue::from_js(groups.get())?
            }
        };
        Ok(Self {
            captures,
            index: usize::from_js(value.field("index")?.get())?,
            input: SharedString::from_js(value.field("input")?.get())?,
            groups: if groups.get().is_nullish() {
                JsonValue::Null
            } else {
                JsonValue::from_js(groups.get())?
            },
            indices: Option::from_js(indices.get())?,
            index_groups,
        })
    }
    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        let mut captures = Vec::with_capacity(self.captures.len());
        for capture in &self.captures {
            captures.push(match capture {
                Some(text) => text.to_js(host)?,
                None => JsOwned::new(host, host.undefined()),
            });
        }
        let result = JsOwned::new(
            host,
            host.new_array(captures.into_iter().map(JsOwned::into_raw).collect())?,
        );
        host.set_field(
            result.get().raw(),
            "index",
            self.index.to_js(host)?.into_raw(),
        )?;
        host.set_field(
            result.get().raw(),
            "input",
            self.input.to_js(host)?.into_raw(),
        )?;
        if !self.groups.is_null() {
            host.set_field(
                result.get().raw(),
                "groups",
                self.groups.to_js(host)?.into_raw(),
            )?;
        }
        if let Some(indices) = &self.indices {
            let mut spans = Vec::with_capacity(indices.len());
            for span in indices {
                spans.push(match span {
                    Some(span) => span.to_js(host)?,
                    None => JsOwned::new(host, host.undefined()),
                });
            }
            let indices = JsOwned::new(
                host,
                host.new_array(spans.into_iter().map(JsOwned::into_raw).collect())?,
            );
            if !self.index_groups.is_null() {
                host.set_field(
                    indices.get().raw(),
                    "groups",
                    self.index_groups.to_js(host)?.into_raw(),
                )?;
            }
            host.set_field(result.get().raw(), "indices", indices.into_raw())?;
        }
        Ok(result)
    }
}

#[derive(Clone, Debug, PartialEq)]
struct RegexInput {
    source: SharedString,
    offset: usize,
    regex: KeptJs,
}
impl JsValue for RegexInput {
    fn ts_type(_: &mut TsTypes) -> String {
        "string".into()
    }
    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        Err(value.expected("a native regex input"))
    }
    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        let regex = self.regex.to_js(host)?;
        host.set_field(
            regex.get().raw(),
            "lastIndex",
            self.offset.to_js(host)?.into_raw(),
        )?;
        self.source.to_js(host)
    }
}
#[derive(Clone, Debug, PartialEq)]
enum InlineMatcher {
    Script {
        regex: KeptJs,
        exec: CallbackProp<RegexInput, Option<MarkdownMatch>>,
    },
    Literal(SharedString),
}
#[derive(Clone, Debug, PartialEq)]
pub enum MarkdownMatchEnd {
    End(usize),
    Reject,
}
impl JsValue for MarkdownMatchEnd {
    fn ts_type(_: &mut TsTypes) -> String {
        "number | false".into()
    }
    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        if value.as_bool() == Some(false) {
            Ok(Self::Reject)
        } else {
            usize::from_js(value).map(Self::End)
        }
    }
    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        match self {
            Self::End(n) => n.to_js(host),
            Self::Reject => false.to_js(host),
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct MarkdownInlinePlugin {
    matcher: InlineMatcher,
    pub get_end_index: Option<CallbackProp<(SharedString, MarkdownMatch), MarkdownMatchEnd>>,
    render: MarkdownRenderer<MarkdownInlineMatchProps>,
}
#[derive(Clone, Debug, PartialEq, JsObject)]
pub struct MarkdownInlineMatchProps {
    pub matched: MarkdownMatch,
    pub key: SharedString,
}
impl MarkdownInlinePlugin {
    pub fn literal(
        pattern: impl Into<SharedString>,
        render: impl Fn(&MarkdownInlineMatchProps) -> AnyElement + 'static,
    ) -> Self {
        Self {
            matcher: InlineMatcher::Literal(pattern.into()),
            get_end_index: None,
            render: MarkdownRenderer::new(render),
        }
    }
}
impl JsValue for MarkdownInlinePlugin {
    fn ts_type(_: &mut TsTypes) -> String {
        "{pattern:RegExp;getEndIndex?:(text:string,match:RegExpMatchArray)=>number|false;render:(match:RegExpMatchArray,key:string)=>JSX.Element}".into()
    }
    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        let pattern = value.field("pattern")?;
        if bool::from_js(pattern.get().field("global")?.get())? != true {
            return Err(value.expected("an inline plugin with a global RegExp"));
        }
        let exec = pattern.get().field("exec")?;
        let bound = JsOwned::new(
            value.host(),
            value
                .host()
                .invoke(exec.get().raw(), "bind", &[pattern.get().raw()])
                .map_err(|error| if error.0 == "`bind` cannot be called here" { PropError("inlinePlugins require RegExp receiver calls, which the NSH Web host does not expose".into()) } else { error })?,
        );
        Ok(Self {
            matcher: InlineMatcher::Script {
                regex: KeptJs::from_js(pattern.get())?,
                exec: CallbackProp::from_js(bound.get())?,
            },
            get_end_index: Option::from_js(value.field("getEndIndex")?.get())?,
            render: MarkdownRenderer::from_js(value.field("render")?.get())?,
        })
    }
    fn to_js<'a>(&self, _: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        Err(PropError("Inline plugins are input values".into()))
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MarkdownInlinePlugins(pub Vec<MarkdownInlinePlugin>);
impl JsValue for MarkdownInlinePlugins {
    fn ts_type(types: &mut TsTypes) -> String {
        format!("Array<{}>", MarkdownInlinePlugin::ts_type(types))
    }
    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        Vec::from_js(value).map(Self)
    }
    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        self.0.to_js(host)
    }
}

#[derive(Clone)]
pub(crate) struct InlineRenderPayload {
    function: RetainedJsValue,
    matched: MarkdownMatch,
    key: SharedString,
    callback: Option<Callback<(MarkdownMatch, SharedString), RetainedJsValue>>,
}
impl PartialEq for InlineRenderPayload {
    fn eq(&self, other: &Self) -> bool {
        self.function == other.function && self.matched == other.matched && self.key == other.key
    }
}
impl JsValue for InlineRenderPayload {
    fn ts_type(_: &mut TsTypes) -> String {
        "{function:(match:RegExpMatchArray,key:string)=>JSX.Element;matched:RegExpMatchArray;key:string}".into()
    }
    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        let function = value.field("function")?;
        Ok(Self {
            function: RetainedJsValue::from_js(function.get())?,
            callback: Some(
                <Callback<(MarkdownMatch, SharedString), RetainedJsValue> as nsh_core::element::Arg>::from_js(
                    function.get(),
                )?,
            ),
            matched: MarkdownMatch::from_js(value.field("matched")?.get())?,
            key: SharedString::from_js(value.field("key")?.get())?,
        })
    }
    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        let value = JsOwned::new(host, host.new_object()?);
        host.set_field(
            value.get().raw(),
            "function",
            self.function.to_js(host)?.into_raw(),
        )?;
        host.set_field(
            value.get().raw(),
            "matched",
            self.matched.to_js(host)?.into_raw(),
        )?;
        host.set_field(value.get().raw(), "key", self.key.to_js(host)?.into_raw())?;
        Ok(value)
    }
}
struct InlineRendererBridge(RetainedJsValue);
impl CallbackHandle for InlineRendererBridge {
    fn call_now(&self, call: JsCall) {
        self.0.handle().call_now(call)
    }
    fn post(&self, call: JsCall) {
        self.0.handle().post(call)
    }
    fn value(&self, host: &dyn JsHost) -> Option<JsRaw> {
        let bridge =
            nsh_core::element::Ret::into_js(Instance::new(MarkdownDiagnostics), host).ok()?;
        bridge
            .get()
            .field("constructor")
            .ok()?
            .get()
            .field("renderInline")
            .ok()
            .map(JsOwned::into_raw)
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PreparedMarkdown {
    pub document: Document,
    renderers: BTreeMap<String, PreparedRenderer>,
    heading_links: BTreeMap<String, String>,
}
impl From<Document> for PreparedMarkdown {
    fn from(mut document: Document) -> Self {
        super::markdown::assign_root_heading_ids(&mut document);
        Self {
            document,
            ..Self::default()
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
enum PreparedRenderer {
    Extension {
        render: MarkdownRenderer<MarkdownExtensionProps>,
        node: JsonValue,
    },
    Inline {
        render: MarkdownRenderer<MarkdownInlineMatchProps>,
        matched: MarkdownMatch,
    },
}
impl PreparedMarkdown {
    pub fn heading_link(&self, id: &str) -> Option<&str> {
        self.heading_links.get(id).map(String::as_str)
    }
    pub fn render_custom(&self, host: NodeId, node: &CustomNode) -> Option<AnyElement> {
        let key = node.attributes.get("pluginKey")?;
        match self.renderers.get(key)? {
            PreparedRenderer::Extension { render, node } => Some(render.render(
                host,
                key.clone(),
                MarkdownExtensionProps { node: node.clone() },
            )),
            PreparedRenderer::Inline { render, matched } => Some(match render {
                MarkdownRenderer::Native(renderer) => renderer
                    .render(
                        key.clone(),
                        MarkdownInlineMatchProps {
                            matched: matched.clone(),
                            key: key.to_owned().into(),
                        },
                    )
                    .into_element(),
                MarkdownRenderer::Script(function) => MarkdownRenderer::Script(
                    function.with_adapter(Rc::new(InlineRendererBridge(function.retained()))),
                )
                .render(
                    host,
                    format!("{key}:{}:{}", function.identity(), inline_hash(matched)),
                    InlineRenderPayload {
                        function: function.retained(),
                        matched: matched.clone(),
                        key: key.to_owned().into(),
                        callback: None,
                    },
                )
                .into_element(),
            }),
        }
    }
}

fn utf16_offset(value: &str, byte: usize) -> usize {
    value.get(..byte).unwrap_or(value).encode_utf16().count()
}
fn byte_offset(value: &str, units: usize) -> Option<usize> {
    let mut count = 0;
    for (byte, ch) in value.char_indices() {
        if count == units {
            return Some(byte);
        }
        count += ch.len_utf16();
        if count > units {
            return None;
        }
    }
    (count == units).then_some(value.len())
}
fn native_to_ast(mut node: JsonValue, inline: bool) -> JsonValue {
    let kind = node["type"].as_str().unwrap_or("").to_owned();
    let original = node.clone();
    match kind.as_str() {
        "text" => {
            node["value"] = node["text"].take();
        }
        "paragraph" | "strong" | "emphasis" | "strikethrough" | "heading" | "link" => {
            node["children"] = node["content"].take();
            if kind == "strikethrough" {
                node["type"] = "delete".into()
            }
            if kind == "heading" {
                node["depth"] = node["level"].take();
            }
            if kind == "link" {
                node["url"] = node["href"].take();
            }
        }
        "code" => {
            node["type"] = "inlineCode".into();
            node["value"] = node["code"].take();
        }
        "math" => {
            node["value"] = node["tex"].take();
            if inline {
                node["type"] = "inlineMath".into();
            }
        }
        "codeBlock" => {
            node["type"] = "code".into();
            node["value"] = node["code"].take();
            node["lang"] = node["language"].take();
        }
        "rule" => {
            node["type"] = "thematicBreak".into();
        }
        "image" => {
            node["url"] = node["src"].take();
        }
        "list" => {
            node["children"] = node["items"].take();
            node["spread"] = node["loose"].take();
            if let Some(items) = node["children"].as_array_mut() {
                for item in items {
                    item["type"] = "listItem".into();
                }
            }
        }
        "table" => {
            if let Some(align) = node["align"].as_array_mut() {
                for value in align {
                    if *value == "none" {
                        *value = JsonValue::Null;
                    }
                }
            }
            let mut rows = vec![node["head"].take()];
            if let Some(body) = node["rows"].take().as_array() {
                rows.extend(body.iter().cloned())
            }
            node["children"]=rows.into_iter().map(|cells|serde_json::json!({"type":"tableRow","children":cells.as_array().into_iter().flatten().map(|cell|serde_json::json!({"type":"tableCell","children":cell["content"]})).collect::<Vec<_>>()})).collect();
        }
        "custom" => {
            if original["name"] == EXTENSION_NODE {
                return original["data"].clone();
            }
            node = serde_json::json!({"type":"extension","plugin":"nsh","name":original["name"],"display":if inline { "inline" } else { "block" },"source":original["text"],"data":{"nsh":original}});
        }
        _ => {}
    }
    if let Some(children) = node["children"].as_array_mut() {
        for child in children {
            *child = native_to_ast(
                child.take(),
                matches!(
                    kind.as_str(),
                    "paragraph"
                        | "heading"
                        | "strong"
                        | "emphasis"
                        | "strikethrough"
                        | "link"
                        | "tableCell"
                ),
            );
        }
    }
    if let Some(map) = node.as_object_mut() {
        for key in [
            "content", "text", "level", "href", "code", "language", "tex", "items", "loose",
            "head", "rows", "src",
        ] {
            map.remove(key);
        }
    }
    node
}
fn ast_to_native(
    mut node: JsonValue,
    inline: bool,
    source_lines: bool,
) -> Result<JsonValue, String> {
    let source_position = node.get("position").cloned();
    let kind = node["type"]
        .as_str()
        .ok_or("Markdown node has no type")?
        .to_owned();
    if kind == "extension" {
        if let Some(native) = node["data"].get("nsh") {
            return Ok(native.clone());
        }
        return Ok(
            serde_json::json!({"type":"custom","name":EXTENSION_NODE,"text":node["source"].as_str().unwrap_or(""),"data":node}),
        );
    }
    let child_inline = matches!(
        kind.as_str(),
        "paragraph" | "heading" | "strong" | "emphasis" | "delete" | "link" | "tableCell"
    );
    if let Some(children) = node["children"].as_array_mut() {
        for child in children {
            *child = ast_to_native(child.take(), child_inline, source_lines)?;
        }
    }
    match kind.as_str() {
        "text" => {
            node["text"] = node["value"].take();
        }
        "paragraph" | "strong" | "emphasis" | "delete" | "heading" | "link" => {
            node["content"] = node["children"].take();
            if kind == "delete" {
                node["type"] = "strikethrough".into();
            }
            if kind == "heading" {
                node["level"] = node["depth"].take();
            }
            if kind == "link" {
                node["href"] = node["url"].take();
            }
        }
        "inlineCode" => {
            node["type"] = "code".into();
            node["code"] = node["value"].take();
        }
        "inlineMath" | "math" => {
            node["type"] = "math".into();
            node["tex"] = node["value"].take();
        }
        "code" => {
            node["type"] = "codeBlock".into();
            node["code"] = node["value"].take();
            node["language"] = node["lang"].take();
        }
        "thematicBreak" => {
            node["type"] = "rule".into();
        }
        "image" => {
            node["src"] = node["url"].take();
        }
        "list" => {
            node["items"] = node["children"].take();
            node["loose"] = node["spread"].take();
            if node["loose"].is_null() {
                node["loose"] = false.into();
            }
            if node["start"].is_null() {
                node["start"] = 1.into();
            }
        }
        "table" => {
            if let Some(align) = node["align"].as_array_mut() {
                for value in align {
                    if value.is_null() {
                        *value = "none".into();
                    }
                }
            }
            let rows = node["children"]
                .take()
                .as_array()
                .cloned()
                .unwrap_or_default();
            let cells = |row: &JsonValue| {
                row["children"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .map(|cell| serde_json::json!({"content":cell["children"]}))
                    .collect::<Vec<_>>()
            };
            node["head"] = rows.first().map(&cells).unwrap_or_default().into();
            node["rows"] = rows.iter().skip(1).map(cells).collect::<Vec<_>>().into();
        }
        "citation" => {
            node = serde_json::json!({"type":"text","text":format!("[{}]",node["sourceId"].as_str().unwrap_or(""))});
        }
        "root" | "listItem" | "tableRow" | "tableCell" | "blockquote" | "break" => {}
        other => return Err(format!("Unsupported Markdown AST node: {other}")),
    }
    if kind == "image" && !inline {
        node = serde_json::json!({"type":"paragraph","content":[node]});
    }
    if kind == "math" && inline {
        node["type"] = "math".into();
    }
    if let Some(map) = node.as_object_mut() {
        for key in [
            "position", "data", "value", "depth", "url", "lang", "spread",
        ] {
            map.remove(key);
        }
        if matches!(
            kind.as_str(),
            "paragraph" | "strong" | "emphasis" | "delete" | "heading" | "link" | "list" | "table"
        ) {
            map.remove("children");
        }
    }
    if source_lines
        && !inline
        && matches!(
            kind.as_str(),
            "paragraph"
                | "heading"
                | "blockquote"
                | "list"
                | "code"
                | "math"
                | "thematicBreak"
                | "image"
                | "table"
        )
    {
        if let Some(position) = source_position {
            if let (Some(start), Some(mut end)) = (
                position["start"]["line"].as_u64(),
                position["end"]["line"].as_u64(),
            ) {
                if position["end"]["column"] == 1 && end > start {
                    end -= 1;
                }
                node = serde_json::json!({"type":"custom","name":"astryx-source-lines","attributes":{"sourceLineStart":start.to_string(),"sourceLineEnd":end.to_string()},"children":[node]});
            }
        }
    }
    Ok(node)
}
fn attach_positions(node: &mut JsonValue, source_node: &JsonValue, source: &str) {
    if node["type"] != source_node["type"] {
        return;
    }
    if let Some(position) = source_node.get("position") {
        let mut position = position.clone();
        for edge in ["start", "end"] {
            if let Some(byte) = position[edge]["offset"].as_u64() {
                let byte = byte as usize;
                let line_start = source
                    .get(..byte)
                    .unwrap_or(source)
                    .rfind('\n')
                    .map_or(0, |at| at + 1);
                position[edge]["column"] = (source
                    .get(line_start..byte)
                    .unwrap_or("")
                    .encode_utf16()
                    .count()
                    + 1)
                .into();
                position[edge]["offset"] = utf16_offset(source, byte).into();
            }
        }
        node["position"] = position;
    }
    if let (Some(children), Some(source_children)) = (
        node["children"].as_array_mut(),
        source_node["children"].as_array(),
    ) {
        if children.len() == source_children.len() {
            for (child, source_child) in children.iter_mut().zip(source_children) {
                attach_positions(child, source_child, source);
            }
        }
    }
}

fn has_native_math(node: &JsonValue) -> bool {
    if node.get("type").is_some_and(|kind| kind == "math") {
        return true;
    }
    match node {
        JsonValue::Array(items) => items.iter().any(has_native_math),
        JsonValue::Object(fields) => fields.values().any(has_native_math),
        _ => false,
    }
}

#[derive(Clone, Default)]
pub(crate) struct SyntaxPalette {
    is_dark: bool,
    tokens: Option<std::sync::Arc<nsh_core::element::Tokens>>,
    syntax_theme: Option<crate::SyntaxThemeDefinition>,
}

impl SyntaxPalette {
    pub(crate) fn ambient() -> Self {
        Self {
            is_dark: dark(),
            tokens: Some(nsh_core::element::tokens()),
            syntax_theme: super::syntax_theme::current_syntax_theme(),
        }
    }

    #[cfg(test)]
    fn with_dark(is_dark: bool) -> Self {
        Self {
            is_dark,
            tokens: None,
            syntax_theme: None,
        }
    }

    fn token_hex(&self, kind: &str) -> Option<String> {
        let canonical = match kind {
            "keyword" => "keyword",
            "type" | "class" => "type",
            "string" | "char" | "inserted" => "string",
            "number" | "boolean" | "constant" => "number",
            "function" | "method" => "function",
            "property" => "property",
            "tag" => "tag",
            "attribute" => "attribute",
            "comment" => "comment",
            "operator" => "operator",
            "punctuation" => "punctuation",
            _ => return None,
        };
        let adaptive = if let Some(theme) = self.syntax_theme.as_ref() {
            super::code_block::palette::color(Some(theme), canonical)
        } else {
            self.tokens
                .as_ref()
                .and_then(|tokens| tokens.color(&format!("astryx-syntax-{canonical}")))
                .unwrap_or_else(|| super::code_block::palette::fallback_syntax_color(canonical))
        };
        let rgba = nsh_core::color::Rgba::from(if self.is_dark {
            adaptive.dark
        } else {
            adaptive.light
        });
        let channel = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
        Some(format!(
            "#{:02x}{:02x}{:02x}",
            channel(rgba.r),
            channel(rgba.g),
            channel(rgba.b)
        ))
    }
}

pub(super) async fn apply_markdown_plugins(
    source: SharedString,
    is_final: bool,
    frame: super::callback::CallFrame,
    display: SharedString,
    document: &Document,
    plugins: MarkdownPlugins,
    inline_plugins: MarkdownInlinePlugins,
    code_languages: MarkdownCodeLanguages,
    palette: SyntaxPalette,
    parse: impl Fn(&str) -> Document,
) -> Result<PreparedMarkdown, String> {
    let mut native = serde_json::to_value(document).map_err(|e| e.to_string())?;
    if let Some((modified, extensions)) =
        tokenize_syntax(&source, is_final, &display, &plugins, frame).await?
    {
        native = serde_json::to_value(parse(&modified)).map_err(|e| e.to_string())?;
        install_syntax(&mut native, &extensions);
    }
    let has_source_lines = plugins.0.iter().any(|plugin| plugin.source_lines);
    let needs_ast = has_source_lines || plugins.0.iter().any(|plugin| plugin.transform.is_some());
    if needs_ast {
        let mut ast = serde_json::json!({"type":"root","children":native["blocks"].as_array().into_iter().flatten().cloned().map(|node| native_to_ast(node, false)).collect::<Vec<_>>()});
        let mut position_options = markdown::ParseOptions::gfm();
        let math_enabled = has_native_math(&native);
        position_options.constructs.math_flow = math_enabled;
        position_options.constructs.math_text = math_enabled;
        if let Ok(parsed) = markdown::to_mdast(&source, &position_options) {
            if let Ok(parsed) = serde_json::to_value(parsed) {
                attach_positions(&mut ast, &parsed, &source);
            }
        }
        let mut unchanged = true;
        for plugin in &plugins.0 {
            if let Some(transform) = &plugin.transform {
                let context = MarkdownTransformContext {
                    source: source.clone(),
                    is_final,
                    display: display.clone(),
                    plugin: plugin.name.clone(),
                    renderers: plugin.renderers.keys().cloned().collect(),
                    source_unchanged: unchanged,
                    origin: plugin.origin.clone(),
                };
                let next = transform
                    .call_in_frame(frame, (ast.clone(), context))
                    .await?;
                if next["type"] != "root" || !next["children"].is_array() {
                    return Err(format!(
                        "Markdown plugin {} did not return a root",
                        plugin.name
                    ));
                }
                unchanged &= next == ast;
                ast = next;
            }
        }
        native["blocks"] = ast["children"]
            .as_array()
            .unwrap()
            .iter()
            .cloned()
            .map(|n| ast_to_native(n, false, has_source_lines))
            .collect::<Result<Vec<_>, _>>()?
            .into();
    }
    let mut renderers = BTreeMap::new();
    prepare_extensions(&mut native, &plugins, &mut renderers, frame).await?;
    let mut heading_links = BTreeMap::new();
    if let Some(config) = plugins
        .0
        .iter()
        .find_map(|plugin| plugin.heading_links.as_ref())
    {
        project_heading_links(
            &mut native,
            config,
            &mut BTreeMap::new(),
            &mut heading_links,
        );
    }
    apply_inline(&mut native, &inline_plugins, &mut renderers).await?;
    apply_languages(&mut native, &code_languages, &palette, frame).await?;
    let mut document = serde_json::from_value(native)
        .map_err(|e| format!("Invalid Markdown plugin output: {e}"))?;
    if !plugins
        .0
        .iter()
        .any(|plugin| plugin.heading_links.is_some())
    {
        super::markdown::assign_root_heading_ids(&mut document);
    }
    Ok(PreparedMarkdown {
        document,
        renderers,
        heading_links,
    })
}

fn prepare_extensions<'a>(
    node: &'a mut JsonValue,
    plugins: &'a MarkdownPlugins,
    renderers: &'a mut BTreeMap<String, PreparedRenderer>,
    frame: super::callback::CallFrame,
) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<(), String>> + 'a>> {
    Box::pin(async move {
        if node["type"] == "custom" && node["name"] == EXTENSION_NODE {
            let extension = node["data"].clone();
            let plugin_name = extension["plugin"].as_str().unwrap_or("");
            let name = extension["name"].as_str().unwrap_or("");
            if let Some(plugin) = plugins.0.iter().find(|p| p.name.as_ref() == plugin_name) {
                if let Some(renderer) = plugin.renderers.get(name) {
                    let key = format!("extension:{}", renderers.len());
                    node["attributes"] = serde_json::json!({"pluginKey":key});
                    if let Some(to_text) = plugin.text_renderers.get(name) {
                        node["text"] = to_text
                            .call_in_frame(frame, extension.clone())
                            .await?
                            .to_string()
                            .into();
                    }
                    renderers.insert(
                        key,
                        PreparedRenderer::Extension {
                            render: renderer.clone(),
                            node: extension,
                        },
                    );
                }
            }
            return Ok(());
        }
        if let Some(items) = node.as_array_mut() {
            for item in items {
                prepare_extensions(item, plugins, renderers, frame).await?;
            }
        } else if let Some(map) = node.as_object_mut() {
            for (key, value) in map {
                if key != "data" {
                    prepare_extensions(value, plugins, renderers, frame).await?;
                }
            }
        }
        Ok(())
    })
}
fn apply_inline<'a>(
    node: &'a mut JsonValue,
    plugins: &'a MarkdownInlinePlugins,
    renderers: &'a mut BTreeMap<String, PreparedRenderer>,
) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<(), String>> + 'a>> {
    Box::pin(async move {
        if node["type"] == "codeBlock"
            || node["type"] == "code"
            || node["type"] == "math"
            || (node["type"] == "custom" && node["name"] != "astryx-source-lines")
        {
            return Ok(());
        }
        if let Some(items) = node.as_array_mut() {
            let mut next = Vec::new();
            for mut item in std::mem::take(items) {
                if item["type"] == "text" {
                    next.extend(
                        match_text(item["text"].as_str().unwrap_or(""), plugins, renderers).await?,
                    );
                } else {
                    apply_inline(&mut item, plugins, renderers).await?;
                    next.push(item);
                }
            }
            *items = next;
        } else if let Some(map) = node.as_object_mut() {
            for value in map.values_mut() {
                if value.is_array() || value.is_object() {
                    apply_inline(value, plugins, renderers).await?;
                }
            }
        }
        Ok(())
    })
}
async fn match_text(
    text_value: &str,
    plugins: &MarkdownInlinePlugins,
    renderers: &mut BTreeMap<String, PreparedRenderer>,
) -> Result<Vec<JsonValue>, String> {
    let mut segments = vec![serde_json::json!({"type":"text","text":text_value})];
    for plugin in &plugins.0 {
        let mut next = Vec::new();
        for segment in segments {
            if segment["type"] != "text" {
                next.push(segment);
                continue;
            }
            let text = segment["text"].as_str().unwrap_or("");
            let mut at = 0;
            let mut copied = 0;
            while at <= text.encode_utf16().count() {
                let found = match &plugin.matcher {
                    InlineMatcher::Script { regex, exec } => {
                        exec.call(RegexInput {
                            source: text.to_owned().into(),
                            offset: at,
                            regex: regex.clone(),
                        })
                        .await?
                    }
                    InlineMatcher::Literal(pattern) => byte_offset(text, at).and_then(|start| {
                        text[start..]
                            .find(pattern.as_ref())
                            .map(|relative| MarkdownMatch {
                                captures: vec![Some(pattern.clone())],
                                index: utf16_offset(text, start + relative),
                                input: text.to_owned().into(),
                                groups: JsonValue::Null,
                                indices: None,
                                index_groups: JsonValue::Null,
                            })
                    }),
                };
                let Some(matched) = found else { break };
                let default_end = matched.index + matched.text().encode_utf16().count();
                let end = if let Some(refine) = &plugin.get_end_index {
                    match refine
                        .call((text.to_owned().into(), matched.clone()))
                        .await?
                    {
                        MarkdownMatchEnd::End(end) => end,
                        MarkdownMatchEnd::Reject => {
                            at = default_end.max(matched.index + 1);
                            continue;
                        }
                    }
                } else {
                    default_end
                };
                let Some(start_byte) = byte_offset(text, matched.index) else {
                    break;
                };
                let Some(end_byte) = byte_offset(text, end) else {
                    return Err("Inline plugin returned an invalid UTF-16 boundary".into());
                };
                if end <= matched.index {
                    at = matched.index + 1;
                    continue;
                }
                if start_byte < copied || end_byte > text.len() {
                    return Err(
                        "Inline plugin returned an overlapping or out-of-range match".into(),
                    );
                }
                if start_byte > copied {
                    next.push(serde_json::json!({"type":"text","text":&text[copied..start_byte]}));
                }
                let key = format!("inline:{}", renderers.len());
                next.push(serde_json::json!({"type":"custom","name":INLINE_NODE,"text":&text[start_byte..end_byte],"attributes":{"pluginKey":key},"data":matched.data()}));
                renderers.insert(
                    key,
                    PreparedRenderer::Inline {
                        render: plugin.render.clone(),
                        matched,
                    },
                );
                copied = end_byte;
                at = end;
            }
            if copied < text.len() {
                next.push(serde_json::json!({"type":"text","text":&text[copied..]}));
            }
        }
        segments = next;
    }
    Ok(segments)
}

#[derive(Clone, Debug, PartialEq, JsObject)]
pub struct MarkdownCodeToken {
    pub r#type: SharedString,
    pub start: usize,
    pub end: usize,
}
#[derive(Clone, Debug, PartialEq)]
enum CodePainter {
    Tokenize(CallbackProp<(SharedString, SharedString), Vec<MarkdownCodeToken>>),
    Grammar(Rc<Grammar>),
}
#[derive(Clone, Debug, PartialEq, JsObject)]
pub struct CodeLanguagePainter {
    kind: SharedString,
    tokenize: crate::CodeLanguageTokenize,
}
/// Carries the upstream language painter with its original tokenizer function.
#[class(interface)]
pub(crate) struct LanguageBridge(CodeLanguagePainter);
#[class]
impl LanguageBridge {
    /// Return the language's tokenizer descriptor.
    pub fn painter(&self) -> CodeLanguagePainter {
        self.0.clone()
    }
}
/// A language from createCodeLanguage or an Astryx language module.
#[derive(Clone, Debug, PartialEq)]
pub struct MarkdownCodeLanguage {
    pub name: SharedString,
    pub identifiers: Vec<SharedString>,
    pub file_extensions: Vec<SharedString>,
    pub file_names: Vec<SharedString>,
    painter: CodePainter,
    origin: Option<KeptJs>,
}
impl MarkdownCodeLanguage {
    pub fn new(
        name: impl Into<SharedString>,
        identifiers: Vec<SharedString>,
        tokenize: CallbackProp<(SharedString, SharedString), Vec<MarkdownCodeToken>>,
    ) -> Self {
        Self {
            name: name.into(),
            identifiers,
            file_extensions: Vec::new(),
            file_names: Vec::new(),
            painter: CodePainter::Tokenize(tokenize),
            origin: None,
        }
    }
    pub(crate) fn with_grammar(
        name: &str,
        identifiers: Vec<SharedString>,
        file_extensions: Vec<SharedString>,
        file_names: Vec<SharedString>,
        grammar: Rc<Grammar>,
    ) -> Self {
        Self {
            name: name.to_owned().into(),
            identifiers,
            file_extensions,
            file_names,
            painter: CodePainter::Grammar(grammar),
            origin: None,
        }
    }
    pub(crate) fn grammar(&self) -> Option<&Rc<Grammar>> {
        if let CodePainter::Grammar(grammar) = &self.painter {
            Some(grammar)
        } else {
            None
        }
    }

    pub(crate) async fn tokens(
        &self,
        code: &str,
        frame: super::callback::CallFrame,
    ) -> Result<Vec<MarkdownCodeToken>, String> {
        Ok(match &self.painter {
            CodePainter::Tokenize(callback) => {
                callback
                    .call_in_frame(frame, (code.to_owned().into(), self.name.clone()))
                    .await?
            }
            CodePainter::Grammar(grammar) => tokenize_line(code, 0, code.len(), grammar),
        })
    }
}
impl JsValue for MarkdownCodeLanguage {
    fn ts_type(types: &mut TsTypes) -> String {
        types.declare("CodeLanguage", |_|"export interface CodeLanguage {readonly name:string;readonly identifiers:ReadonlyArray<string>;readonly fileExtensions:ReadonlyArray<string>;readonly fileNames:ReadonlyArray<string>;readonly '@astryxdesign/core/code-language/v1'?:never}".into())
    }
    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        let name = SharedString::from_js(value.field("name")?.get())?;
        let identifiers = Vec::from_js(value.field("identifiers")?.get())?;
        let file_extensions =
            Option::<Vec<_>>::from_js(value.field("fileExtensions")?.get())?.unwrap_or_default();
        let file_names =
            Option::<Vec<_>>::from_js(value.field("fileNames")?.get())?.unwrap_or_default();
        // Native factories carry the callback as an ordinary function property.
        if value.field("tokenize")?.get().kind() == nsh_core::element::JsKind::Function {
            return Ok(Self {
                name,
                identifiers,
                file_extensions,
                file_names,
                painter: CodePainter::Tokenize(CallbackProp::from_js(
                    value.field("tokenize")?.get(),
                )?),
                origin: Some(KeptJs::from_js(value)?),
            });
        }
        let painter = invoke_static(value, "painter", &[])?;
        let painter = match painter.get().field("kind")?.get().as_string().as_deref() {
            Some("tokenize") => CodePainter::Tokenize(CallbackProp::from_js(
                painter.get().field("tokenize")?.get(),
            )?),
            Some("grammar") => {
                let grammar = painter.get().field("grammar")?;
                let patterns = grammar.get().field("patterns")?;
                let mut rules = Vec::new();
                for at in 0..patterns
                    .get()
                    .array_len()?
                    .ok_or_else(|| value.expected("grammar patterns"))?
                {
                    let rule = patterns.get().index(at)?;
                    let pattern = rule.get().field("regex")?;
                    let source = String::from_js(pattern.get().field("source")?.get())?;
                    let flags = String::from_js(pattern.get().field("flags")?.get())?;
                    let regex = sticky_regex(&source, &flags).map_err(|error| {
                        PropError(format!("Invalid code language pattern: {error}"))
                    })?;
                    rules.push((
                        SharedString::from_js(rule.get().field("type")?.get())?,
                        regex,
                    ));
                }
                CodePainter::Grammar(Rc::new(Grammar {
                    rules,
                    default_type: SharedString::from_js(grammar.get().field("defaultType")?.get())?,
                }))
            }
            _ => return Err(value.expected("a CodeLanguage painter")),
        };
        Ok(Self {
            name,
            identifiers,
            file_extensions,
            file_names,
            painter,
            origin: Some(KeptJs::from_js(value)?),
        })
    }
    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        if let Some(origin) = &self.origin {
            return origin.to_js(host);
        }
        let CodePainter::Tokenize(tokenize) = &self.painter else {
            return Err(PropError("Cannot export a native grammar".into()));
        };
        use nsh_core::element::Ret;
        let object = Instance::new(LanguageBridge(CodeLanguagePainter {
            kind: "tokenize".into(),
            tokenize: tokenize.clone(),
        }))
        .into_js(host)?;
        // Obtain Symbol.for from an existing well-known symbol without eval or
        // assuming that symbols are enumerable as string properties.
        let array = JsOwned::new(host, host.new_array(Vec::new())?);
        let array_proto = array.get().field("constructor")?.get().field("prototype")?;
        let plain = JsOwned::new(host, host.new_object()?);
        let object_ctor = plain.get().field("constructor")?;
        let symbols = invoke_static(
            object_ctor.get(),
            "getOwnPropertySymbols",
            &[array_proto.get()],
        )?;
        let symbol_ctor = symbols.get().index(0)?.get().field("constructor")?;
        let brand = "@astryxdesign/core/code-language/v1"
            .to_string()
            .to_js(host)?;
        let key = invoke_static(symbol_ctor.get(), "for", &[brand.get()])?;
        let descriptor = JsOwned::new(host, host.new_object()?);
        host.set_field(
            descriptor.get().raw(),
            "value",
            true.to_js(host)?.into_raw(),
        )?;
        invoke_static(
            object_ctor.get(),
            "defineProperty",
            &[object.get(), key.get(), descriptor.get()],
        )?;
        for (key, value) in [
            ("name", self.name.to_js(host)?),
            ("identifiers", self.identifiers.to_js(host)?),
            ("fileExtensions", self.file_extensions.to_js(host)?),
            ("fileNames", self.file_names.to_js(host)?),
            ("tokenize", tokenize.to_js(host)?),
        ] {
            host.set_field(object.get().raw(), key, value.into_raw())?;
        }
        Ok(object)
    }
}
impl MarkdownCodeLanguage {
    pub(crate) fn matches_word(&self, word: &str) -> bool {
        self.identifiers
            .iter()
            .any(|id| id.as_ref().eq_ignore_ascii_case(word))
            || self.name.as_ref() == word
    }
}

pub(crate) fn resolve_custom_code_language(
    languages: Option<&MarkdownCodeLanguages>,
    raw_lang: &str,
) -> Option<(bool, MarkdownCodeLanguage)> {
    let list = languages?;
    let trimmed = raw_lang.trim();
    let (is_diff, candidate) = if let Some(rest) = trimmed
        .strip_prefix("diff-")
        .or_else(|| trimmed.strip_prefix("DIFF-"))
    {
        (true, rest)
    } else {
        (false, trimmed)
    };
    if candidate.is_empty() {
        return None;
    }
    // Check full candidate first (handles display names containing spaces like "My Custom DSL"),
    // then the leading fence word. Later entries win per upstream `listedLanguage`.
    let first_word = candidate.split_whitespace().next().unwrap_or(candidate);
    let matched = list
        .0
        .iter()
        .rev()
        .find(|l| l.matches_word(candidate) || l.matches_word(first_word))?
        .clone();
    Some((is_diff, matched))
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct MarkdownCodeLanguages(pub Vec<MarkdownCodeLanguage>);
impl JsValue for MarkdownCodeLanguages {
    fn ts_type(types: &mut TsTypes) -> String {
        format!("ReadonlyArray<{}>", MarkdownCodeLanguage::ts_type(types))
    }
    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        Vec::from_js(value).map(Self)
    }
    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        self.0.to_js(host)
    }
}
fn apply_languages<'a>(
    node: &'a mut JsonValue,
    languages: &'a MarkdownCodeLanguages,
    palette: &'a SyntaxPalette,
    frame: super::callback::CallFrame,
) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<(), String>> + 'a>> {
    Box::pin(async move {
        if node["type"] == "codeBlock" {
            let raw_word = node["language"].as_str().unwrap_or("");
            let (is_diff, word) = if let Some(rest) = raw_word
                .strip_prefix("diff-")
                .or_else(|| raw_word.strip_prefix("DIFF-"))
            {
                (true, rest)
            } else {
                (false, raw_word)
            };
            let Some(language) = languages
                .0
                .iter()
                .rev()
                .find(|l| l.identifiers.iter().any(|id| id.as_ref().eq_ignore_ascii_case(word)))
            else {
                return Ok(());
            };
            let code = node["code"].as_str().unwrap_or("");
            let mut tokens = language.tokens(code, frame).await?;
            tokens.sort_by_key(|t| t.start);
            let mut content = Vec::new();
            let mut at = 0;
            for token in tokens {
                let (Some(start), Some(end)) =
                    (byte_offset(code, token.start), byte_offset(code, token.end))
                else {
                    continue;
                };
                if start < at || end <= start || end > code.len() {
                    continue;
                }
                if start > at {
                    content.push(serde_json::json!({"type":"text","text":&code[at..start]}));
                }
                if let Some(color) = palette.token_hex(&token.r#type) {
                    content.push(serde_json::json!({"type":"textStyle","color":color,"content":[{"type":"text","text":&code[start..end]}]}));
                } else {
                    content.push(serde_json::json!({"type":"text","text":&code[start..end]}));
                }
                at = end;
            }
            if at < code.len() {
                content.push(serde_json::json!({"type":"text","text":&code[at..]}));
            }
            node["content"] = content.into();
            node["language"] = if is_diff {
                format!("diff-{}", language.name)
            } else {
                language.name.to_string()
            }
            .into();
            return Ok(());
        }
        if let Some(items) = node.as_array_mut() {
            for item in items {
                apply_languages(item, languages, palette, frame).await?;
            }
        } else if let Some(map) = node.as_object_mut() {
            for (key, value) in map {
                if key != "data" {
                    apply_languages(value, languages, palette, frame).await?;
                }
            }
        }
        Ok(())
    })
}

fn collect_code_ranges(node: &markdown::mdast::Node, ranges: &mut Vec<(usize, usize)>) {
    use markdown::mdast::Node;
    if matches!(node, Node::Code(_) | Node::InlineCode(_) | Node::Html(_)) {
        if let Some(pos) = node.position() {
            ranges.push((pos.start.offset, pos.end.offset));
        }
    } else if let Some(children) = node.children() {
        for child in children {
            collect_code_ranges(child, ranges);
        }
    }
}
async fn tokenize_syntax(
    source: &str,
    is_final: bool,
    display: &str,
    plugins: &MarkdownPlugins,
    frame: super::callback::CallFrame,
) -> Result<Option<(String, BTreeMap<String, JsonValue>)>, String> {
    if plugins.0.iter().all(|plugin| plugin.syntax.is_empty()) {
        return Ok(None);
    }
    let has_prefix = plugins
        .0
        .iter()
        .flat_map(|plugin| &plugin.syntax)
        .flat_map(|syntax| &syntax.starts_with)
        .any(|prefix| source.contains(prefix.as_ref()));
    if !has_prefix {
        return Ok(None);
    }
    let mut skipped = Vec::new();
    if let Ok(parsed) = markdown::to_mdast(source, &markdown::ParseOptions::gfm()) {
        collect_code_ranges(&parsed, &mut skipped);
    }
    let mut output = String::new();
    let mut extensions = BTreeMap::new();
    let mut at = 0;
    let mut copied = 0;
    let mut changed = false;
    'scan: while at < source.len() {
        if let Some((_, end)) = skipped
            .iter()
            .find(|(start, end)| at >= *start && at < *end)
        {
            at = *end;
            continue;
        }
        let line_start = source[..at].rfind('\n').map_or(0, |n| n + 1);
        let indentation = &source[line_start..at];
        let block_start = indentation.len() <= 3 && indentation.chars().all(|c| c == ' ');
        let escaped = source[..at]
            .chars()
            .rev()
            .take_while(|c| *c == '\\')
            .count()
            % 2
            == 1;
        if !escaped {
            for plugin in &plugins.0 {
                for syntax in &plugin.syntax {
                    if syntax.display.as_ref() == "block" && (!block_start || display == "inline") {
                        continue;
                    }
                    if !syntax
                        .starts_with
                        .iter()
                        .any(|prefix| source[at..].starts_with(prefix.as_ref()))
                    {
                        continue;
                    }
                    let offset = utf16_offset(source, at);
                    let end = (offset + syntax.max_span).min(source.encode_utf16().count());
                    let result = syntax
                        .tokenize
                        .call_in_frame(
                            frame,
                            MarkdownTokenizerInput {
                                source: source.to_owned().into(),
                                offset,
                                end,
                                is_final,
                                context: syntax.display.clone(),
                                line_start: utf16_offset(source, line_start),
                                column: source[line_start..at].encode_utf16().count(),
                            },
                        )
                        .await?;
                    match result["status"].as_str() {
                        Some("no-match") => continue,
                        Some("defer") if !is_final => {
                            output.push_str(&source[copied..at]);
                            copied = source.len();
                            changed = true;
                            break 'scan;
                        }
                        Some("defer") => continue,
                        Some("match") => {
                            let consumed = result["end"]
                                .as_u64()
                                .ok_or("Markdown tokenizer match has no end")?
                                as usize;
                            if consumed <= offset || consumed > end {
                                return Err(format!(
                                    "Markdown tokenizer {} returned an invalid range",
                                    plugin.name
                                ));
                            }
                            let end_byte = byte_offset(source, consumed)
                                .ok_or("Markdown tokenizer split a UTF-16 surrogate pair")?;
                            let mut extension = result["node"].clone();
                            if extension["type"] != "extension"
                                || extension["plugin"] != plugin.name.as_ref()
                                || extension["display"] != syntax.display.as_ref()
                            {
                                return Err(format!(
                                    "Markdown tokenizer {} returned a foreign node",
                                    plugin.name
                                ));
                            }
                            if !plugin
                                .renderers
                                .contains_key(extension["name"].as_str().unwrap_or(""))
                            {
                                return Err(format!(
                                    "Markdown tokenizer {} has no renderer for its node",
                                    plugin.name
                                ));
                            }
                            extension["source"] = source[at..end_byte].into();
                            let line = source[..at].bytes().filter(|c| *c == b'\n').count() + 1;
                            let end_line =
                                source[..end_byte].bytes().filter(|c| *c == b'\n').count() + 1;
                            let end_line_start =
                                source[..end_byte].rfind('\n').map_or(0, |n| n + 1);
                            extension["position"] = serde_json::json!({"start":{"offset":offset,"line":line,"column":source[line_start..at].encode_utf16().count()+1},"end":{"offset":consumed,"line":end_line,"column":source[end_line_start..end_byte].encode_utf16().count()+1}});
                            let placeholder = format!("\u{e000}astryx{}\u{e001}", extensions.len());
                            output.push_str(&source[copied..at]);
                            if syntax.display.as_ref() == "block" {
                                output.push_str("\n\n");
                            }
                            output.push_str(&placeholder);
                            if syntax.display.as_ref() == "block" {
                                output.push_str("\n\n");
                            }
                            extensions.insert(placeholder, extension);
                            changed = true;
                            copied = end_byte;
                            at = end_byte;
                            continue 'scan;
                        }
                        _ => {
                            return Err(format!(
                                "Markdown tokenizer {} returned an invalid status",
                                plugin.name
                            ));
                        }
                    }
                }
            }
        }
        at += source[at..].chars().next().unwrap().len_utf8();
    }
    if !changed {
        return Ok(None);
    }
    output.push_str(&source[copied..]);
    Ok(Some((output, extensions)))
}
fn install_syntax(node: &mut JsonValue, extensions: &BTreeMap<String, JsonValue>) {
    if node["type"] == "paragraph" {
        if let Some(content) = node["content"].as_array() {
            if content.len() == 1 && content[0]["type"] == "text" {
                let text = content[0]["text"].as_str().unwrap_or("").trim();
                if let Some(extension) = extensions
                    .get(text)
                    .filter(|extension| extension["display"] == "block")
                {
                    *node = serde_json::json!({"type":"custom","name":EXTENSION_NODE,"text":extension["source"],"data":extension});
                    return;
                }
            }
        }
    }
    if let Some(items) = node.as_array_mut() {
        let mut next = Vec::new();
        for mut item in std::mem::take(items) {
            if item["type"] == "text" {
                let text = item["text"].as_str().unwrap_or("");
                let mut at = 0;
                while let Some(relative) = text[at..].find('\u{e000}') {
                    let begin = at + relative;
                    let Some(end_rel) = text[begin..].find('\u{e001}') else {
                        break;
                    };
                    let end = begin + end_rel + '\u{e001}'.len_utf8();
                    let Some(extension) = extensions.get(&text[begin..end]) else {
                        break;
                    };
                    if begin > at {
                        next.push(serde_json::json!({"type":"text","text":&text[at..begin]}));
                    }
                    next.push(serde_json::json!({"type":"custom","name":EXTENSION_NODE,"text":extension["source"],"data":extension}));
                    at = end;
                }
                if at < text.len() {
                    next.push(serde_json::json!({"type":"text","text":&text[at..]}));
                }
            } else {
                install_syntax(&mut item, extensions);
                next.push(item);
            }
        }
        *items = next;
    } else if let Some(map) = node.as_object_mut() {
        for (key, value) in map {
            if key != "data" {
                install_syntax(value, extensions)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nsh_base::text_view::{Block, Inline, Parser};
    use std::{
        future::Future,
        pin::pin,
        sync::Arc,
        task::{Context, Poll, Wake, Waker},
    };
    struct NoWake;
    impl Wake for NoWake {
        fn wake(self: Arc<Self>) {}
    }
    fn ready<F: Future>(future: F) -> F::Output {
        let waker = Waker::from(Arc::new(NoWake));
        let mut context = Context::from_waker(&waker);
        let mut future = pin!(future);
        match future.as_mut().poll(&mut context) {
            Poll::Ready(value) => value,
            Poll::Pending => panic!("native test callback unexpectedly suspended"),
        }
    }
    fn run(
        source: &str,
        plugins: MarkdownPlugins,
        inline: MarkdownInlinePlugins,
        languages: MarkdownCodeLanguages,
    ) -> PreparedMarkdown {
        run_with_palette(source, plugins, inline, languages, SyntaxPalette::default())
    }
    fn run_with_palette(
        source: &str,
        plugins: MarkdownPlugins,
        inline: MarkdownInlinePlugins,
        languages: MarkdownCodeLanguages,
        palette: SyntaxPalette,
    ) -> PreparedMarkdown {
        ready(apply_markdown_plugins(
            source.to_owned().into(),
            true,
            super::super::callback::CallFrame::Posted,
            "block".into(),
            &Parser::new().markdown(source),
            plugins,
            inline,
            languages,
            palette,
            |source| Parser::new().markdown(source),
        ))
        .unwrap()
    }
    #[test]
    fn transforms_receive_source_and_utf16_positions_and_keep_structured_output() {
        let plugin = MarkdownPlugin::transform(
            "replace",
            CallbackProp::sync(
                |(mut ast, context): (JsonValue, MarkdownTransformContext)| {
                    assert_eq!(context.source.as_ref(), "# A😀B\n\ntext");
                    assert!(context.is_final);
                    assert_eq!(ast["children"][0]["position"]["end"]["offset"], 6);
                    ast["children"][1]["children"] = serde_json::json!([{"type":"strong","children":[{"type":"text","value":"changed"}]}]);
                    ast
                },
            ),
        );
        let prepared = run(
            "# A😀B\n\ntext",
            MarkdownPlugins(vec![plugin]),
            MarkdownInlinePlugins::default(),
            MarkdownCodeLanguages::default(),
        );
        assert_eq!(prepared.document.plain_text(), "A😀B\n\nchanged");
        assert!(
            matches!(&prepared.document.blocks[1], Block::Paragraph { content, .. } if matches!(&content[0], Inline::Strong { .. }))
        );
    }
    #[test]
    fn inline_plugins_replace_prose_only_and_keep_unicode_boundaries() {
        let plugin = MarkdownInlinePlugin::literal("世界", |props| {
            text(format!("hello {}", props.matched.text())).into_element()
        });
        let prepared = run(
            "Hi 世界 **世界** `世界`\n\n```text\n世界\n```",
            MarkdownPlugins::default(),
            MarkdownInlinePlugins(vec![plugin]),
            MarkdownCodeLanguages::default(),
        );
        assert_eq!(prepared.renderers.len(), 2);
        assert!(prepared.document.plain_text().contains("Hi 世界 世界 世界"));
        assert!(matches!(&prepared.document.blocks[1],Block::CodeBlock(code) if code.code=="世界"));
    }
    #[test]
    fn code_language_callbacks_preserve_copy_text_and_use_last_matching_language() {
        let language = MarkdownCodeLanguage::new(
            "Custom",
            vec!["custom".into()],
            CallbackProp::sync(|(code, name): (SharedString, SharedString)| {
                assert_eq!(name.as_ref(), "Custom");
                assert_eq!(code.as_ref(), "let 😀");
                vec![MarkdownCodeToken {
                    r#type: "keyword".into(),
                    start: 0,
                    end: 3,
                }]
            }),
        );
        let prepared = run(
            "```custom\nlet 😀\n```",
            MarkdownPlugins::default(),
            MarkdownInlinePlugins::default(),
            MarkdownCodeLanguages(vec![language]),
        );
        let Block::CodeBlock(code) = &prepared.document.blocks[0] else {
            panic!("missing code")
        };
        assert_eq!(code.code, "let 😀");
        assert_eq!(code.language.as_deref(), Some("Custom"));
        assert!(
            matches!(&code.content[0], Inline::TextStyle { color: Some(c), .. } if c == "#6b187c")
        );
        assert_eq!(
            code.content
                .iter()
                .map(Inline::plain_text)
                .collect::<String>(),
            code.code
        );

        let dark_language = MarkdownCodeLanguage::new(
            "Custom",
            vec!["custom".into()],
            CallbackProp::sync(|_| {
                vec![MarkdownCodeToken {
                    r#type: "keyword".into(),
                    start: 0,
                    end: 3,
                }]
            }),
        );
        let dark_prepared = run_with_palette(
            "```custom\nlet 😀\n```",
            MarkdownPlugins::default(),
            MarkdownInlinePlugins::default(),
            MarkdownCodeLanguages(vec![dark_language]),
            SyntaxPalette::with_dark(true),
        );
        let Block::CodeBlock(dark_code) = &dark_prepared.document.blocks[0] else {
            panic!("missing dark code")
        };
        assert!(
            matches!(&dark_code.content[0], Inline::TextStyle { color: Some(c), .. } if c == "#efa8ff")
        );
    }
    #[test]
    fn source_lines_keep_one_based_inclusive_fence_locations() {
        let mut plugin =
            MarkdownPlugin::transform("source-lines", CallbackProp::sync(|(ast, _)| ast));
        plugin.source_lines = true;
        let prepared = run(
            "Intro\n\n```rs\nlet x = 1;\n```",
            MarkdownPlugins(vec![plugin]),
            MarkdownInlinePlugins::default(),
            MarkdownCodeLanguages::default(),
        );
        let Block::Custom(envelope) = &prepared.document.blocks[1] else {
            panic!("missing source line envelope")
        };
        assert_eq!(envelope.name, "astryx-source-lines");
        assert_eq!(envelope.attributes["sourceLineStart"], "3");
        assert_eq!(envelope.attributes["sourceLineEnd"], "5");
        assert!(
            matches!(&envelope.children[0], Block::CodeBlock(code) if code.code == "let x = 1;")
        );
    }
    #[test]
    fn heading_links_normalize_and_deduplicate_headings_at_every_depth() {
        let mut plugin =
            MarkdownPlugin::transform("heading-links", CallbackProp::sync(|(ast, _)| ast));
        plugin.heading_links = Some(HeadingLinks {
            heading_id_prefix: Some("docs".into()),
            permalink_base_url: "https://example.com/guide".into(),
        });
        let prepared = run(
            "# Ａ \"Title\"\n\n> ## A Title\n\n# ???",
            MarkdownPlugins(vec![plugin]),
            MarkdownInlinePlugins::default(),
            MarkdownCodeLanguages::default(),
        );
        assert_eq!(
            prepared.heading_link("docs--a-title"),
            Some("https://example.com/guide#docs--a-title")
        );
        assert_eq!(
            prepared.heading_link("docs--a-title-1"),
            Some("https://example.com/guide#docs--a-title-1")
        );
        assert_eq!(
            prepared.heading_link("docs--section"),
            Some("https://example.com/guide#docs--section")
        );
    }
    #[test]
    fn tokenizers_receive_bounded_source_and_render_extensions_outside_code() {
        let mut plugin = MarkdownPlugin::transform("mention", CallbackProp::sync(|(ast, _)| ast));
        plugin.syntax.push(MarkdownSyntax{display:"inline".into(),starts_with:vec!["@[".into()],max_span:30,tokenize:CallbackProp::sync(|input:MarkdownTokenizerInput|{
            let start=byte_offset(&input.source,input.offset).unwrap();
            let end=input.source[start..].find(']').map(|n|utf16_offset(&input.source,start+n+1)).unwrap();
            assert!(end<=input.end);
            serde_json::json!({"status":"match","end":end,"node":{"type":"extension","plugin":"mention","name":"user","display":"inline","data":{"name":"A"}}})
        })});
        plugin.renderers.insert(
            "user".into(),
            MarkdownRenderer::new(|props: &MarkdownExtensionProps| {
                text(props.node["data"]["name"].as_str().unwrap().to_owned())
            }),
        );
        plugin.text_renderers.insert(
            "user".into(),
            CallbackProp::sync(|node: JsonValue| {
                node["data"]["name"].as_str().unwrap().to_owned().into()
            }),
        );
        let prepared = run(
            "Hi @[A] and `@[A]`",
            MarkdownPlugins(vec![plugin]),
            MarkdownInlinePlugins::default(),
            MarkdownCodeLanguages::default(),
        );
        assert_eq!(prepared.renderers.len(), 1);
        assert_eq!(prepared.document.plain_text(), "Hi A and @[A]");
    }
}

fn inline_hash(matched: &MarkdownMatch) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut state = std::collections::hash_map::DefaultHasher::new();
    matched.data().to_string().hash(&mut state);
    state.finish()
}

fn native_text(node: &JsonValue) -> String {
    match node["type"].as_str() {
        Some("text" | "custom") => node["text"].as_str().unwrap_or("").to_owned(),
        Some("code") => node["code"].as_str().unwrap_or("").to_owned(),
        Some("math") => node["tex"].as_str().unwrap_or("").to_owned(),
        Some("image") => node["alt"].as_str().unwrap_or("").to_owned(),
        _ => node["content"]
            .as_array()
            .into_iter()
            .flatten()
            .map(native_text)
            .collect(),
    }
}
fn project_heading_links(
    node: &mut JsonValue,
    config: &HeadingLinks,
    counts: &mut BTreeMap<String, usize>,
    links: &mut BTreeMap<String, String>,
) {
    use unicode_normalization::{UnicodeNormalization, char::is_combining_mark};
    if node["type"] == "heading" {
        let label = node["content"]
            .as_array()
            .into_iter()
            .flatten()
            .map(native_text)
            .collect::<String>();
        let mut slug = String::new();
        let mut separator = false;
        for ch in label.nfkc().flat_map(char::to_lowercase) {
            if ch == '\'' || ch == '"' {
                continue;
            }
            if ch.is_alphanumeric() && !is_combining_mark(ch) {
                if separator && !slug.is_empty() {
                    slug.push('-');
                }
                separator = false;
                slug.push(ch);
            } else {
                separator = true;
            }
        }
        if slug.is_empty() {
            slug = "section".into();
        }
        let mut count = *counts.get(&slug).unwrap_or(&0);
        let mut candidate = if count == 0 {
            slug.clone()
        } else {
            format!("{slug}-{count}")
        };
        while counts.contains_key(&candidate) {
            count += 1;
            candidate = format!("{slug}-{count}");
        }
        counts.insert(slug, count + 1);
        counts.insert(candidate.clone(), 0);
        let id = match config
            .heading_id_prefix
            .as_deref()
            .filter(|prefix| !prefix.is_empty())
        {
            Some(prefix) => format!("{prefix}--{candidate}"),
            None => candidate,
        };
        links.insert(id.clone(), format!("{}#{id}", config.permalink_base_url));
        node["anchor"] = id.into();
    }
    if let Some(items) = node.as_array_mut() {
        for item in items {
            project_heading_links(item, config, counts, links)
        }
    } else if let Some(map) = node.as_object_mut() {
        for (key, value) in map {
            if key != "data" {
                project_heading_links(value, config, counts, links)
            }
        }
    }
}
