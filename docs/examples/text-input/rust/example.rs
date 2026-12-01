use astryx_nsh::{
    EntryEnterKeyHint, NodeContent, SyncCallbackProp, TextEntryChangeHandler, TextInputType,
    text_input,
};
use nsh_core::prelude::*;
pub fn scene() -> impl IntoElement {
    let query = signal(SharedString::default());
    let submitted = signal(SharedString::default());
    view()
        .gap(px(12.))
        .child(
            text_input("Search projects")
                .input_type(TextInputType::Search)
                .start_icon(NodeContent::from("search"))
                .has_clear(true)
                .html_name("query")
                .placeholder("Project name")
                .enter_key_hint(Some(EntryEnterKeyHint::Search))
                .value(query)
                .on_change(Some(TextEntryChangeHandler::new(move |(v, _)| {
                    query.set(v)
                })))
                .on_enter(Some(SyncCallbackProp::new(move |()| {
                    submitted.set(query.get())
                }))),
        )
        .child(text(move || format!("Query: {}", query.get())))
        .child(text(move || format!("Submitted: {}", submitted.get())))
        .child(
            text_input("Account")
                .value("Project owner")
                .is_read_only(true),
        )
}
