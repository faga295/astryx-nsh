use astryx_nsh::{TextEntryChangeHandler, text_input};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let value = signal(SharedString::default());
    view().p(px(24.)).child(
        view().w(px(300.)).child(
            text_input("Name")
                .value(value)
                .placeholder("Enter your name")
                .on_change(Some(TextEntryChangeHandler::new(move |(next, _)| {
                    value.set(next)
                }))),
        ),
    )
}
