use astryx_nsh::{radio_list, radio_list_item};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let delivery = signal(SharedString::new_static("email"));
    radio_list()
        .label("Delivery")
        .value(delivery)
        .on_change(move |next: &SharedString| delivery.set(next.clone()))
        .child(radio_list_item().label("Email").value("email"))
        .child(radio_list_item().label("Text message").value("sms"))
}
