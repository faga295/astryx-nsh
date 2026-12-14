use astryx_nsh::{
    ButtonClickHandler, IconSize, NodeContent, SpacingStep, TextType, icon, stack, top_nav,
    top_nav_heading, top_nav_item, v_stack,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let selected = signal("Home");

    let nav_link = move |label: &'static str, icon_name: &'static str, href: &'static str| {
        top_nav_item()
            .label(label)
            .icon(Some(NodeContent::new(move || {
                icon(icon_name).size(IconSize::Sm)
            })))
            .href(Some(href.into()))
            .is_selected(move || selected.get() == label)
            .click_handler(Some(ButtonClickHandler::new(move |event| {
                event.prevent_default();
                selected.set(label);
            })))
    };

    view().p(px(24.)).child(
        v_stack()
            .gap(SpacingStep::from(3.))
            .child(
                stack()
                    .width(DefiniteLength::from(px(600.)))
                    .max_width(DefiniteLength::from(relative(1.)))
                    .child(
                        top_nav()
                            .label(Some("Primary navigation".into()))
                            .heading(Some(NodeContent::new(|| {
                                top_nav_heading().heading(Some("Console".into()))
                            })))
                            .start_content(Some(NodeContent::List(vec![
                                NodeContent::new(move || nav_link("Home", "home", "#home")),
                                NodeContent::new(move || nav_link("Projects", "box", "#projects")),
                                NodeContent::new(move || {
                                    nav_link("Analytics", "chart", "#analytics")
                                }),
                                NodeContent::new(|| {
                                    top_nav_item()
                                        .label("Admin")
                                        .icon(Some(NodeContent::new(|| {
                                            icon("shield").size(IconSize::Sm)
                                        })))
                                        .is_disabled(true)
                                }),
                            ])))
                            .end_content(Some(NodeContent::new(move || {
                                top_nav_item()
                                    .label("Settings")
                                    .icon(Some(NodeContent::new(|| {
                                        icon("settings").size(IconSize::Sm)
                                    })))
                                    .is_icon_only(true)
                                    .tooltip(Some("Workspace settings".into()))
                                    .is_selected(move || selected.get() == "Settings")
                                    .click_handler(Some(ButtonClickHandler::new(move |_| {
                                        selected.set("Settings");
                                    })))
                            }))),
                    ),
            )
            .child(
                astryx_nsh::text(move || {
                    SharedString::from(format!("Active item: {}", selected.get()))
                })
                .text_type(TextType::Supporting),
            ),
    )
}
