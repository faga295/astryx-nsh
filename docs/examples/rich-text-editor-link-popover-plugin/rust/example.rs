use astryx_nsh::{NodeContent, rich_text_editor, rich_text_editor_link_popover_plugin};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    view().p(px(24.0)).child(
        rich_text_editor()
            .label("References")
            .default_value("Read the [Astryx docs](https://example.com) for details.")
            .plugins(NodeContent::element(rich_text_editor_link_popover_plugin())),
    )
}
