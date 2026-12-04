use astryx_nsh::{AvatarShape, AvatarSize, NodeContent, avatar, avatar_status_dot};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    view()
        .gap(px(12.))
        .child(avatar().name("Jane Doe").status(Some(NodeContent::new(|| {
            avatar_status_dot().label("Online")
        }))))
        .child(
            avatar()
                .name("Project team")
                .shape(AvatarShape::Rounded)
                .size(AvatarSize::Lg),
        )
}
