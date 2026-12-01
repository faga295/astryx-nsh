use astryx_nsh::{HeadingLevel, HeadingType, heading};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    view().gap(px(8.)).child(heading(1, "Workspace")).child(
        heading(2, "Active sessions")
            .heading_type(Some(HeadingType::Display3))
            .accessibility_level(Some(HeadingLevel::from(3))),
    )
}
