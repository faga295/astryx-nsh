use astryx_nsh::{
    ButtonSize, ButtonVariant, NodeContent, ToastDismissReason, ToastOptions, ToastType, button,
    toast, toast_viewport, use_toast,
};
use nsh_core::prelude::*;

#[component]
fn ToastDemo() -> impl IntoElement {
    let show_toast = use_toast();

    view().p(px(24.)).child(
        toast()
            .kind(ToastType::Info)
            .body("Document saved successfully")
            .end_content(Some(NodeContent::new(move || {
                button("Show toast")
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::Sm)
                    .on_click(move || {
                        let _ = show_toast.show(ToastOptions::new("Document saved successfully"));
                    })
            })))
            .is_auto_hide(false)
            .auto_hide_duration(5000u32)
            .is_exiting(false)
            .on_dismiss(|_: &ToastDismissReason| {}),
    )
}

pub fn scene() -> impl IntoElement {
    toast_viewport().child(toast_demo())
}
