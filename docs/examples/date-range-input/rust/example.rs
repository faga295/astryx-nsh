use astryx_nsh::{DateRange, DateRangePreset, date_range_input, stack};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let range = signal(Option::<DateRange>::None);
    let presets = vec![
        DateRangePreset::new("Last 7 days", "2026-07-01", "2026-07-07"),
        DateRangePreset::new("Last 30 days", "2026-06-08", "2026-07-07"),
    ];

    view().p(px(24.0)).child(
        stack()
            .width(DefiniteLength::from(relative(1.0)))
            .max_width(DefiniteLength::from(px(400.0)))
            .child(
                date_range_input()
                    .label("Date range")
                    .value(move || range.get())
                    .on_change(move |next: &Option<DateRange>| range.set(next.clone()))
                    .presets(presets),
            ),
    )
}
