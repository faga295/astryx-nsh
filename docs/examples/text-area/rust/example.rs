use astryx_nsh::{TextEntryChangeHandler, text_area};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let value = signal(SharedString::from("Some notes"));
    view().p(px(24.0)).child(
        text_area("Notes")
            .value(value)
            .on_change(Some(TextEntryChangeHandler::new(move |(next, _)| {
                value.set(next)
            }))),
    )
}
