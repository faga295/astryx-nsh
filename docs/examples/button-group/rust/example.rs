use astryx_nsh::{button, button_group};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    view().gap(px(12.)).child(
        button_group()
            .label("History")
            .child(button("Undo"))
            .child(button("Redo")),
    )
}
