use astryx_nsh::{NodeContent, button, tooltip};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    view().gap(px(12.)).child(
        tooltip()
            .content("Save this document")
            .children(Some(NodeContent::new(|| button("Save")))),
    )
}
