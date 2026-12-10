use astryx_nsh::progress_bar;
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    view().p(px(24.0)).child(
        view()
            .w(px(300.0))
            .child(progress_bar().label("Progress").value(60.0)),
    )
}
