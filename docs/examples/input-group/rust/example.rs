use astryx_nsh::{
    NodeContent, StackDirection, TextEntryChangeHandler, input_group, input_group_text, stack,
    text_input,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let price = signal(SharedString::default());
    let url = signal(SharedString::default());

    view().p(px(24.)).child(
        stack()
            .direction(StackDirection::Vertical)
            .gap(4.0)
            .width(Some(DefiniteLength::from(relative(1.0))))
            .max_width(Some(DefiniteLength::from(px(400.0))))
            .child(
                input_group()
                    .label("Price")
                    .child(input_group_text().children(NodeContent::from("$")))
                    .child(
                        text_input("Amount")
                            .is_label_hidden(true)
                            .value(price)
                            .placeholder("0.00")
                            .on_change(Some(TextEntryChangeHandler::new(move |(next, _)| {
                                price.set(next);
                            }))),
                    ),
            )
            .child(
                input_group()
                    .label("Website")
                    .child(input_group_text().children(NodeContent::from("https://")))
                    .child(
                        text_input("URL")
                            .is_label_hidden(true)
                            .value(url)
                            .placeholder("example")
                            .on_change(Some(TextEntryChangeHandler::new(move |(next, _)| {
                                url.set(next);
                            }))),
                    )
                    .child(input_group_text().children(NodeContent::from(".com"))),
            ),
    )
}
