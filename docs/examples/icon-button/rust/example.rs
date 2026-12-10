use astryx_nsh::{IconColor, NodeContent, ToastOptions, icon, icon_button, toast_viewport, use_toast};
use nsh_core::prelude::*;

#[component]
fn IconButtonDemo() -> impl IntoElement {
    let show_toast = use_toast();
    view().p(px(24.)).child(
        icon_button(
            "Settings",
            NodeContent::new(|| icon("wrench").color(IconColor::Inherit)),
        )
        .on_click(move || {
            let _ = show_toast.show(ToastOptions::new("Demo: settings would open here"));
        }),
    )
}

pub fn scene() -> impl IntoElement {
    toast_viewport().child(icon_button_demo())
}
