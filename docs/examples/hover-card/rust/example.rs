use astryx_nsh::{NodeContent, TextType, hover_card, link, text as astryx_text};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    view().p(px(24.)).child(
        hover_card()
            .content(NodeContent::new(|| {
                astryx_text("Additional details shown on hover.").text_type(TextType::Body)
            }))
            .children(Some(NodeContent::new(|| {
                link(NodeContent::from("Hover for details"))
                    .href("#")
                    .on_click(|e| e.prevent_default())
            }))),
    )
}
