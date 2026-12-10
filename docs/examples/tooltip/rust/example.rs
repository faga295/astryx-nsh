use astryx_nsh::{LayerPlacement, NodeContent, button, tooltip};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    view().p(px(24.)).child(
        tooltip()
            .content("This is a helpful tooltip")
            .placement(LayerPlacement::Above)
            .children(Some(NodeContent::new(|| button("Hover me")))),
    )
}
