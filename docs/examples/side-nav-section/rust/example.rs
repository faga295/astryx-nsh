use astryx_nsh::{
    BadgeVariant, ButtonClickHandler, NodeContent, badge, side_nav, side_nav_item, side_nav_section,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let selected = signal("Overview");

    let nav_item = move |label: &'static str, icon_name: &'static str| {
        side_nav_item()
            .label(label)
            .icon(Some(NodeContent::from(icon_name)))
            .is_selected(move || selected.get() == label)
            .click_handler(Some(ButtonClickHandler::new(move |_| selected.set(label))))
    };

    view().p(px(24.)).h(px(340.)).child(
        side_nav()
            .footer(Some(NodeContent::new(move || {
                side_nav_section()
                    .title("Utilities")
                    .is_header_hidden(true)
                    .children(NodeContent::List(vec![
                        NodeContent::new(move || nav_item("Help & Docs", "help")),
                        NodeContent::new(move || nav_item("Settings", "settings")),
                    ]))
            })))
            .children(NodeContent::List(vec![
                NodeContent::new(move || {
                    side_nav_section()
                        .title("Workspace")
                        .subtitle(Some("Active views".into()))
                        .end_content(Some(NodeContent::new(|| {
                            badge().label("3").variant(BadgeVariant::Neutral)
                        })))
                        .children(NodeContent::List(vec![
                            NodeContent::new(move || nav_item("Overview", "home")),
                            NodeContent::new(move || nav_item("Projects", "box")),
                            NodeContent::new(move || nav_item("Reports", "chart")),
                        ]))
                }),
                NodeContent::new(move || {
                    side_nav_section()
                        .title("Team")
                        .subtitle(Some("Members & roles".into()))
                        .children(NodeContent::new(move || nav_item("Directory", "users")))
                }),
            ])),
    )
}
