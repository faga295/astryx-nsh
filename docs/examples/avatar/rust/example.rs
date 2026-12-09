use astryx_nsh::{AvatarSize, NodeContent, StatusDotVariant, avatar, avatar_status_dot};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    view().p(px(24.)).child(
        avatar()
            .name("Ana Thomas")
            .size(AvatarSize::Lg)
            .status(Some(NodeContent::new(|| {
                avatar_status_dot()
                    .variant(StatusDotVariant::Success)
                    .label("Online")
            }))),
    )
}
