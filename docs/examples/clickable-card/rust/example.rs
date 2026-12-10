use astryx_nsh::{
    CodeBlockLength, NodeContent, StackDirection, TextColor, TextType, clickable_card, heading,
    stack, text,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    view().p(px(24.0)).child(
        clickable_card()
            .label("Settings")
            .href("#")
            .width(Some(CodeBlockLength::Points(320.0)))
            .children(Some(NodeContent::element(
                stack()
                    .direction(StackDirection::Vertical)
                    .gap(2.0)
                    .child(heading(4, "Settings"))
                    .child(
                        text(
                            "Click anywhere on this card to navigate. Nested buttons and links work independently.",
                        )
                        .text_type(TextType::Body)
                        .color(Some(TextColor::Secondary)),
                    ),
            ))),
    )
}
