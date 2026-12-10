use astryx_nsh::{
    CodeBlockLength, NodeContent, SpacingStep, StackDirection, TextColor, TextType, card, heading,
    stack,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    view().p(px(24.)).child(
        card()
            .width(Some(CodeBlockLength::Points(320.)))
            .children(Some(NodeContent::new(|| {
                stack()
                    .direction(StackDirection::Vertical)
                    .gap(SpacingStep::from(2.))
                    .child(heading(4, "Card title"))
                    .child(
                        astryx_nsh::text(
                            "Cards group related content with a border and background. Use them for profiles, settings panels, or data summaries.",
                        )
                        .text_type(TextType::Body)
                        .color(Some(TextColor::Secondary)),
                    )
            }))),
    )
}
