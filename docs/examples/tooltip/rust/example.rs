use astryx_nsh::{ButtonVariant, NodeContent, button, tooltip};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    view().p(px(24.)).child(
        tooltip()
            .content("Helpful tooltip text")
            .children(Some(NodeContent::new(|| {
                button("Hover me").variant(ButtonVariant::Secondary)
            }))),
    )
}
