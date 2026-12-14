use astryx_nsh::{
    BadgeVariant, ButtonClickHandler, IconSize, NavHeadingMenuSize, NodeContent, badge, icon,
    nav_heading_menu, nav_heading_menu_item, nav_icon, stack, top_nav, top_nav_heading,
    top_nav_item,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let workspace = signal("Astryx Studio");
    let selected = signal("Overview");

    let workspace_option =
        move |label: &'static str, description: &'static str, icon_name: &'static str| {
            nav_heading_menu_item()
                .label(NodeContent::from(label))
                .description(Some(NodeContent::from(description)))
                .icon(Some(NodeContent::new(move || icon(icon_name))))
                .on_click(Some(ButtonClickHandler::new(move |_| workspace.set(label))))
        };

    let nav_item = move |label: &'static str| {
        top_nav_item()
            .label(label)
            .is_selected(move || selected.get() == label)
            .click_handler(Some(ButtonClickHandler::new(move |_| selected.set(label))))
    };

    view().p(px(24.)).child(
        stack()
            .width(DefiniteLength::from(px(600.)))
            .max_width(DefiniteLength::from(relative(1.)))
            .child(
                top_nav()
                    .label(Some("Workspace header".into()))
                    .heading(Some(NodeContent::new(move || {
                        top_nav_heading()
                            .logo(Some(NodeContent::new(|| {
                                nav_icon(NodeContent::new(|| icon("box").size(IconSize::Sm)))
                            })))
                            .superheading(Some("Acme".into()))
                            .heading(move || Some(SharedString::from(workspace.get())))
                            .subheading(Some("Production".into()))
                            .header_end_content(Some(NodeContent::new(|| {
                                badge().label("Pro").variant(BadgeVariant::Info)
                            })))
                            .menu(Some(NodeContent::new(move || {
                                nav_heading_menu()
                                    .size(NavHeadingMenuSize::Md)
                                    .child(workspace_option(
                                        "Astryx Studio",
                                        "Core design workspace",
                                        "box",
                                    ))
                                    .child(workspace_option(
                                        "Data Console",
                                        "Pipelines & metrics",
                                        "chart",
                                    ))
                                    .child(workspace_option(
                                        "Docs Portal",
                                        "Component guides",
                                        "book",
                                    ))
                            })))
                    })))
                    .start_content(Some(NodeContent::List(vec![
                        NodeContent::new(move || nav_item("Overview")),
                        NodeContent::new(move || nav_item("Releases")),
                    ]))),
            ),
    )
}
