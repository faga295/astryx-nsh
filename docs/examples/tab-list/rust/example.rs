use astryx_nsh::{tab, tab_list};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let value = signal(SharedString::from("home"));
    view().p(px(24.0)).child(
        tab_list()
            .value(move || value.get())
            .on_change(move |next: &SharedString| value.set(next.clone()))
            .child(tab().value("home").label("Home"))
            .child(tab().value("projects").label("Projects"))
            .child(tab().value("settings").label("Settings")),
    )
}
