use astryx_nsh::{
    CallbackProp, IconColor, IconSize, SearchSource, SearchableItem, TextColor, TextType,
    base_typeahead, icon, text as astryx_text, theme, v_stack,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let commands = || {
        [
            ("deploy", "Deploy preview", "Release"),
            ("logs", "Tail runtime logs", "Observability"),
            ("theme", "Toggle dark theme", "Appearance"),
            ("docs", "Open API reference", "Docs"),
            ("check", "Run workspace checks", "Quality"),
        ]
        .map(|(id, label, group)| SearchableItem {
            id: id.into(),
            label: label.into(),
            group: Some(group.into()),
            ..Default::default()
        })
        .to_vec()
    };

    let source = SearchSource {
        bootstrap: CallbackProp::sync(move |()| commands()),
        search: CallbackProp::sync(move |(query, _): (SharedString, _)| {
            let needle = query.to_lowercase();
            commands()
                .into_iter()
                .filter(|item| {
                    item.label.to_lowercase().contains(&needle)
                        || item.id.to_lowercase().contains(&needle)
                        || item
                            .group
                            .as_deref()
                            .is_some_and(|g| g.to_lowercase().contains(&needle))
                })
                .collect()
        }),
        cancel: None,
    };

    let selected = signal(None::<SearchableItem>);

    view().p(px(24.0)).child(
        v_stack()
            .gap(3.0)
            .width(DefiniteLength::from(px(340.0)))
            .child(
                view()
                    .flex_row()
                    .items_center()
                    .gap(px(8.0))
                    .px(px(12.0))
                    .rounded(px(8.0))
                    .border_1()
                    .border_color(theme::border)
                    .text_color(theme::foreground)
                    .child(
                        icon("search")
                            .size(IconSize::Sm)
                            .color(Some(IconColor::Secondary)),
                    )
                    .child(
                        view().flex_1().min_w(px(0.0)).child(
                            base_typeahead()
                                .label("Search commands")
                                .placeholder("Search commands...")
                                .search_source(source)
                                .value(selected)
                                .has_entries_on_focus(true)
                                .debounce_ms(0u32)
                                .on_change(move |picked: &Option<SearchableItem>| {
                                    selected.set(picked.clone());
                                }),
                        ),
                    ),
            )
            .child(
                astryx_text(move || match selected.get() {
                    Some(item) => format!("Selected: {} ({})", item.label, item.id).into(),
                    None => SharedString::new_static("No command selected yet."),
                })
                .text_type(TextType::Supporting)
                .color(Some(TextColor::Secondary)),
            ),
    )
}
