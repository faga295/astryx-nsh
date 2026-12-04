use astryx_nsh::{CheckboxChangeHandler, switch};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let enabled = signal(false);
    switch()
        .label("Sync changes")
        .value(move || enabled.get())
        .on_change(Some(CheckboxChangeHandler::new(move |next, _| {
            enabled.set(next)
        })))
}
