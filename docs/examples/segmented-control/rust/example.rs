use astryx_nsh::{segmented_control, segmented_control_item};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let value = signal(SharedString::new_static("option-1"));
    view().p(px(24.0)).child(
        segmented_control()
            .label("Range")
            .value(value)
            .on_change(move |next: &SharedString| value.set(next.clone()))
            .child(segmented_control_item().value("option-1").label("Day"))
            .child(segmented_control_item().value("option-2").label("Week")),
    )
}
