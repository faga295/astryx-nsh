use astryx_nsh::{NodeContent, item};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    view().p(px(24.)).child(
        item()
            .label(NodeContent::from("Item label"))
            .description(Some(NodeContent::from("Supporting text"))),
    )
}
