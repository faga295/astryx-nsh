use astryx_nsh::{ToastDismissReason, ToastType, button, toast};
use nsh_core::prelude::*;
pub fn scene() -> impl IntoElement {
    let shown = signal(false);
    view()
        .child(button("Notify").on_click(move || shown.set(true)))
        .child(when(
            move || shown.get(),
            move || {
                toast()
                    .kind(ToastType::Info)
                    .body("Changes saved")
                    .is_auto_hide(true)
                    .auto_hide_duration(5000u32)
                    .gesture_direction(1i32)
                    .on_dismiss(move |_: &ToastDismissReason| shown.set(false))
            },
        ))
}
