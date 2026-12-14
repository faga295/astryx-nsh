use astryx_nsh::{
    ButtonClickHandler, IconSize, NavHeadingMenuSize, NodeContent, icon, nav_heading_menu,
    nav_heading_menu_item, nav_icon, side_nav, side_nav_heading, side_nav_item,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let workspace = signal("Design System");
    let selected = signal("Overview");

    let workspace_option =
        move |label: &'static str, description: &'static str, icon_name: &'static str| {
            nav_heading_menu_item()
                .label(NodeContent::from(label))
                .description(Some(NodeContent::from(description)))
                .icon(Some(NodeContent::new(move || icon(icon_name))))
                .on_click(Some(ButtonClickHandler::new(move |_| workspace.set(label))))
        };

    let nav_item = move |label: &'static str, icon_name: &'static str| {
        side_nav_item()
            .label(label)
            .icon(Some(NodeContent::from(icon_name)))
            .is_selected(move || selected.get() == label)
            .click_handler(Some(ButtonClickHandler::new(move |_| selected.set(label))))
    };

    view().p(px(24.)).h(px(280.)).child(
        side_nav()
            .header(Some(NodeContent::new(move || {
                side_nav_heading()
                    .superheading(Some("Acme Corp".into()))
                    .heading(move || SharedString::from(workspace.get()))
                    .subheading(Some("v2.4 workspace".into()))
                    .icon(Some(NodeContent::new(|| {
                        nav_icon(NodeContent::new(|| icon("box").size(IconSize::Sm)))
                    })))
                    .menu(Some(NodeContent::new(move || {
                        nav_heading_menu()
                            .size(NavHeadingMenuSize::Md)
                            .child(workspace_option(
                                "Design System",
                                "Components & tokens",
                                "box",
                            ))
                            .child(workspace_option(
                                "Analytics Hub",
                                "Metrics & dashboards",
                                "chart",
                            ))
                            .child(workspace_option(
                                "Developer Docs",
                                "Guides & API specs",
                                "book",
                            ))
                    })))
            })))
            .children(NodeContent::List(vec![
                NodeContent::new(move || nav_item("Overview", "home")),
                NodeContent::new(move || nav_item("Components", "apps")),
                NodeContent::new(move || nav_item("Settings", "settings")),
            ])),
    )
}
