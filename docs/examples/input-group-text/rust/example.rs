use astryx_nsh::{
    FieldSize, IconSize, NodeContent, StackDirection, TextEntryChangeHandler, icon, input_group,
    input_group_text, stack, text_input,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let budget = signal(SharedString::new_static("250"));
    let query = signal(SharedString::default());
    let domain = signal(SharedString::new_static("astryx"));

    view().p(px(24.0)).child(
        stack()
            .direction(StackDirection::Vertical)
            .gap(4.0)
            .width(Some(DefiniteLength::from(relative(1.0))))
            .max_width(Some(DefiniteLength::from(px(400.0))))
            .child(
                input_group()
                    .label("Monthly budget")
                    .child(input_group_text().children(NodeContent::from("$")))
                    .child(
                        text_input("Amount in USD")
                            .is_label_hidden(true)
                            .value(budget)
                            .placeholder("0.00")
                            .on_change(Some(TextEntryChangeHandler::new(move |(next, _)| {
                                budget.set(next);
                            }))),
                    )
                    .child(input_group_text().children(NodeContent::from("USD"))),
            )
            .child(
                input_group()
                    .label("Quick filter")
                    .size(Some(FieldSize::Sm))
                    .child(
                        input_group_text()
                            .children(NodeContent::new(|| icon("search").size(IconSize::Sm))),
                    )
                    .child(
                        text_input("Filter packages")
                            .is_label_hidden(true)
                            .value(query)
                            .placeholder("Filter packages...")
                            .on_change(Some(TextEntryChangeHandler::new(move |(next, _)| {
                                query.set(next);
                            }))),
                    ),
            )
            .child(
                input_group()
                    .label("Project subdomain")
                    .size(Some(FieldSize::Lg))
                    .child(input_group_text().children(NodeContent::from("https://")))
                    .child(
                        text_input("Subdomain")
                            .is_label_hidden(true)
                            .value(domain)
                            .placeholder("project")
                            .on_change(Some(TextEntryChangeHandler::new(move |(next, _)| {
                                domain.set(next);
                            }))),
                    )
                    .child(input_group_text().children(NodeContent::from(".dev"))),
            ),
    )
}
