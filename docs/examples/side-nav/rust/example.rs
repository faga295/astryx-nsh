use astryx_nsh::{
    NodeContent, SideNavCollapsible, side_nav, side_nav_heading, side_nav_item, side_nav_section,
};
use nsh_core::prelude::*;
pub fn scene() -> impl IntoElement {
    side_nav()
        .collapsible(Some(SideNavCollapsible::Enabled(true)))
        .header(Some(NodeContent::new(|| {
            side_nav_heading().heading("Workspace")
        })))
        .children(NodeContent::new(|| {
            side_nav_section()
                .title("Browse")
                .children(NodeContent::new(|| {
                    view()
                        .child(
                            side_nav_item()
                                .label("Home")
                                .icon(Some("home".into()))
                                .is_selected(true),
                        )
                        .child(
                            side_nav_item()
                                .label("Settings")
                                .icon(Some("settings".into())),
                        )
                }))
        }))
}
