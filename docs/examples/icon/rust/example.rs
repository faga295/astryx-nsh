use astryx_nsh::{IconColor, IconSize, icon};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    view()
        .flex_row()
        .items_center()
        .gap(px(12.))
        .child(icon("chevronDown").size(IconSize::Sm))
        .child(icon("calendar").label("Schedule"))
        .child(
            icon("success")
                .color(IconColor::Success)
                .size(IconSize::Lg)
                .label("Saved"),
        )
}
