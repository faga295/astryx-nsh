use astryx_nsh::{
    NodeContent, TextColor, TextSize, editor_state_json_to_markdown_strict, rich_text_editor,
    rich_text_editor_toolbar, text, v_stack,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let md = signal(SharedString::from("Format this line"));
    v_stack()
        .gap(3.)
        .child(
            rich_text_editor()
                .label("Summary")
                .default_value("Format this line")
                .toolbar(NodeContent::element(rich_text_editor_toolbar()))
                .on_change(move |json: &SharedString| {
                    md.set(
                        editor_state_json_to_markdown_strict(json)
                            .unwrap_or_default()
                            .into(),
                    );
                }),
        )
        .child(
            text(move || format!("Output: {}", md.get()))
                .size(TextSize::Small)
                .color(TextColor::Secondary),
        )
}
