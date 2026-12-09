use astryx_nsh::{tab, tab_list};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let value = signal(SharedString::from("tab-1"));
    view().p(px(24.0)).child(
        tab_list()
            .value(move || value.get())
            .on_change(move |next: &SharedString| value.set(next.clone()))
            .child(tab().value("tab-1").label("Overview"))
            .child(tab().value("tab-2").label("Activity")),
    )
}
