use astryx_nsh::{TextColor, TextSize, date_input, text, v_stack};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let date = signal(Some(SharedString::from("2026-04-12")));
    v_stack()
        .gap(3.)
        .child(
            date_input()
                .label("Launch date")
                .value(move || date.get())
                .min("2026-01-01")
                .max("2026-12-31")
                .has_clear(true)
                .on_change(move |next: &Option<SharedString>| date.set(next.clone())),
        )
        .child(
            text(move || {
                format!(
                    "ISO value: {}",
                    date.get().as_deref().unwrap_or("none")
                )
            })
            .size(TextSize::Small)
            .color(TextColor::Secondary),
        )
}
