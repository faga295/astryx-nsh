use astryx_nsh::progress_bar;
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    view()
        .p(px(24.0))
        .child(progress_bar().label("Uploading files").value(60.0))
}
