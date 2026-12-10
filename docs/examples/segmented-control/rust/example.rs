use astryx_nsh::{segmented_control, segmented_control_item};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let value = signal(SharedString::new_static("grid"));
    view().p(px(24.0)).child(
        segmented_control()
            .label("View mode")
            .value(value)
            .on_change(move |next: &SharedString| value.set(next.clone()))
            .child(segmented_control_item().value("grid").label("Grid"))
            .child(segmented_control_item().value("list").label("List"))
            .child(segmented_control_item().value("table").label("Table")),
    )
}
