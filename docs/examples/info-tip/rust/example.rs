use astryx_nsh::{
    StackCrossAlignment, TextColor, TextType, h_stack, info_tip, text as astryx_text, v_stack,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    view().p(px(24.)).child(
        v_stack()
            .gap(1.0)
            .child(
                h_stack()
                    .gap(1.0)
                    .align(StackCrossAlignment::Center)
                    .child(
                        astryx_text("Rolling average")
                            .text_type(TextType::Label)
                            .color(Some(TextColor::Secondary)),
                    )
                    .child(
                        info_tip()
                            .content("30-day rolling average, recomputed nightly.")
                            .label("About this metric"),
                    ),
            )
            .child(astryx_text("1,284").text_type(TextType::Display3)),
    )
}
