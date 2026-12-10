use astryx_nsh::{StackDirection, stack, time_input};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let time = signal(None::<SharedString>);
    view().p(px(24.)).child(
        stack()
            .direction(StackDirection::Vertical)
            .width(DefiniteLength::from(relative(1.0)))
            .max_width(DefiniteLength::from(px(400.0)))
            .child(
                time_input()
                    .label("Time")
                    .placeholder("Select a time")
                    .value(move || time.get())
                    .on_change(move |next: &Option<SharedString>| time.set(next.clone())),
            ),
    )
}
