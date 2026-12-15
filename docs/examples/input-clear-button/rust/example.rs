use astryx_nsh::{
    ButtonClickHandler, StackCrossAlignment, StackDirection, TextEntryChangeHandler,
    h_stack, input_clear_button, stack, text, text_input,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let query = signal(SharedString::from("Design review"));
    let cleared = signal(0_i32);
    let query_for_button = query;
    let cleared_for_button = cleared;

    view().p(px(24.0)).child(
        stack()
            .direction(StackDirection::Vertical)
            .gap(4.0)
            .width(DefiniteLength::from(px(320.0)))
            .child(
                text_input("Search projects")
                    .has_clear(true)
                    .value(query)
                    .placeholder("Type to search")
                    .on_change(Some(TextEntryChangeHandler::new(move |(next, _)| {
                        query.set(next);
                    }))),
            )
            .child(
                h_stack()
                    .gap(2.0)
                    .v_align(Some(StackCrossAlignment::Center))
                    .child(
                        input_clear_button()
                            .label("Clear search results")
                            .click_handler(Some(ButtonClickHandler::new(move |_| {
                                query_for_button.set(SharedString::default());
                                cleared_for_button.update(|count| *count += 1);
                            }))),
                    )
                    .child(text(move || {
                        format!("Clear activations: {}", cleared.get())
                    })),
            ),
    )
}
