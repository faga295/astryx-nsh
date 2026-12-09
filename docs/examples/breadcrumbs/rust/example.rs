use astryx_nsh::{breadcrumb_item, breadcrumbs};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    view().p(px(24.)).child(
        breadcrumbs()
            .child(breadcrumb_item().href("/").children("Home"))
            .child(breadcrumb_item().href("/projects").children("Projects"))
            .child(breadcrumb_item().is_current(true).children("My Project")),
    )
}
