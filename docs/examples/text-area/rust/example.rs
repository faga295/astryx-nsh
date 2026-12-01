use astryx_nsh::{TextEntryChangeHandler, text_area};
use nsh_core::prelude::*;
pub fn scene() -> impl IntoElement {
    let notes = signal(SharedString::default());
    view()
        .gap(px(12.))
        .child(
            text_area("Release notes")
                .placeholder("What changed?")
                .rows(4u32)
                .max_length(Some(12u32))
                .description("Summarize the changes for your team")
                .value(notes)
                .on_change(Some(TextEntryChangeHandler::new(move |(v, _)| {
                    notes.set(v)
                }))),
        )
        .child(text(move || format!("Draft: {}", notes.get())))
        .child(
            text_area("Archived notes")
                .value("Released")
                .is_disabled(true)
                .disabled_message("This release is archived"),
        )
}
