use astryx_nsh::{
    AvatarSize, NodeContent, StackAlignment, StackDirection, StackWrap, StatusDotVariant, avatar,
    avatar_status_dot, stack,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    view().p(px(24.)).child(
        stack()
            .direction(StackDirection::Horizontal)
            .gap(4.0)
            .v_align(Some(StackAlignment::Center))
            .wrap(StackWrap::Wrap)
            .child(
                avatar()
                    .name("Ana Thomas")
                    .size(AvatarSize::Xl)
                    .status(Some(NodeContent::new(|| {
                        avatar_status_dot()
                            .variant(StatusDotVariant::Success)
                            .label("Online")
                    }))),
            )
            .child(avatar().name("Drew Young").size(AvatarSize::Xl))
            .child(avatar().name("Jihoo Song").size(AvatarSize::Xl))
            .child(
                avatar()
                    .name("Nam Tran")
                    .size(AvatarSize::Xl)
                    .status(Some(NodeContent::new(|| {
                        avatar_status_dot()
                            .variant(StatusDotVariant::Error)
                            .label("Busy")
                    }))),
            ),
    )
}
