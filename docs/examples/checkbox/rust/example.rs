use astryx_nsh::{CheckboxChangeHandler, StackDirection, checkbox_input, stack};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let notifications = signal(true);
    let marketing = signal(false);

    view().p(px(24.0)).child(
        stack()
            .direction(StackDirection::Vertical)
            .gap(2.0)
            .child(
                checkbox_input("Checked")
                    .value(move || notifications.get())
                    .on_change(Some(CheckboxChangeHandler::new(move |checked, _| {
                        notifications.set(checked);
                    }))),
            )
            .child(
                checkbox_input("Unchecked")
                    .value(move || marketing.get())
                    .on_change(Some(CheckboxChangeHandler::new(move |checked, _| {
                        marketing.set(checked);
                    }))),
            ),
    )
}
