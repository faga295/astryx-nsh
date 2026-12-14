use astryx_nsh::{
    BadgeVariant, ButtonClickHandler, NodeContent, SideNavCollapsible, badge, side_nav,
    side_nav_item,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let selected = signal("Dashboard");

    let child_item = move |label: &'static str| {
        side_nav_item()
            .label(label)
            .is_selected(move || selected.get() == label)
            .click_handler(Some(ButtonClickHandler::new(move |_| selected.set(label))))
    };

    view().p(px(24.)).h(px(340.)).child(
        side_nav().children(NodeContent::List(vec![
            NodeContent::new(move || {
                side_nav_item()
                    .label("Dashboard")
                    .icon(Some(NodeContent::from("home")))
                    .is_selected(move || selected.get() == "Dashboard")
                    .click_handler(Some(ButtonClickHandler::new(move |_| {
                        selected.set("Dashboard");
                    })))
            }),
            NodeContent::new(move || {
                side_nav_item()
                    .label("Inbox")
                    .icon(Some(NodeContent::from("notification")))
                    .end_content(Some(NodeContent::new(|| {
                        badge().label("3").variant(BadgeVariant::Info)
                    })))
                    .is_selected(move || selected.get() == "Inbox")
                    .click_handler(Some(ButtonClickHandler::new(move |_| {
                        selected.set("Inbox");
                    })))
            }),
            NodeContent::new(move || {
                side_nav_item()
                    .label("Bookmarks")
                    .icon(Some(NodeContent::from("bookmark")))
                    .selected_icon(Some(NodeContent::from("bookmarkFilled")))
                    .is_selected(move || selected.get() == "Bookmarks")
                    .click_handler(Some(ButtonClickHandler::new(move |_| {
                        selected.set("Bookmarks");
                    })))
            }),
            NodeContent::new(move || {
                side_nav_item()
                    .label("Projects")
                    .icon(Some(NodeContent::from("folder")))
                    .collapsible(Some(SideNavCollapsible::Enabled(true)))
                    .children(Some(NodeContent::List(vec![
                        NodeContent::new(move || child_item("Web App")),
                        NodeContent::new(move || child_item("Mobile SDK")),
                    ])))
            }),
            NodeContent::new(|| {
                side_nav_item()
                    .label("Billing")
                    .icon(Some(NodeContent::from("shield")))
                    .is_disabled(true)
            }),
        ])),
    )
}
