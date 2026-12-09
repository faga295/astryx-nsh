use astryx_nsh::{SelectorItem, SelectorOptionData, SyncCallbackProp, selector};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let value = signal(None::<SharedString>);
    view().p(px(24.0)).child(
        selector("Fruit")
            .options(vec![
                SelectorItem::Option(SelectorOptionData {
                    value: "apple".into(),
                    label: Some("Apple".into()),
                    ..Default::default()
                }),
                SelectorItem::Option(SelectorOptionData {
                    value: "orange".into(),
                    label: Some("Orange".into()),
                    ..Default::default()
                }),
                SelectorItem::Option(SelectorOptionData {
                    value: "banana".into(),
                    label: Some("Banana".into()),
                    ..Default::default()
                }),
            ])
            .value(value)
            .on_change(Some(SyncCallbackProp::new(move |next| value.set(next)))),
    )
}
