use astryx_nsh::{CalendarValue, TextColor, TextSize, calendar, text, v_stack};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let selected = signal(CalendarValue::from("2026-03-15"));
    v_stack()
        .gap(3.)
        .child(
            calendar()
                .value(move || Some(selected.get()))
                .has_week_numbers(true)
                .on_change(move |next: &CalendarValue| selected.set(next.clone())),
        )
        .child(
            text(move || match selected.get() {
                CalendarValue::Single(s) => format!("Selected: {s}"),
                CalendarValue::Range(r) => format!("Selected: {} – {}", r.start, r.end),
            })
            .size(TextSize::Small)
            .color(TextColor::Secondary),
        )
}
