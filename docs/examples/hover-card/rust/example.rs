use astryx_nsh::{NodeContent, button, hover_card};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    view().gap(px(12.)).child(
        hover_card()
            .label("Contributor details")
            .content("Maintains the editor")
            .children(Some(NodeContent::new(|| button("Contributor")))),
    )
}
