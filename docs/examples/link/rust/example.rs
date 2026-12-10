use astryx_nsh::{NodeContent, link};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    view().p(px(24.)).child(
        link(NodeContent::from("Documentation"))
            .href("#")
            .is_standalone(true)
            .on_click(|e| e.prevent_default()),
    )
}
