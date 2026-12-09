use astryx_nsh::{NodeContent, StackCrossAlignment, h_stack, icon, nav_icon};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    view().p(px(24.0)).child(
        h_stack()
            .gap(4.0)
            .v_align(Some(StackCrossAlignment::Center))
            .child(nav_icon(NodeContent::new(|| icon("search"))))
            .child(nav_icon(NodeContent::new(|| icon("calendar"))))
            .child(nav_icon(NodeContent::new(|| icon("wrench")))),
    )
}
