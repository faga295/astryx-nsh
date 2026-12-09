use astryx_nsh::icon;
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    view().p(px(24.)).child(icon("search"))
}
