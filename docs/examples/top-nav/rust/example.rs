use astryx_nsh::{NodeContent, top_nav, top_nav_heading, top_nav_item};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    top_nav()
        .heading(Some(NodeContent::new(|| {
            top_nav_heading()
                .heading(Some("Astryx".into()))
                .subheading(Some("Studio".into()))
        })))
        .start_content(Some(NodeContent::new(|| {
            view()
                .flex_row()
                .gap(px(8.))
                .child(top_nav_item().label("Overview").is_selected(true))
                .child(top_nav_item().label("Components"))
        })))
}
