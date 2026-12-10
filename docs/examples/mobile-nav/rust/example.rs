use astryx_nsh::{
    ButtonClickHandler, ButtonVariant, IconColor, NodeContent, button, icon, mobile_nav,
    side_nav_item, side_nav_section,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let is_open = signal(false);
    let selected = signal("Dashboard");

    view()
        .p(px(24.0))
        .child(
            button("Open Navigation")
                .icon(Some(NodeContent::new(|| {
                    icon("menu").color(IconColor::Inherit)
                })))
                .variant(ButtonVariant::Ghost)
                .is_icon_only(true)
                .on_click(move || is_open.set(true)),
        )
        .child(
            mobile_nav()
                .is_open(move || Some(is_open.get()))
                .on_open_change(move |next: &bool| is_open.set(*next))
                .header(Some(NodeContent::from("Navigation")))
                .children(NodeContent::new(move || {
                    view()
                        .child(
                            side_nav_section()
                                .title("Main")
                                .children(NodeContent::new(move || {
                                    view()
                                        .child(nav_item(
                                            "Dashboard",
                                            "/dashboard",
                                            selected,
                                            is_open,
                                        ))
                                        .child(nav_item("Projects", "/projects", selected, is_open))
                                        .child(nav_item(
                                            "Analytics",
                                            "/analytics",
                                            selected,
                                            is_open,
                                        ))
                                })),
                        )
                        .child(
                            side_nav_section()
                                .title("Settings")
                                .children(NodeContent::new(move || {
                                    view()
                                        .child(nav_item("General", "/settings", selected, is_open))
                                        .child(nav_item("Team", "/team", selected, is_open))
                                })),
                        )
                })),
        )
}

fn nav_item(
    label: &'static str,
    href: &'static str,
    selected: Signal<&'static str>,
    is_open: Signal<bool>,
) -> impl IntoElement {
    side_nav_item()
        .label(label)
        .href(Some(href.into()))
        .is_selected(move || selected.get() == label)
        .click_handler(Some(ButtonClickHandler::new(move |event| {
            event.prevent_default();
            selected.set(label);
            is_open.set(false);
        })))
}
