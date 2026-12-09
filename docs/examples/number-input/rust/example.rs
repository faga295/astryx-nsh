use astryx_nsh::number_input;
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let value = signal(Some(3.0));
    view().p(px(24.0)).child(
        number_input()
            .label("Count")
            .value(value)
            .on_change(move |next: &Option<f64>| value.set(*next)),
    )
}
