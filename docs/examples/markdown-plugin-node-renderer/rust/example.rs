use astryx_nsh::{
    CallbackProp, MarkdownExtensionNode, MarkdownExtensionProps, MarkdownPlugin, MarkdownPlugins,
    markdown_plugin_node_renderer, text, v_stack,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let plugin = MarkdownPlugin::transform("probe", CallbackProp::sync(|(ast, _)| ast))
        .with_renderer(
            "badge",
            |props: &MarkdownExtensionProps| {
                let source = props
                    .node
                    .get("source")
                    .and_then(|value| value.as_str())
                    .or_else(|| {
                        props
                            .node
                            .get("data")
                            .and_then(|data| data.get("label"))
                            .and_then(|value| value.as_str())
                    })
                    .unwrap_or_default();
                text(format!("Custom node: {source}")).into_element()
            },
        )
        .with_text_renderer("badge", |node| {
            let source = node
                .get("source")
                .and_then(|value| value.as_str())
                .unwrap_or("custom node");
            SharedString::from(format!("custom node {source}"))
        });
    let fallback_plugins = MarkdownPlugins(vec![plugin.clone()]);
    v_stack()
        .gap(12.0)
        .p(px(24.))
        .child(
            markdown_plugin_node_renderer()
                .plugins(MarkdownPlugins(vec![plugin]))
                .node(MarkdownExtensionNode::new(
                    "probe",
                    "badge",
                    "block",
                    Some(SharedString::from("Deployment ready")),
                )),
        )
        .child(
            markdown_plugin_node_renderer()
                .plugins(fallback_plugins)
                .node(MarkdownExtensionNode::new(
                    "missing",
                    "badge",
                    "block",
                    Some(SharedString::from("Fallback source text")),
                )),
        )
}
