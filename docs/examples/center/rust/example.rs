use astryx_nsh::{
    CenterAxis, SpacingStep, StackAlignment, StackDirection, TextColor, TextType, center, heading,
    stack,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    view().p(px(24.)).child(
        center()
            .axis(CenterAxis::Both)
            .width(DefiniteLength::from(relative(1.)))
            .height(DefiniteLength::from(px(240.)))
            .child(
                stack()
                    .direction(StackDirection::Vertical)
                    .gap(SpacingStep::from(2.))
                    .h_align(Some(StackAlignment::Center))
                    .child(heading(4, "Centered content"))
                    .child(
                        astryx_nsh::text("Horizontally and vertically aligned.")
                            .text_type(TextType::Body)
                            .color(Some(TextColor::Secondary)),
                    ),
            ),
    )
}
