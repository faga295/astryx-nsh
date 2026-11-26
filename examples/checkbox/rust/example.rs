use astryx_nsh::checkbox;
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let enabled = signal(false);
    checkbox("Notifications")
        .checked(move || enabled.get())
        .on_change(move |next: &bool| enabled.set(*next))
}
