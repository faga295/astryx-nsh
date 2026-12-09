use astryx_nsh::{ButtonClickHandler, NodeContent, top_nav, top_nav_heading, top_nav_item};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let selected = signal("Home");
    view().p(px(24.)).child(
        top_nav()
            .label(Some("Navigation".into()))
            .heading(Some(NodeContent::new(|| {
                top_nav_heading().heading(Some("My App".into()))
            })))
            .children(Some(NodeContent::List(vec![
                NodeContent::new(move || {
                    top_nav_item()
                        .label("Home")
                        .href(Some("#".into()))
                        .is_selected(move || selected.get() == "Home")
                        .click_handler(Some(ButtonClickHandler::new(move |event| {
                            event.prevent_default();
                            selected.set("Home");
                        })))
                }),
                NodeContent::new(move || {
                    top_nav_item()
                        .label("Projects")
                        .href(Some("#".into()))
                        .is_selected(move || selected.get() == "Projects")
                        .click_handler(Some(ButtonClickHandler::new(move |event| {
                            event.prevent_default();
                            selected.set("Projects");
                        })))
                }),
            ]))),
    )
}
