use astryx_nsh::{
    NodeContent, SectionVariant, TextColor, TextType, TextWeight, section, text, v_stack,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    view().p(px(24.0)).child(
        section()
            .variant(SectionVariant::Section)
            .padding(5.)
            .children(Some(NodeContent::element(
                v_stack()
                    .gap(1.)
                    .child(
                        text("Section")
                            .text_type(TextType::Body)
                            .weight(TextWeight::Bold),
                    )
                    .child(
                        text("White background.")
                            .text_type(TextType::Supporting)
                            .color(TextColor::Secondary),
                    ),
            ))),
    )
}
