use astryx_nsh::{IconSize, NodeContent, icon, nav_icon, top_nav, top_nav_heading};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    view()
        .gap(px(16.))
        .child(
            top_nav().heading(Some(NodeContent::new(|| {
                top_nav_heading()
                    .logo(Some(NodeContent::new(|| {
                        nav_icon(NodeContent::from("search"))
                    })))
                    .heading(Some("Astryx".into()))
                    .subheading(Some("Studio".into()))
            }))),
        )
        .child(
            view()
                .flex_row()
                .items_center()
                .gap(px(12.))
                .child(nav_icon(NodeContent::from("search")))
                .child(nav_icon(NodeContent::new(|| {
                    icon("calendar").size(Some(IconSize::Sm))
                })))
                .child(nav_icon(NodeContent::new(|| text("A")))),
        )
}
