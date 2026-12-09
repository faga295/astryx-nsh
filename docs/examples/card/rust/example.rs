use astryx_nsh::{NodeContent, SpacingStep, TextType, card, heading, v_stack};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    view().p(px(24.)).child(
        card().children(Some(NodeContent::new(|| {
            v_stack()
                .gap(SpacingStep::from(2.))
                .child(heading(3, "Card Title"))
                .child(
                    astryx_nsh::text(
                        "Card content goes here. This is a standard card with a heading and body text.",
                    )
                    .text_type(TextType::Body),
                )
        }))),
    )
}
