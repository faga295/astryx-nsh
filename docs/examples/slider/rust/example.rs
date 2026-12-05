use astryx_nsh::{SliderValue, SliderValueDisplay, slider};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let volume = signal(SliderValue::Single(60.));
    view().w(px(300.)).child(
        slider()
            .label("Volume")
            .value(volume)
            .min(0.)
            .max(100.)
            .step(5.)
            .value_display(SliderValueDisplay::Text)
            .on_change(move |v: &SliderValue| volume.set(*v)),
    )
}
