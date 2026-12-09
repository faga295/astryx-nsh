use astryx_nsh::{TextEntryChangeHandler, text_input};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let value = signal(SharedString::from("Jordan"));
    view().p(px(24.)).child(
        text_input("Name")
            .value(value)
            .on_change(Some(TextEntryChangeHandler::new(move |(next, _)| {
                value.set(next)
            }))),
    )
}
