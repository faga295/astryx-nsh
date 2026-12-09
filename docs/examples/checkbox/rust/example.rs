use astryx_nsh::{CheckboxChangeHandler, checkbox_input};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let value = signal(true);

    view().p(px(24.0)).child(
        checkbox_input("Add to calendar")
            .value(move || value.get())
            .on_change(Some(CheckboxChangeHandler::new(move |checked, _| {
                value.set(checked);
            }))),
    )
}
