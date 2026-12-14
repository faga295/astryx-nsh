use astryx_nsh::{
    ButtonClickHandler, LinkDestination, NavHeadingMenuSize, NodeContent, SpacingStep, TextType,
    icon, nav_heading_menu, nav_heading_menu_item, stack, v_stack,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let selected = signal("Overview");

    view().p(px(24.)).child(
        v_stack()
            .gap(SpacingStep::from(3.))
            .child(
                stack()
                    .width(DefiniteLength::from(px(280.)))
                    .max_width(DefiniteLength::from(relative(1.)))
                    .child(
                        nav_heading_menu()
                            .size(NavHeadingMenuSize::Md)
                            .child(
                                nav_heading_menu_item()
                                    .label(NodeContent::from("Overview"))
                                    .description(Some(NodeContent::from(
                                        "Workspace summary and status",
                                    )))
                                    .icon(Some(NodeContent::new(|| icon("home"))))
                                    .on_click(Some(ButtonClickHandler::new(move |_| {
                                        selected.set("Overview");
                                    }))),
                            )
                            .child(
                                nav_heading_menu_item()
                                    .label(NodeContent::from("Analytics"))
                                    .description(Some(NodeContent::from(
                                        "Usage trends and reports",
                                    )))
                                    .icon(Some(NodeContent::new(|| icon("chart"))))
                                    .on_click(Some(ButtonClickHandler::new(move |_| {
                                        selected.set("Analytics");
                                    }))),
                            )
                            .child(
                                nav_heading_menu_item()
                                    .label(NodeContent::from("Documentation"))
                                    .description(Some(NodeContent::from(
                                        "API reference and guides",
                                    )))
                                    .icon(Some(NodeContent::new(|| icon("book"))))
                                    .href(Some(LinkDestination::Path("#docs".into())))
                                    .on_click(Some(ButtonClickHandler::new(move |event| {
                                        event.prevent_default();
                                        selected.set("Documentation");
                                    }))),
                            )
                            .child(
                                nav_heading_menu_item()
                                    .label(NodeContent::from("Admin Console"))
                                    .description(Some(NodeContent::from(
                                        "Requires organization owner role",
                                    )))
                                    .icon(Some(NodeContent::new(|| icon("shield"))))
                                    .is_disabled(true),
                            ),
                    ),
            )
            .child(
                astryx_nsh::text(move || {
                    SharedString::from(format!("Selected: {}", selected.get()))
                })
                .text_type(TextType::Supporting),
            ),
    )
}
