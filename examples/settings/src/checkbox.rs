use astryx_nsh::{CheckboxInputValue, checkbox_input};
use nsh_core::prelude::*;

pub fn notification_option(enabled: Signal<bool>) -> impl IntoElement {
    checkbox_input("Notifications")
        .value(move || CheckboxInputValue::from(enabled.get()))
        .on_change(move |checked, _| enabled.set(checked))
}
