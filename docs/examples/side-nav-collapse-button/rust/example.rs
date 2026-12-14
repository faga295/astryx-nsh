use astryx_nsh::{
    ButtonClickHandler, CallbackProp, IconSize, NodeContent, SideNavCollapsible,
    SideNavCollapsibleConfig, icon, nav_icon, side_nav, side_nav_collapse_button, side_nav_heading,
    side_nav_item,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let selected = signal("Dashboard");
    let is_collapsed = signal(false);

    let nav_item = move |label: &'static str, icon_name: &'static str| {
        side_nav_item()
            .label(label)
            .icon(Some(NodeContent::from(icon_name)))
            .is_selected(move || selected.get() == label)
            .click_handler(Some(ButtonClickHandler::new(move |_| selected.set(label))))
    };

    view().p(px(24.)).h(px(340.)).child(
        side_nav()
            .collapsible(move || {
                Some(SideNavCollapsible::Config(SideNavCollapsibleConfig {
                    is_collapsed: Some(is_collapsed.get()),
                    on_collapsed_change: Some(CallbackProp::sync(move |next| {
                        is_collapsed.set(next);
                    })),
                    has_button: Some(false),
                    ..Default::default()
                }))
            })
            .header(Some(NodeContent::new(|| {
                side_nav_heading()
                    .heading("Workspace")
                    .icon(Some(NodeContent::new(|| {
                        nav_icon(NodeContent::new(|| icon("box").size(IconSize::Sm)))
                    })))
            })))
            .footer_icons(Some(NodeContent::new(move || {
                side_nav_collapse_button().label(move || {
                    Some(SharedString::from(if is_collapsed.get() {
                        "Expand sidebar"
                    } else {
                        "Collapse sidebar"
                    }))
                })
            })))
            .children(NodeContent::List(vec![
                NodeContent::new(move || nav_item("Dashboard", "home")),
                NodeContent::new(move || nav_item("Projects", "folder")),
                NodeContent::new(move || nav_item("Analytics", "chart")),
                NodeContent::new(move || nav_item("Settings", "settings")),
            ])),
    )
}
