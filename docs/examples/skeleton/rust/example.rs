use astryx_nsh::{CodeBlockLength, skeleton};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    view().p(px(24.0)).child(
        skeleton()
            .width(Some(CodeBlockLength::Points(320.)))
            .height(Some(CodeBlockLength::Points(80.))),
    )
}
