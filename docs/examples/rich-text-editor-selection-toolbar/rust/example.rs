use astryx_nsh::{NodeContent, rich_text_editor, rich_text_editor_selection_toolbar};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    view().p(px(24.0)).child(
        rich_text_editor()
            .label("Draft")
            .default_value("Select any phrase here to format it inline.")
            .plugins(NodeContent::element(rich_text_editor_selection_toolbar())),
    )
}
