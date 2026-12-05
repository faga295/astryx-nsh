use astryx_nsh::collapsible;
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    view().gap(px(12.)).child(
        collapsible()
            .trigger("Build details")
            .default_is_open(false)
            .children(Some("Last build took 12 seconds.".into())),
    )
}
