use astryx_nsh::{OverlayPosition, overlay};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    view().gap(px(12.)).child(
        overlay()
            .content("Draft")
            .position(OverlayPosition::Bottom)
            .align(Align::Start)
            .children(Some("Document preview".into())),
    )
}
