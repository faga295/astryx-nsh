//! Renders one Markdown plugin extension node exactly as `Markdown` does.
use super::markdown_plugins::{MarkdownExtensionProps, MarkdownPlugins};
use nsh_core::{
    JsonValue,
    element::{JsHost, JsIn, JsOwned, JsValue, PropError, TsTypes},
    prelude::*,
};
use std::{
    collections::hash_map::DefaultHasher,
    hash::{Hash, Hasher},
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
        if raw.get("plugin").and_then(JsonValue::as_str).is_none()
            || raw.get("name").and_then(JsonValue::as_str).is_none()
        {
            return Err(value.expected("a Markdown extension node with plugin and name"));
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
    let owner = Owner::current();
    let host = cx.__host();
    let projected = signal(None::<SharedString>);
    effect(move || {
        let node = props.node.get();
        let plugins = props.plugins.get();
        let plugin_name = node.plugin().to_owned();
        let name = node.name().to_owned();
        if node.source().is_some() {
            projected.set(None);
            return;
        }
        let plugin = plugins.0.into_iter().find(|plugin| plugin.name.as_ref() == plugin_name);
        let Some(callback) = plugin.and_then(|plugin| plugin.text_renderer_for(&name)) else {
            projected.set(None);
            return;
        };
        let done = callback.call(node.0.clone());
        owner.run(|| {
            spawn(async move {
                if let Ok(text) = done.await {
                    projected.set(Some(text));
                }
            });
        });
    });
    dynamic(move || {
        let node = props.node.get();
        let plugins = props.plugins.get();
        let plugin_name = node.plugin().to_owned();
        let name = node.name().to_owned();
        let renderer = plugins
            .0
            .iter()
            .find(|plugin| plugin.name.as_ref() == plugin_name)
            .and_then(|plugin| plugin.renderer_for(&name));
        if let Some(renderer) = renderer {
            let mut hasher = DefaultHasher::new();
            node.0.to_string().hash(&mut hasher);
            let key = format!(
                "markdown-plugin-node:{plugin_name}:{name}:{:x}",
                hasher.finish()
            );
            return renderer
                .render(
                    host,
                    key,
                    MarkdownExtensionProps {
                        node: node.0.clone(),
                    },
                )
                .into_element();
        }
        let fallback = node
            .source()
            .or_else(|| projected.get())
            .unwrap_or_default();
        if fallback.is_empty() {
            return view().into_element();
        }
        crate::text(fallback).into_element()
    })
}
