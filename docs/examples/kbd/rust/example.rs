use astryx_nsh::kbd;
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    view().p(px(24.)).child(kbd().keys("mod+k"))
}
