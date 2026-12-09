use astryx_nsh::{ToastDismissReason, ToastType, button, toast};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let open = signal(false);
    view()
        .gap(px(12.))
        .p(px(24.))
        .child(button("Show toast").on_click(move || open.set(true)))
        .child(when(
            move || open.get(),
            move || {
                toast()
                    .kind(ToastType::Info)
                    .body("Changes saved")
                    .is_auto_hide(true)
                    .auto_hide_duration(5000u32)
                    .gesture_direction(1i32)
                    .on_dismiss(move |_: &ToastDismissReason| open.set(false))
            },
        ))
}
