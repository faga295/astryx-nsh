use astryx_nsh::time_input;
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let value = signal(None::<SharedString>);
    view().p(px(24.)).child(
        time_input()
            .label("Time")
            .placeholder("Select a time")
            .value(move || value.get())
            .on_change(move |next: &Option<SharedString>| value.set(next.clone())),
    )
}
