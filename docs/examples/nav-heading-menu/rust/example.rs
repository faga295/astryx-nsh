use astryx_nsh::{
    ButtonClickHandler, NavHeadingMenuSize, NodeContent, icon, nav_heading_menu,
    nav_heading_menu_item, side_nav, side_nav_heading,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let heading = signal("Acme Platform");

    view().p(px(24.0)).child(
        view().h(px(100.0)).child(
            side_nav()
                .header(Some(NodeContent::new(move || {
                    side_nav_heading()
                        .heading(move || SharedString::from(heading.get()))
                        .icon(Some(NodeContent::new(|| icon("viewColumns"))))
                        .menu(Some(NodeContent::new(move || {
                            nav_heading_menu()
                                .size(NavHeadingMenuSize::Lg)
                                .child(
                                    nav_heading_menu_item()
                                        .label(NodeContent::from("Dashboard"))
                                        .on_click(Some(ButtonClickHandler::new(move |_| {
                                            heading.set("Dashboard")
                                        }))),
                                )
                                .child(
                                    nav_heading_menu_item()
                                        .label(NodeContent::from("Analytics"))
                                        .on_click(Some(ButtonClickHandler::new(move |_| {
                                            heading.set("Analytics")
                                        }))),
                                )
                                .child(
                                    nav_heading_menu_item()
                                        .label(NodeContent::from("Settings"))
                                        .on_click(Some(ButtonClickHandler::new(move |_| {
                                            heading.set("Settings")
                                        }))),
                                )
                        })))
                })))
                .children(NodeContent::Empty),
        ),
    )
}
