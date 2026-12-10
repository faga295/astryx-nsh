use astryx_nsh::{
    ButtonVariant, IconColor, NodeContent, ToastOptions, TopNavMenuItemData, button, icon, stack,
    toast_viewport, top_nav, top_nav_heading, top_nav_item, top_nav_menu, use_toast,
};
use nsh_core::prelude::*;

#[component]
fn TopNavMenuDemo() -> impl IntoElement {
    let show_toast = use_toast();

    view().p(px(24.)).child(
        stack()
            .width(DefiniteLength::from(px(600.)))
            .max_width(DefiniteLength::from(relative(1.)))
            .child(
                top_nav()
                    .label(Some("Menu demo".into()))
                    .heading(Some(NodeContent::new(|| {
                        top_nav_heading().heading(Some("Platform".into()))
                    })))
                    .start_content(Some(NodeContent::List(vec![
                        NodeContent::new(|| {
                            top_nav_item()
                                .label("Home")
                                .href(Some("#".into()))
                                .is_selected(true)
                        }),
                        NodeContent::new(|| {
                            top_nav_menu().label("Tools").items(vec![
                                TopNavMenuItemData {
                                    title: "Analytics".into(),
                                    description: Some("View traffic and engagement metrics".into()),
                                    icon: Some(NodeContent::new(|| icon("chart"))),
                                    href: Some("#analytics".into()),
                                    on_click: None,
                                    has_close_on_select: None,
                                },
                                TopNavMenuItemData {
                                    title: "Team Members".into(),
                                    description: Some("Manage your team and permissions".into()),
                                    icon: Some(NodeContent::new(|| icon("users"))),
                                    href: Some("#team".into()),
                                    on_click: None,
                                    has_close_on_select: None,
                                },
                                TopNavMenuItemData {
                                    title: "Settings".into(),
                                    description: Some("Configure your workspace".into()),
                                    icon: Some(NodeContent::new(|| icon("settings"))),
                                    href: Some("#settings".into()),
                                    on_click: None,
                                    has_close_on_select: None,
                                },
                            ])
                        }),
                    ])))
                    .end_content(Some(NodeContent::new(move || {
                        button("Search")
                            .variant(ButtonVariant::Ghost)
                            .icon(Some(NodeContent::new(|| {
                                icon("search").color(IconColor::Inherit)
                            })))
                            .is_icon_only(true)
                            .on_click(move || {
                                let _ = show_toast
                                    .show(ToastOptions::new("Demo: search would open here"));
                            })
                    }))),
            ),
    )
}

pub fn scene() -> impl IntoElement {
    toast_viewport().child(top_nav_menu_demo())
}
