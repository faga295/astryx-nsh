use astryx_nsh::{AspectRatioFit, NodeContent, aspect_ratio};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    view().w(px(320.)).child(
        aspect_ratio()
            .ratio(16. / 9.)
            .fit(Some(AspectRatioFit::Center))
            .children(Some(NodeContent::new(|| {
                view()
                    .size_full()
                    .items_center()
                    .justify_center()
                    .rounded(px(8.))
                    .bg(astryx_nsh::theme::neutral)
                    .child(text("16:9"))
            }))),
    )
}
