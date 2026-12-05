use astryx_nsh::{NodeContent, button, toolbar};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    view().gap(px(12.)).child(
        toolbar()
            .label("Editor")
            .start_content(Some(NodeContent::new(|| button("Undo"))))
            .end_content(Some(NodeContent::new(|| button("Publish")))),
    )
}
