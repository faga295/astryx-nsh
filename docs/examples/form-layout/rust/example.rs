use astryx_nsh::{FormLayoutDirection, TextEntryChangeHandler, form_layout, text_input};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let first = signal(SharedString::new_static("Priya"));
    let last = signal(SharedString::new_static("Sharma"));
    let email = signal(SharedString::new_static("priya.sharma@example.com"));
    let city = signal(SharedString::new_static("San Francisco"));
    let state = signal(SharedString::new_static("CA"));
    let zip = signal(SharedString::new_static("94105"));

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
            )
            .child(
                form_layout()
                    .direction(FormLayoutDirection::Horizontal)
                    .child(
                        text_input("City")
                            .value(city)
                            .on_change(Some(TextEntryChangeHandler::new(move |(next, _)| {
                                city.set(next);
                            }))),
                    )
                    .child(
                        text_input("State")
                            .value(state)
                            .on_change(Some(TextEntryChangeHandler::new(move |(next, _)| {
                                state.set(next);
                            }))),
                    )
                    .child(
                        text_input("ZIP")
                            .value(zip)
                            .on_change(Some(TextEntryChangeHandler::new(move |(next, _)| {
                                zip.set(next);
                            }))),
                    ),
            ),
    )
}
