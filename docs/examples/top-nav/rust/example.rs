use astryx_nsh::{
    ButtonVariant, IconColor, IconSize, NodeContent, ToastOptions, button, icon, nav_icon, stack,
    toast_viewport, top_nav, top_nav_heading, top_nav_item, use_toast,
};
use nsh_core::prelude::*;

#[component]
fn TopNavDemo() -> impl IntoElement {
    let show_toast = use_toast();

    view().p(px(24.)).child(
        stack()
            .width(DefiniteLength::from(px(600.)))
            .max_width(DefiniteLength::from(relative(1.)))
            .child(
                top_nav()
                    .label(Some("Main navigation".into()))
                    .heading(Some(NodeContent::new(|| {
                        top_nav_heading()
                            .heading(Some("My App".into()))
                            .logo(Some(NodeContent::new(|| {
                                nav_icon(NodeContent::new(|| icon("box").size(IconSize::Sm)))
                            })))
                    })))
                    .start_content(Some(NodeContent::List(vec![
                        NodeContent::new(|| {
                            top_nav_item()
                                .label("Home")
                                .href(Some("#".into()))
                                .is_selected(true)
                        }),
                        NodeContent::new(|| top_nav_item().label("Products").href(Some("#".into()))),
                        NodeContent::new(|| top_nav_item().label("About").href(Some("#".into()))),
                    ])))
                    .end_content(Some(NodeContent::List(vec![
                        NodeContent::new(move || {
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
                        }),
                        NodeContent::new(move || {
                            button("Notifications")
                                .variant(ButtonVariant::Ghost)
                                .icon(Some(NodeContent::new(|| {
                                    icon("notification").color(IconColor::Inherit)
                                })))
                                .is_icon_only(true)
                                .on_click(move || {
                                    let _ = show_toast.show(ToastOptions::new(
                                        "Demo: your notifications would open here",
                                    ));
                                })
                        }),
                        NodeContent::new(move || {
                            button("Profile")
                                .variant(ButtonVariant::Ghost)
                                .icon(Some(NodeContent::new(|| {
                                    icon("users").color(IconColor::Inherit)
                                })))
                                .is_icon_only(true)
                                .on_click(move || {
                                    let _ = show_toast.show(ToastOptions::new(
                                        "Demo: your profile menu would open here",
                                    ));
                                })
                        }),
                    ]))),
            ),
    )
}

pub fn scene() -> impl IntoElement {
    toast_viewport().child(top_nav_demo())
}
