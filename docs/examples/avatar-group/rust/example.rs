use astryx_nsh::{
    AvatarSize, StackDirection, TextColor, TextType, avatar, avatar_group, avatar_group_overflow,
    stack, text,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    view().p(px(24.)).child(
        stack()
            .direction(StackDirection::Vertical)
            .gap(8.0)
            .child(
                stack()
                    .direction(StackDirection::Vertical)
                    .gap(3.0)
                    .child(
                        text("Team members")
                            .text_type(TextType::Supporting)
                            .color(Some(TextColor::Secondary)),
                    )
                    .child(
                        avatar_group()
                            .size(AvatarSize::Lg)
                            .child(avatar().name("Alex Daniels"))
                            .child(avatar().name("Ann Smith"))
                            .child(avatar().name("Carol Davis"))
                            .child(avatar().name("Gina Wilson"))
                            .child(avatar().name("Eve Park")),
                    ),
            )
            .child(
                stack()
                    .direction(StackDirection::Vertical)
                    .gap(3.0)
                    .child(
                        text("With overflow")
                            .text_type(TextType::Supporting)
                            .color(Some(TextColor::Secondary)),
                    )
                    .child(
                        avatar_group()
                            .size(AvatarSize::Lg)
                            .child(avatar().name("Alex Daniels"))
                            .child(avatar().name("Ann Smith"))
                            .child(avatar().name("Carol Davis"))
                            .child(avatar_group_overflow().count(2)),
                    ),
            ),
    )
}
