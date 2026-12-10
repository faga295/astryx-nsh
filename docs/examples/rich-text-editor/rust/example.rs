use astryx_nsh::{NodeContent, rich_text_editor, rich_text_editor_toolbar};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    view().p(px(24.0)).child(
        view().w(px(480.0)).max_w(relative(1.0)).child(
            rich_text_editor()
                .label("Release notes")
                .description("Capture formatted context for your team.")
                .placeholder("Write an update…")
                .toolbar(NodeContent::element(rich_text_editor_toolbar()))
                .min_height(Some(DefiniteLength::from(px(112.0)))),
        ),
    )
}
