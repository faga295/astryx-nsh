use astryx_nsh::{SelectorItem, SelectorOptionData, SyncCallbackProp, selector};
use nsh_core::prelude::*;
pub fn scene() -> impl IntoElement {
    let team = signal(None::<SharedString>);
    view()
        .gap(px(12.))
        .child(
            selector("Team")
                .has_search(true)
                .has_clear(true)
                .placeholder("Choose a team")
                .search_placeholder("Filter teams")
                .options(vec![
                    "Design".into(),
                    SelectorItem::Divider,
                    SelectorItem::Section {
                        title: Some("Engineering".into()),
                        options: vec![
                            SelectorOptionData {
                                value: "web".into(),
                                label: Some("Web".into()),
                                description: Some("Browser experience".into()),
                                ..Default::default()
                            },
                            SelectorOptionData {
                                value: "mobile".into(),
                                label: Some("Mobile".into()),
                                disabled: Some(true),
                                ..Default::default()
                            },
                        ],
                    },
                ])
                .value(team)
                .on_change(Some(SyncCallbackProp::new(move |v| team.set(v)))),
        )
        .child(text(move || {
            format!("Selected: {}", team.get().as_deref().unwrap_or("none"))
        }))
}
