use astryx_nsh::{CallbackProp, SearchSource, SearchableItem, command_palette};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let commands = || {
        [
            ("home", "Home"),
            ("settings", "Settings"),
            ("profile", "Profile"),
            ("dashboard", "Dashboard"),
            ("help", "Help"),
        ]
        .map(|(id, label)| SearchableItem {
            id: id.into(),
            label: label.into(),
            ..Default::default()
        })
        .to_vec()
    };

    view().p(px(24.0)).child(
        command_palette()
            .is_open(true)
            .is_inline(true)
            .on_open_change(|_: &bool| {})
            .search_source(SearchSource {
                bootstrap: CallbackProp::sync(move |()| commands()),
                search: CallbackProp::sync(move |(q, _): (SharedString, _)| {
                    commands()
                        .into_iter()
                        .filter(|c| c.label.to_lowercase().contains(&q.to_lowercase()))
                        .collect()
                }),
                cancel: None,
            }),
    )
}
