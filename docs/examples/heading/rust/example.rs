use astryx_nsh::{StackCrossAlignment, heading, v_stack};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    view().p(px(24.)).child(
        v_stack()
            .gap(2.0)
            .h_align(StackCrossAlignment::Start)
            .child(heading(1, "Heading Level 1"))
            .child(heading(2, "Heading Level 2"))
            .child(heading(3, "Heading Level 3"))
            .child(heading(4, "Heading Level 4"))
            .child(heading(5, "Heading Level 5"))
            .child(heading(6, "Heading Level 6")),
    )
}
