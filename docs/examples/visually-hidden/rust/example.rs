use astryx_nsh::visually_hidden;
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    view()
        .child(text("Build result"))
        .child(visually_hidden("All checks passed"))
}
