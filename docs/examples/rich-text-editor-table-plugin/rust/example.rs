use astryx_nsh::{NodeContent, rich_text_editor, rich_text_editor_table_plugin};
use nsh_core::prelude::*;

const INITIAL_TABLE: &str = "| Name | Role |\n| --- | --- |\n| Alice | Maintainer |\n| Bob | Reviewer |";

pub fn scene() -> impl IntoElement {
    view().p(px(24.0)).child(
        rich_text_editor()
            .label("Team roster")
            .default_value(INITIAL_TABLE)
            .plugins(NodeContent::element(
                rich_text_editor_table_plugin().has_cell_merge(true),
            )),
    )
}
