use astryx_nsh::{BannerStatus, NodeContent, banner};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    view().p(px(24.)).child(
        banner("System maintenance scheduled", BannerStatus::Info).description(
            NodeContent::from(
                "The platform will be briefly unavailable on Sunday from 2\u{2013}4 AM PST.",
            ),
        ),
    )
}
