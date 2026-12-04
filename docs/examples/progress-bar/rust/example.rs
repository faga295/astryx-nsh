use astryx_nsh::{ProgressBarMark, progress_bar};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    view()
        .gap(px(12.))
        .child(
            progress_bar()
                .label("Upload")
                .value(60.)
                .has_value_label(true)
                .marks(vec![ProgressBarMark {
                    value: 75.,
                    label: "Review threshold".into(),
                }]),
        )
        .child(progress_bar().label("Connecting").is_indeterminate(true))
}
