use astryx_nsh::{
    AvatarSize, NodeContent, StackAlignment, StackDirection, StackWrap, StatusDotVariant, avatar,
    avatar_status_dot, stack,
};
use nsh_core::prelude::*;

fn portrait_uri(bg: &str, hair: &str, skin: &str, shirt: &str) -> String {
    format!(
        "data:image/svg+xml;utf8,%3Csvg%20xmlns%3D%22http%3A%2F%2Fwww.w3.org%2F2000%2Fsvg%22%20viewBox%3D%220%200%20160%20128%22%3E%3Crect%20width%3D%22160%22%20height%3D%22128%22%20fill%3D%22%23{bg}%22%2F%3E%3Ccircle%20cx%3D%2280%22%20cy%3D%2248%22%20r%3D%2224%22%20fill%3D%22%23{hair}%22%2F%3E%3Ccircle%20cx%3D%2280%22%20cy%3D%2252%22%20r%3D%2220%22%20fill%3D%22%23{skin}%22%2F%3E%3Cpath%20d%3D%22M36%20128c4-28%2022-42%2044-42s40%2014%2044%2042z%22%20fill%3D%22%23{shirt}%22%2F%3E%3C%2Fsvg%3E"
    )
}

pub fn scene() -> impl IntoElement {
    let ana_photo = portrait_uri("e8eef7", "3b2f2f", "f2c6a0", "2f5d8a");
    let drew_photo = portrait_uri("f3ede6", "5c4033", "e6b48a", "4a6b5d");
    let jihoo_photo = portrait_uri("ece9f6", "23232e", "f5d0b5", "5b4b8a");
    let nam_photo = portrait_uri("e7f1ec", "1f2428", "dfb088", "355c7d");

    view().p(px(24.)).child(
        stack()
            .direction(StackDirection::Horizontal)
            .gap(4.0)
            .v_align(Some(StackAlignment::Center))
            .wrap(StackWrap::Wrap)
            .child(
                avatar()
                    .src(ana_photo)
                    .name("Ana Thomas")
                    .size(AvatarSize::Xl)
                    .status(Some(NodeContent::new(|| {
                        avatar_status_dot()
                            .variant(StatusDotVariant::Success)
                            .label("Online")
                    }))),
            )
            .child(avatar().src(drew_photo).name("Drew Young").size(AvatarSize::Xl))
            .child(avatar().src(jihoo_photo).name("Jihoo Song").size(AvatarSize::Xl))
            .child(
                avatar()
                    .src(nam_photo)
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
