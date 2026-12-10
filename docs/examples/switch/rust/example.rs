use astryx_nsh::{CheckboxChangeHandler, switch};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let enabled = signal(true);
    view().p(px(24.0)).child(
        switch()
            .label("Enable notifications")
            .value(move || enabled.get())
            .on_change(Some(CheckboxChangeHandler::new(move |next, _| {
                enabled.set(next)
            }))),
    )
}
