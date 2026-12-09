use astryx_nsh::{CalendarMode, CalendarValue, calendar};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let value = signal(CalendarValue::from("2026-04-15"));

    view().p(px(24.)).child(
        calendar()
            .mode(CalendarMode::Single)
            .value(move || Some(value.get()))
            .on_change(move |next: &CalendarValue| value.set(next.clone())),
    )
}
