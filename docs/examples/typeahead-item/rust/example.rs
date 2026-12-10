use astryx_nsh::{
    AvatarSize, CallbackProp, ContentRenderer, NodeContent, SearchSource, SearchableItem, avatar,
    center, typeahead, typeahead_item,
};
use nsh_core::prelude::*;

const PEOPLE: &[(&str, &str, &str)] = &[
    ("1", "Alice Johnson", "Engineer"),
    ("2", "Bob Smith", "Designer"),
    ("3", "Charlie Brown", "Product Manager"),
    ("4", "Diana Prince", "Data Scientist"),
    ("5", "Eve Davis", "QA Engineer"),
];

fn person_role(id: &str) -> &'static str {
    PEOPLE
        .iter()
        .find(|(pid, _, _)| *pid == id)
        .map(|(_, _, role)| *role)
        .unwrap_or("")
}

pub fn scene() -> impl IntoElement {
    let people = || {
        PEOPLE
            .iter()
            .map(|(id, label, _)| SearchableItem {
                id: (*id).into(),
                label: (*label).into(),
                ..Default::default()
            })
            .collect::<Vec<_>>()
    };
    let source = SearchSource {
        bootstrap: CallbackProp::sync(move |()| people().into_iter().take(4).collect()),
        search: CallbackProp::sync(move |(query, _): (SharedString, _)| {
            people()
                .into_iter()
                .filter(|item| item.label.to_lowercase().contains(&query.to_lowercase()))
                .collect()
        }),
        cancel: None,
    };
    let value = signal(None::<SearchableItem>);

    view().p(px(24.)).child(
        center().width(Some(DefiniteLength::from(px(320.)))).child(
            typeahead()
                .label("Assignee")
                .placeholder("Search people...")
                .search_source(source)
                .value(value)
                .on_change(move |next: &Option<SearchableItem>| value.set(next.clone()))
                .render_item(Some(ContentRenderer::new(|item: &SearchableItem| {
                    let name = item.label.clone();
                    let role = person_role(item.id.as_ref());
                    typeahead_item()
                        .item(item.clone())
                        .icon(Some(NodeContent::new(move || {
                            avatar().name(name.clone()).size(AvatarSize::Md)
                        })))
                        .description(role)
                }))),
        ),
    )
}
