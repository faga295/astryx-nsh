use astryx_nsh::{VisuallyHiddenTag, text, visually_hidden};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    view()
        .p(px(24.))
        .child(text("Build result"))
        .child(visually_hidden("All checks passed").tag(VisuallyHiddenTag::Div))
}
