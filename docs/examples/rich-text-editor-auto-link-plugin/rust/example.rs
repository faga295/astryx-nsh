use astryx_nsh::{NodeContent, rich_text_editor, rich_text_editor_auto_link_plugin};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    view().p(px(24.0)).child(
        rich_text_editor()
            .label("Notes")
            .placeholder("Type https://example.com followed by a space")
            .plugins(NodeContent::element(rich_text_editor_auto_link_plugin())),
    )
}
