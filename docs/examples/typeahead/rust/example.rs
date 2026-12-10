use astryx_nsh::{CallbackProp, SearchSource, SearchableItem, stack, typeahead};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let fruits = || {
        [
            ("1", "Apple"),
            ("2", "Banana"),
            ("3", "Cherry"),
            ("4", "Date"),
            ("5", "Elderberry"),
            ("6", "Fig"),
            ("7", "Grape"),
            ("8", "Honeydew"),
        ]
        .map(|(id, label)| SearchableItem {
            id: id.into(),
            label: label.into(),
            ..Default::default()
        })
        .to_vec()
    };
    let source = SearchSource {
        bootstrap: CallbackProp::sync(move |()| fruits().into_iter().take(5).collect()),
        search: CallbackProp::sync(move |(query, _): (SharedString, _)| {
            fruits()
                .into_iter()
                .filter(|item| item.label.to_lowercase().contains(&query.to_lowercase()))
                .collect()
        }),
        cancel: None,
    };
    let value = signal(None::<SearchableItem>);
    view().p(px(24.)).child(
        stack().width(DefiniteLength::from(px(320.))).child(
            typeahead()
                .label("Fruit")
                .placeholder("Search fruits...")
                .search_source(source)
                .value(value)
                .on_change(move |next: &Option<SearchableItem>| value.set(next.clone())),
        ),
    )
}
