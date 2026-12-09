use astryx_nsh::token;
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    view().p(px(24.)).child(token().label("Default"))
}
