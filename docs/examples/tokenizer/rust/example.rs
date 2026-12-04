use astryx_nsh::{
    CallbackProp, SearchSource, SearchableItem, SyncCallbackProp, TokenizerChange,
    TokenizerOverflowBehavior, tokenizer,
};
use nsh_core::prelude::*;
pub fn scene() -> impl IntoElement {
    let tags = || {
        ["Design", "Docs", "Engineering", "Support", "Operations"]
            .map(|s| SearchableItem {
                id: s.into(),
                label: s.into(),
                ..Default::default()
            })
            .to_vec()
    };
    let value = signal(tags().into_iter().take(4).collect::<Vec<_>>());
    view().max_w(px(260.)).child(
        tokenizer()
            .token_overflow_behavior(TokenizerOverflowBehavior::UnfocusedLayer)
            .label("Tags")
            .value(value)
            .has_entries_on_focus(true)
            .has_create(true)
            .has_clear(true)
            .search_source(SearchSource {
                bootstrap: CallbackProp::sync(move |()| tags()),
                search: CallbackProp::sync(move |(q, _): (SharedString, _)| {
                    tags()
                        .into_iter()
                        .filter(|t| t.label.to_lowercase().contains(&q.to_lowercase()))
                        .collect()
                }),
                cancel: None,
            })
            .on_change(Some(SyncCallbackProp::new(
                move |(items, _): (Vec<SearchableItem>, TokenizerChange)| value.set(items),
            ))),
    )
}
