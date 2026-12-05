use astryx_nsh::{TextColor, TextSize, TimeHourFormat, text, time_input, v_stack};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let time = signal(Some(SharedString::from("09:30")));
    v_stack()
        .gap(3.)
        .child(
            time_input()
                .label("Daily standup")
                .value(move || time.get())
                .hour_format(TimeHourFormat::H12)
                .increment(15)
                .has_clear(true)
                .on_change(move |next: &Option<SharedString>| time.set(next.clone())),
        )
        .child(
            text(move || {
                format!(
                    "ISO time: {}",
                    time.get().as_deref().unwrap_or("none")
                )
            })
            .size(TextSize::Small)
            .color(TextColor::Secondary),
        )
}
