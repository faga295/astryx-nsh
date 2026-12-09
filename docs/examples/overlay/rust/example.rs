use astryx_nsh::{ButtonSize, ButtonVariant, NodeContent, aspect_ratio, button, overlay};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    view().p(px(24.0)).child(
        view()
            .w(px(320.0))
            .rounded(px(12.0))
            .overflow_hidden()
            .child(
                overlay()
                    .content(NodeContent::new(|| {
                        button("Quick view")
                            .variant(ButtonVariant::Secondary)
                            .size(ButtonSize::Sm)
                    }))
                    .children(Some(NodeContent::new(|| {
                        aspect_ratio()
                            .ratio(16.0 / 9.0)
                            .children(Some(NodeContent::new(|| {
                                view()
                                    .size_full()
                                    .items_center()
                                    .justify_center()
                                    .bg(AdaptiveColor::rgb(0x1d4ed8, 0x1d4ed8))
                                    .child(
                                        text("Media preview")
                                            .text_color(AdaptiveColor::rgb(0xffffff, 0xffffff)),
                                    )
                            })))
                    }))),
            ),
    )
}
