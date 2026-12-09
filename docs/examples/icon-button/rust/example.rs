use astryx_nsh::{
    IconColor, NodeContent, TextColor, TextType, icon, icon_button, text as astryx_text,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let opened = signal(false);
    view()
        .gap(px(12.))
        .p(px(24.))
        .child(
            icon_button(
                "Settings",
                NodeContent::new(|| icon("wrench").color(IconColor::Inherit)),
            )
            .on_click(move || opened.set(true)),
        )
        .child(when(
            move || opened.get(),
            || {
                astryx_text("Settings opened")
                    .text_type(TextType::Supporting)
                    .color(Some(TextColor::Secondary))
            },
        ))
}
