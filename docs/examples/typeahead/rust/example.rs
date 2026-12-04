use astryx_nsh::{CallbackProp, SearchSource, SearchableItem, typeahead};
use nsh_core::prelude::*;
pub fn scene() -> impl IntoElement {
    let items = || {
        ["Documentation", "Editor"]
            .map(|label| SearchableItem {
                id: label.into(),
                label: label.into(),
                ..Default::default()
            })
            .to_vec()
    };
    let source = SearchSource {
        bootstrap: CallbackProp::sync(move |()| items()),
        search: CallbackProp::sync(move |(q, _): (SharedString, _)| {
            items()
                .into_iter()
                .filter(|p| p.label.to_lowercase().contains(&q.to_lowercase()))
                .collect()
        }),
        cancel: None,
    };
    let selected = signal(None::<SearchableItem>);
    typeahead()
        .label("Project")
        .search_source(source)
        .has_entries_on_focus(true)
        .value(selected)
        .on_change(move |next: &Option<SearchableItem>| selected.set(next.clone()))
}
