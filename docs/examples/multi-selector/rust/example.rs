use astryx_nsh::{
    MultiSelectorChange, SelectorItem, SelectorOptionData, SyncCallbackProp, multi_selector,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let value = signal(Vec::<SharedString>::new());
    let options = [("apple", "Apple"), ("orange", "Orange"), ("banana", "Banana")]
        .map(|(val, label)| {
            SelectorItem::Option(SelectorOptionData {
                value: val.into(),
                label: Some(label.into()),
                ..Default::default()
            })
        })
        .to_vec();

    view().p(px(24.0)).child(
        multi_selector()
            .label("Fruit")
            .options(options)
            .value(value)
            .on_change(Some(SyncCallbackProp::new(
                move |(next, _): (Vec<SharedString>, Option<MultiSelectorChange>)| {
                    value.set(next)
                },
            ))),
    )
}
