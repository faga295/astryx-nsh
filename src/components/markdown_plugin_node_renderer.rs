//! Renders one Markdown plugin extension node exactly as `Markdown` does.
use super::markdown_plugins::{MarkdownExtensionProps, MarkdownPlugins};
use crate::theme;
use nsh_core::{
    JsonValue,
    element::{JsHost, JsIn, JsOwned, JsValue, PropError, TsTypes},
    prelude::*,
};

/// One extension node from a parse with the supplied plugins.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MarkdownExtensionNode(pub JsonValue);

impl MarkdownExtensionNode {
    pub fn raw(&self) -> &JsonValue {
        &self.0
    }
    /// Build a custom extension node from its plugin, node name, display mode and optional source.
    pub fn new(
        plugin: impl Into<SharedString>,
        name: impl Into<SharedString>,
        display: impl Into<SharedString>,
        source: Option<SharedString>,
    ) -> Self {
        let plugin: SharedString = plugin.into();
        let name: SharedString = name.into();
        let display: SharedString = display.into();
        let mut value = serde_json::json!({
            "type": "extension",
            "plugin": plugin.as_ref(),
            "name": name.as_ref(),
            "display": display.as_ref(),
            "data": {},
        });
        if let Some(source) = source {
            value["source"] = serde_json::json!(source.as_ref());
        }
        Self(value)
    }
    /// Attach structured node data to this extension node.
    pub fn with_data(mut self, data: JsonValue) -> Self {
        self.0["data"] = data;
        self
    }
    fn plugin(&self) -> &str {
        self.0.get("plugin").and_then(JsonValue::as_str).unwrap_or("")
    }
    fn name(&self) -> &str {
        self.0.get("name").and_then(JsonValue::as_str).unwrap_or("")
    }
    fn source(&self) -> Option<SharedString> {
        self.0
            .get("source")
            .and_then(JsonValue::as_str)
            .map(|value| value.to_owned().into())
    }
}

impl JsValue for MarkdownExtensionNode {
    fn ts_type(types: &mut TsTypes) -> String {
        types.declare("MarkdownExtensionNode", |_| {
            "export interface MarkdownExtensionNode { readonly type: string; readonly plugin: string; readonly name: string; readonly display?: 'inline' | 'block'; readonly source?: string; readonly data?: unknown; readonly [key: string]: unknown }".into()
        })
    }
    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        let raw = JsonValue::from_js(value)?;
        if !raw.is_object() {
            return Err(value.expected("a Markdown extension node"));
        }
        if raw.get("type").and_then(JsonValue::as_str) != Some("extension")
            || raw.get("plugin").and_then(JsonValue::as_str).is_none()
            || raw.get("name").and_then(JsonValue::as_str).is_none()
        {
            return Err(value.expected("a Markdown extension node"));
        }
        Ok(Self(raw))
    }
    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        self.0.to_js(host)
    }
}

#[derive(Clone, Debug, PartialEq, Props)]
pub struct MarkdownPluginNodeRendererProps {
    /// The plugins the node was parsed with, as passed to `Markdown`.
    pub plugins: Prop<MarkdownPlugins>,
    /// One extension node from a parse with those plugins.
    pub node: Prop<MarkdownExtensionNode>,
}

/// Renders one parsed extension node exactly as `Markdown` renders it, with no element of its own.
#[component]
pub fn MarkdownPluginNodeRenderer(
    props: MarkdownPluginNodeRendererProps,
    cx: Scope<NoEvent>,
) -> impl IntoElement {
    theme::enable_icon_foreground_inheritance();
    let owner = Owner::current();
    let host = cx.__host();
    let projected = signal(None::<SharedString>);
    let projected_generation = stored(0u64);
    effect(move || {
        let node = props.node.get();
        let plugins = props.plugins.get();
        let generation = projected_generation.get().wrapping_add(1);
        projected_generation.replace(generation);
        projected.set(None);
        if node.source().is_some() {
            return;
        }
        let plugin_name = node.plugin().to_owned();
        let name = node.name().to_owned();
        let plugin = plugins
            .0
            .into_iter()
            .find(|plugin| plugin.name.as_ref() == plugin_name);
        let Some(callback) = plugin.and_then(|plugin| plugin.text_renderer_for(&name)) else {
            return;
        };
        let done = callback.call(node.0.clone());
        let task = owner.run(|| {
            spawn(async move {
                let result = done.await.ok();
                if projected_generation.get() == generation {
                    projected.set(result);
                }
            })
        });
        cleanup(move || task.cancel());
    });
    dynamic(move || {
        let node = props.node.get();
        let plugins = props.plugins.get();
        let plugin_name = node.plugin().to_owned();
        let name = node.name().to_owned();
        let plugin = plugins
            .0
            .iter()
            .find(|plugin| plugin.name.as_ref() == plugin_name);
        let renderer = plugin.and_then(|plugin| plugin.renderer_for(&name));
        if let Some(renderer) = renderer {
            let identity = plugin
                .and_then(|plugin| plugin.renderer_identity(&name))
                .unwrap_or(0);
            let key = format!("markdown-plugin-node:{plugin_name}:{name}:{identity}");
            let rendered = renderer.render_snapshot(
                host,
                key,
                MarkdownExtensionProps {
                    node: node.0.clone(),
                },
            );
            return view()
                .text_color(theme::foreground())
                .child(rendered)
                .into_element();
        }
        let fallback = node
            .source()
            .or_else(|| projected.get())
            .unwrap_or_default();
        if fallback.is_empty() {
            return dynamic(|| ());
        }
        crate::text(fallback).into_element()
    })
}
