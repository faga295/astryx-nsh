use astryx_nsh::{
    NodeContent, TextEntryChangeHandler, input_group, input_group_text, text_input,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let url = signal(SharedString::default());
    view().p(px(24.)).child(
        input_group()
            .label("Website")
            .width(DefiniteLength::from(px(400.)))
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
    )
}
