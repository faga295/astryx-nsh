use astryx_nsh::{IconColor, IconSize, icon};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    view()
        .p(px(24.))
        .child(icon("search").color(IconColor::Primary).size(IconSize::Md))
}
