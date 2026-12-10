use astryx_nsh::{
    ButtonClickHandler, NodeContent, side_nav, side_nav_heading, side_nav_item, side_nav_section,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let selected = signal("Dashboard");

    let nav_item = move |label: &'static str, icon_name: &'static str, href: &'static str| {
        side_nav_item()
            .label(label)
            .icon(Some(NodeContent::from(icon_name)))
            .href(Some(href.into()))
            .is_selected(move || selected.get() == label)
            .click_handler(Some(ButtonClickHandler::new(move |event| {
                event.prevent_default();
                selected.set(label);
            })))
    };

    view().h(px(420.0)).p(px(24.0)).child(
        side_nav()
            .header(Some(NodeContent::new(|| {
                side_nav_heading().heading("My App").heading_href("/")
            })))
            .footer(Some(NodeContent::new(move || {
                side_nav_section()
                    .title("Support")
                    .is_header_hidden(true)
                    .children(NodeContent::List(vec![
                        NodeContent::new(move || nav_item("Help & docs", "info", "/help")),
                        NodeContent::new(move || nav_item("Settings", "settings", "/settings")),
                    ]))
            })))
            .children(NodeContent::List(vec![
                NodeContent::new(move || {
                    side_nav_section()
                        .title("Main")
                        .children(NodeContent::List(vec![
                            NodeContent::new(move || nav_item("Dashboard", "home", "/dashboard")),
                            NodeContent::new(move || nav_item("Projects", "box", "/projects")),
                            NodeContent::new(move || nav_item("Analytics", "chart", "/analytics")),
                        ]))
                }),
                NodeContent::new(move || {
                    side_nav_section()
                        .title("Documents")
                        .children(NodeContent::new(move || {
                            nav_item("All Documents", "document", "/documents")
                        }))
                }),
            ])),
    )
}
