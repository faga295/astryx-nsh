use astryx_nsh::{AvatarSize, avatar, avatar_group, avatar_group_overflow};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    avatar_group()
        .size(AvatarSize::Md)
        .label(Some("Design team".into()))
        .child(avatar().name("Ada Lovelace"))
        .child(avatar().name("Grace Hopper"))
        .child(avatar().name("Alan Turing"))
        .child(avatar_group_overflow().count(4))
}
