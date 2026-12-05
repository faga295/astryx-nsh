use astryx_nsh::{TextColor, TextSize, TimeHourFormat, date_time_input, text, v_stack};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let dt = signal(Some(SharedString::from("2026-08-10T09:00")));
    v_stack()
        .gap(3.)
        .child(
            date_time_input()
                .label("Release window")
                .value(move || dt.get())
                .hour_format(TimeHourFormat::H24)
                .time_option_interval(30)
                .has_clear(true)
                .on_change(move |next: &Option<SharedString>| dt.set(next.clone())),
        )
        .child(
            text(move || {
                format!(
                    "ISO datetime: {}",
                    dt.get().as_deref().unwrap_or("none")
                )
            })
            .size(TextSize::Small)
            .color(TextColor::Secondary),
        )
}
