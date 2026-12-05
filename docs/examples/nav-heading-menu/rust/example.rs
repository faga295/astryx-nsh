use astryx_nsh::{
    ButtonClickHandler, NavHeadingMenuSize, NodeContent, nav_heading_menu, nav_heading_menu_item,
    nav_icon, top_nav, top_nav_heading,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let workspace = signal("Studio");

    view()
        .gap(px(16.))
        .child(
            top_nav().heading(Some(NodeContent::new(move || {
                top_nav_heading()
                    .logo(Some(NodeContent::new(|| {
                        nav_icon(NodeContent::from("viewColumns"))
                    })))
                    .heading(move || Some(SharedString::from(workspace.get())))
                    .subheading(Some("Switch workspace".into()))
                    .menu(Some(NodeContent::new(move || {
                        nav_heading_menu()
                            .size(NavHeadingMenuSize::Md)
                            .child(
                                nav_heading_menu_item()
                                    .label(NodeContent::from("Studio"))
                                    .icon(Some(NodeContent::from("viewColumns")))
                                    .description(Some(NodeContent::from("Design system & docs")))
                                    .on_click(Some(ButtonClickHandler::new(move |_| {
                                        workspace.set("Studio")
                                    }))),
                            )
                            .child(
                                nav_heading_menu_item()
                                    .label(NodeContent::from("Analytics"))
                                    .icon(Some(NodeContent::from("search")))
                                    .description(Some(NodeContent::from("Usage & telemetry")))
                                    .on_click(Some(ButtonClickHandler::new(move |_| {
                                        workspace.set("Analytics")
                                    }))),
                            )
                            .child(
                                nav_heading_menu_item()
                                    .label(NodeContent::from("Admin"))
                                    .icon(Some(NodeContent::from("wrench")))
                                    .description(Some(NodeContent::from(
                                        "Requires organization role",
                                    )))
                                    .is_disabled(true),
                            )
                    })))
            }))),
        )
        .child(text(move || format!("Workspace: {}", workspace.get())))
}
