use astryx_nsh::{StackDirection, TextType, stack, text};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    view().p(px(24.)).child(
        stack()
            .direction(StackDirection::Vertical)
            .gap(2.0)
            .child(text("Body: The bulk of content").text_type(TextType::Body))
            .child(text("Large: Emphasized content").text_type(TextType::Large))
            .child(text("Label: Form and chart labels").text_type(TextType::Label))
            .child(text("Supporting: Helper text").text_type(TextType::Supporting))
            .child(text("Code: const x = 42;").text_type(TextType::Code)),
    )
}
