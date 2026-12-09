use astryx_nsh::heading;
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    view().p(px(24.)).child(heading(1, "Heading"))
}
