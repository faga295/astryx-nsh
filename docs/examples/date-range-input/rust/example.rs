use astryx_nsh::{DateRange, DateRangePreset, TextColor, TextSize, date_range_input, text, v_stack};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let range = signal(Some(DateRange {
        start: "2026-07-01".into(),
        end: "2026-07-07".into(),
    }));
    let presets = vec![
        DateRangePreset::new("First week of July", "2026-07-01", "2026-07-07"),
        DateRangePreset::new("Mid July sprint", "2026-07-08", "2026-07-14"),
    ];
    v_stack()
        .gap(3.)
        .child(
            date_range_input()
                .label("Reporting period")
                .value(move || range.get())
                .presets(presets)
                .on_change(move |next: &Option<DateRange>| range.set(next.clone())),
        )
        .child(
            text(move || match range.get() {
                Some(r) => format!("Range: {} to {}", r.start, r.end),
                None => "Range: none".to_string(),
            })
            .size(TextSize::Small)
            .color(TextColor::Secondary),
        )
}
