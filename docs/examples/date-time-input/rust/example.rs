use astryx_nsh::{date_time_input, stack};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let date_time = signal(Option::<SharedString>::None);

    view().p(px(24.0)).child(
        stack()
            .width(DefiniteLength::from(relative(1.0)))
            .max_width(DefiniteLength::from(px(400.0)))
            .child(
                date_time_input()
                    .label("Meeting time")
                    .placeholder("Select a date")
                    .value(move || date_time.get())
                    .on_change(move |next: &Option<SharedString>| date_time.set(next.clone()))
                    .has_clear(true),
            ),
    )
}
