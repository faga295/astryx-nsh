use astryx_nsh::{
    ButtonClickHandler, NodeContent, SpacingStep, TextType, app_shell, heading, icon, nav_icon,
    side_nav, side_nav_heading, side_nav_item, v_stack,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let active = signal("Home");

    let nav_item = move |label: &'static str, icon_name: &'static str| {
        side_nav_item()
            .label(label)
            .icon(Some(NodeContent::from(icon_name)))
            .is_selected(move || active.get() == label)
            .click_handler(Some(ButtonClickHandler::new(move |_| active.set(label))))
    };

    let page_heading = move || match active.get() {
        "Reports" => "Reports",
        "Documents" => "Documents",
        "Team" => "Team",
        _ => "Page Content",
    };

    let page_body = move || match active.get() {
        "Reports" => {
            "Track weekly usage metrics, throughput trends, and scheduled exports across active projects."
        }
        "Documents" => {
            "Browse shared specifications, release notes, and design references stored in this workspace."
        }
        "Team" => "Manage workspace members, access roles, and pending invitations from one place.",
        _ => {
            "Welcome back. Review your workspace overview, recent updates, and quick shortcuts from the navigation rail."
        }
    };

    view().size_full().child(
        app_shell()
            .content_padding(SpacingStep::from(6.))
            .side_nav(Some(NodeContent::new(move || {
                side_nav()
                    .header(Some(NodeContent::new(|| {
                        side_nav_heading()
                            .heading("App Shell")
                            .icon(Some(NodeContent::new(|| {
                                nav_icon(NodeContent::new(|| icon("box")))
                            })))
                    })))
                    .children(NodeContent::new(move || {
                        view()
                            .gap(px(2.))
                            .child(nav_item("Home", "home"))
                            .child(nav_item("Reports", "chart"))
                            .child(nav_item("Documents", "document"))
                            .child(nav_item("Team", "users"))
                    }))
            })))
            .child(
                v_stack()
                    .gap(SpacingStep::from(3.))
                    .child(heading(2, move || NodeContent::from(page_heading())))
                    .child(astryx_nsh::text(page_body).text_type(TextType::Body)),
            ),
    )
}
