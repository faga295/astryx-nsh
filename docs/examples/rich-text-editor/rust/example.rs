use astryx_nsh::{
    NodeContent, markdown_to_editor_state_json, rich_text_editor, rich_text_editor_toolbar,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let value = signal(SharedString::from(markdown_to_editor_state_json(
        "Write **formatted** notes here.",
    )));
    view().p(px(24.0)).child(
        rich_text_editor()
            .label("Notes")
            .value(move || Some(value.get()))
            .toolbar(NodeContent::element(rich_text_editor_toolbar()))
            .on_change(move |next: &SharedString| value.set(next.clone())),
    )
}
