use astryx_nsh::{CallbackProp, SearchSource, SearchableItem, command_palette};
use nsh_core::prelude::*;
pub fn scene() -> impl IntoElement {
    let commands = || {
        ["Open", "Save"]
            .map(|s| SearchableItem {
                id: s.into(),
                label: s.into(),
                ..Default::default()
            })
            .to_vec()
    };
    let last = signal(SharedString::default());
    view()
        .child(
            command_palette()
                .is_inline(true)
                .is_open(true)
                .search_source(SearchSource {
                    bootstrap: CallbackProp::sync(move |()| commands()),
                    search: CallbackProp::sync(move |(q, _): (SharedString, _)| {
                        commands()
                            .into_iter()
                            .filter(|c| c.label.to_lowercase().contains(&q.to_lowercase()))
                            .collect()
                    }),
                    cancel: None,
                })
                .on_value_change(move |id: &SharedString| last.set(id.clone())),
        )
        .child(text(move || {
            if last.get().is_empty() {
                String::new()
            } else {
                format!("Ran {}", last.get())
            }
        }))
}
