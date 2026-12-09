use astryx_nsh::{radio_list, radio_list_item};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let value = signal(SharedString::new_static("email"));
    view().p(px(24.0)).child(
        radio_list()
            .label("Notification preference")
            .value(value)
            .on_change(move |next: &SharedString| value.set(next.clone()))
            .child(radio_list_item().label("Email").value("email"))
            .child(radio_list_item().label("SMS").value("sms"))
            .child(radio_list_item().label("Push notification").value("push")),
    )
}
