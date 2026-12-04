use astryx_nsh::thumbnail;
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    view()
        .gap(px(12.))
        .child(thumbnail().label("Report preview"))
        .child(thumbnail().label("Processing photo").is_loading(true))
}
