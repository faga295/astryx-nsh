use astryx_nsh::{CheckboxChangeHandler, switch};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let value = signal(true);
    view().p(px(24.0)).child(
        switch()
            .label("Notify my team")
            .value(move || value.get())
            .on_change(Some(CheckboxChangeHandler::new(move |next, _| {
                value.set(next)
            }))),
    )
}
