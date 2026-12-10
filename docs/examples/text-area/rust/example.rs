use astryx_nsh::{TextEntryChangeHandler, text_area};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let value = signal(SharedString::default());
    view().p(px(24.0)).child(
        view().w(px(400.0)).max_w(relative(1.0)).child(
            text_area("Description")
                .value(value)
                .placeholder("Enter a description...")
                .on_change(Some(TextEntryChangeHandler::new(move |(next, _)| {
                    value.set(next)
                }))),
        ),
    )
}
