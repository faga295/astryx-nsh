use astryx_nsh::{
    NodeContent, SectionVariant, TextColor, TextType, TextWeight, section, text, v_stack,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    view().p(px(24.0)).child(
        v_stack()
            .gap(4.0)
            .child(
                section()
                    .variant(SectionVariant::Section)
                    .padding(4.)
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
            .child(
                section()
                    .variant(SectionVariant::Section)
                    .padding(3.)
                    .children(Some(NodeContent::element(
                        section()
                            .variant(SectionVariant::Muted)
                            .padding(4.)
                            .children(Some(NodeContent::element(
                                v_stack()
                                    .gap(1.)
                                    .child(
                                        text("Wash")
                                            .text_type(TextType::Body)
                                            .weight(TextWeight::Bold),
                                    )
                                    .child(
                                        text("Gray background.")
                                            .text_type(TextType::Supporting)
                                            .color(TextColor::Secondary),
                                    ),
                            ))),
                    ))),
            )
            .child(
                section()
                    .variant(SectionVariant::Transparent)
                    .padding(4.)
                    .children(Some(NodeContent::element(
                        v_stack()
                            .gap(1.)
                            .child(
                                text("Transparent")
                                    .text_type(TextType::Body)
                                    .weight(TextWeight::Bold),
                            )
                            .child(
                                text("No background, shows the color behind it.")
                                    .text_type(TextType::Supporting)
                                    .color(TextColor::Secondary),
                            ),
                    ))),
            ),
    )
}
