use astryx_nsh::{ButtonClickHandler, NodeContent, side_nav, side_nav_item};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let selected = signal("Dashboard");
    view().h(px(320.0)).p(px(24.0)).child(
        side_nav().children(NodeContent::new(move || {
            view()
                .child(
                    side_nav_item()
                        .label("Dashboard")
                        .is_selected(move || selected.get() == "Dashboard")
                        .click_handler(Some(ButtonClickHandler::new(move |_| {
                            selected.set("Dashboard");
                        }))),
                )
                .child(
                    side_nav_item()
                        .label("Projects")
                        .is_selected(move || selected.get() == "Projects")
                        .click_handler(Some(ButtonClickHandler::new(move |_| {
                            selected.set("Projects");
                        }))),
                )
                .child(
                    side_nav_item()
                        .label("Settings")
                        .is_selected(move || selected.get() == "Settings")
                        .click_handler(Some(ButtonClickHandler::new(move |_| {
                            selected.set("Settings");
                        }))),
                )
        })),
    )
}
