use astryx_nsh::{NodeContent, SpinnerShade, SpinnerSize, spinner};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    view()
        .flex_row()
        .items_center()
        .gap(px(12.))
        .child(spinner().size(SpinnerSize::Sm))
        .child(spinner().label(NodeContent::from("Syncing files")))
        .child(
            spinner()
                .size(SpinnerSize::Lg)
                .shade(SpinnerShade::Subtle)
                .accessibility_label("Searching"),
        )
        .child(
            view().bg(rgb(0)).rounded(px(8.)).p(px(8.)).child(
                spinner()
                    .size(SpinnerSize::Xl)
                    .shade(SpinnerShade::OnMedia)
                    .accessibility_label("Uploading"),
            ),
        )
}
