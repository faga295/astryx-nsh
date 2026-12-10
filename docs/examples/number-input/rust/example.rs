use astryx_nsh::{SyncCallbackProp, number_input};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let value = signal(Some(0.0));
    view().p(px(24.0)).child(
        number_input()
            .width(DefiniteLength::from(px(300.0)))
            .label("Quantity")
            .placeholder("Enter quantity")
            .value(value)
            .on_change(move |next: &Option<f64>| value.set(*next))
            .format_value(Some(SyncCallbackProp::new(|number: f64| {
                SharedString::from(format!("{number} items"))
            })))
            .has_number_steppers(true),
    )
}
