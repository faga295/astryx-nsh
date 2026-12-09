use astryx_nsh::{date_input, stack};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let date = signal(Option::<SharedString>::None);

    view().p(px(24.0)).child(
        stack()
            .width(DefiniteLength::from(relative(1.0)))
            .max_width(DefiniteLength::from(px(400.0)))
            .child(
                date_input()
                    .label("Start date")
                    .placeholder("Select a date")
                    .value(move || date.get())
                    .on_change(move |next: &Option<SharedString>| date.set(next.clone()))
                    .has_clear(true),
            ),
    )
}
