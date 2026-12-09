use astryx_nsh::{AvatarSize, avatar, avatar_group, avatar_group_overflow};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    view().p(px(24.)).child(
        avatar_group()
            .size(AvatarSize::Lg)
            .child(avatar().name("Alex Daniels"))
            .child(avatar().name("Ann Smith"))
            .child(avatar().name("Carol Davis"))
            .child(avatar_group_overflow().count(2)),
    )
}
