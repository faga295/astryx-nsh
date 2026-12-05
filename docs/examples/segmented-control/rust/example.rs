use astryx_nsh::{segmented_control, segmented_control_item};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let mode = signal(SharedString::new_static("list"));
    segmented_control()
        .label("Display")
        .value(mode)
        .on_change(move |next: &SharedString| mode.set(next.clone()))
        .child(segmented_control_item().value("list").label("List"))
        .child(segmented_control_item().value("grid").label("Grid"))
}
