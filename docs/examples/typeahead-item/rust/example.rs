use astryx_nsh::{SearchableItem, typeahead_item};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    view().gap(px(12.)).child(
        typeahead_item()
            .item(SearchableItem {
                id: "acme".into(),
                label: "Acme".into(),
                ..Default::default()
            })
            .description("Workspace"),
    )
}
