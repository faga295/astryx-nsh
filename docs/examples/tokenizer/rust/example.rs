use astryx_nsh::{
    CallbackProp, SearchSource, SearchableItem, SyncCallbackProp, TokenizerChange, stack,
    tokenizer,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let tags = || {
        [
            ("1", "Design"),
            ("2", "Engineering"),
            ("3", "Marketing"),
            ("4", "Product"),
            ("5", "Research"),
            ("6", "Sales"),
        ]
        .map(|(id, label)| SearchableItem {
            id: id.into(),
            label: label.into(),
            ..Default::default()
        })
        .to_vec()
    };
    let value = signal(tags().into_iter().take(2).collect::<Vec<_>>());
    view().p(px(24.)).child(
        stack()
            .width(DefiniteLength::from(relative(1.0)))
            .max_width(DefiniteLength::from(px(400.0)))
            .child(
                tokenizer()
                    .label("Tags")
                    .placeholder("Search...")
                    .value(value)
                    .search_source(SearchSource {
                        bootstrap: CallbackProp::sync(move |()| tags()),
                        search: CallbackProp::sync(move |(query, _): (SharedString, _)| {
                            tags()
                                .into_iter()
                                .filter(|tag| {
                                    tag.label.to_lowercase().contains(&query.to_lowercase())
                                })
                                .collect()
                        }),
                        cancel: None,
                    })
                    .on_change(Some(SyncCallbackProp::new(
                        move |(items, _): (Vec<SearchableItem>, TokenizerChange)| value.set(items),
                    ))),
            ),
    )
}
