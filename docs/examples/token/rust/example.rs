use astryx_nsh::{TokenColor, token};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    view()
        .gap(px(12.))
        .child(token().label("Design").color(TokenColor::Teal))
        .child(token().label("Review").href("https://example.org/review"))
}
