use astryx_nsh::checkbox;
use nsh_core::prelude::*;

pub fn notification_option(enabled: Signal<bool>) -> impl IntoElement {
    checkbox("Notifications")
        .checked(move || enabled.get())
        .on_change(move |next: &bool| enabled.set(*next))
}
