use astryx_nsh::{markdown_to_editor_state_json, rich_text_view};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let value = markdown_to_editor_state_json(
        "## Architecture Note\n\nRichTextView renders **serialized Lexical JSON** using Astryx typography and `inline code`.",
    );
    view().p(px(24.0)).child(rich_text_view().value(value))
}
