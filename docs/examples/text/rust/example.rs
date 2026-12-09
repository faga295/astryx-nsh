use astryx_nsh::{TextType, text};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    view().p(px(24.)).child(
        text("The quick brown fox jumps over the lazy dog.").text_type(TextType::Body),
    )
}
