use astryx_nsh::{FormLayoutDirection, TextEntryChangeHandler, form_layout, text_input};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let first = signal(SharedString::new_static("Priya"));
    let last = signal(SharedString::new_static("Sharma"));
    let email = signal(SharedString::new_static("priya.sharma@example.com"));
    view().p(px(24.)).child(
        form_layout()
            .child(
                form_layout()
                    .direction(FormLayoutDirection::Horizontal)
                    .child(
                        text_input("First Name")
                            .value(first)
                            .on_change(Some(TextEntryChangeHandler::new(move |(next, _)| {
                                first.set(next);
                            }))),
                    )
                    .child(
                        text_input("Last Name")
                            .value(last)
                            .on_change(Some(TextEntryChangeHandler::new(move |(next, _)| {
                                last.set(next);
                            }))),
                    ),
            )
            .child(
                text_input("Email")
                    .value(email)
                    .on_change(Some(TextEntryChangeHandler::new(move |(next, _)| {
                        email.set(next);
                    }))),
            ),
    )
}
