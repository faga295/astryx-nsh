use astryx_nsh::{
    NodeContent, TextColor, TextSize, editor_state_json_to_markdown_strict,
    markdown_to_editor_state_json, rich_text_editor, rich_text_editor_auto_link_plugin,
    rich_text_editor_toolbar, text, v_stack,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let initial = markdown_to_editor_state_json("Ship **clean** release notes.");
    let json = signal(SharedString::from(initial.clone()));
    v_stack()
        .gap(3.)
        .child(
            rich_text_editor()
                .label("Release notes")
                .default_value(initial)
                .toolbar(NodeContent::element(rich_text_editor_toolbar()))
                .plugins(NodeContent::element(rich_text_editor_auto_link_plugin()))
                .show_preview(true)
                .on_change(move |next: &SharedString| json.set(next.clone())),
        )
        .child(
            text(move || {
                let md = editor_state_json_to_markdown_strict(&json.get()).unwrap_or_default();
                format!("Markdown: {md}")
            })
            .size(TextSize::Small)
            .color(TextColor::Secondary),
        )
}
