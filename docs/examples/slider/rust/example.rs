use astryx_nsh::{SliderValue, slider};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let value = signal(SliderValue::Single(50.));
    view().p(px(24.0)).child(
        slider()
            .label("Volume")
            .value(value)
            .width(Some(DefiniteLength::from(px(300.0))))
            .on_change(move |next: &SliderValue| value.set(*next)),
    )
}
