use astryx_nsh::kbd;
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    view()
        .gap(px(8.))
        .child(kbd().keys("mod+k"))
        .child(kbd().keys("shift+return"))
        .child(kbd().keys("mod+plus"))
}
