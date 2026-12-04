use astryx_nsh::info_tip;
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    view().gap(px(12.)).child(
        info_tip()
            .label("About retention")
            .content("Reports are stored for 30 days."),
    )
}
