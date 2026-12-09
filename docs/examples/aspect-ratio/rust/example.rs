use astryx_nsh::{NodeContent, TextColor, aspect_ratio, center, theme};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    view().w(px(320.)).p(px(24.)).child(
        aspect_ratio()
            .ratio(16. / 9.)
            .children(Some(NodeContent::new(|| {
                view()
                    .size_full()
                    .rounded(px(8.))
                    .bg(theme::neutral)
                    .child(
                        center()
                            .height(Some(DefiniteLength::from(relative(1.))))
                            .child(
                                astryx_nsh::text("16:9").color(Some(TextColor::Secondary)),
                            ),
                    )
            }))),
    )
}
