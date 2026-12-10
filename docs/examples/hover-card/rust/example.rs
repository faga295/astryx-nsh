use astryx_nsh::{
    AvatarSize, ButtonVariant, LayerPlacement, NodeContent, StackAlignment, StackDirection,
    TextColor, TextType, avatar, button, heading, hover_card, stack, text as astryx_text,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    view().p(px(24.)).child(
        hover_card()
            .placement(LayerPlacement::Above)
            .content(NodeContent::new(|| {
                stack()
                    .direction(StackDirection::Vertical)
                    .gap(2.0)
                    .width(DefiniteLength::from(px(240.)))
                    .child(
                        stack()
                            .direction(StackDirection::Horizontal)
                            .gap(2.0)
                            .v_align(Some(StackAlignment::Center))
                            .child(avatar().name("Jane Doe").size(AvatarSize::Lg))
                            .child(
                                stack()
                                    .direction(StackDirection::Vertical)
                                    .gap(0.0)
                                    .child(heading(5, "Jane Doe"))
                                    .child(
                                        astryx_text("Software Engineer")
                                            .text_type(TextType::Supporting)
                                            .color(Some(TextColor::Secondary)),
                                    ),
                            ),
                    )
                    .child(
                        astryx_text("Building great products with great people.")
                            .text_type(TextType::Body)
                            .color(Some(TextColor::Secondary)),
                    )
            }))
            .children(Some(NodeContent::new(|| {
                button("@janedoe").variant(ButtonVariant::Ghost)
            }))),
    )
}
