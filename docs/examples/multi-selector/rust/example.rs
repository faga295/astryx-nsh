use astryx_nsh::{
    MultiSelectorChange, MultiSelectorTriggerDisplay, SelectorItem, SyncCallbackProp,
    multi_selector,
};
use nsh_core::prelude::*;
pub fn scene() -> impl IntoElement {
    let value = signal(vec![SharedString::from("Design")]);
    multi_selector()
        .label("Teams")
        .value(value)
        .options(
            ["Design", "Development", "Sales"]
                .map(SelectorItem::from)
                .to_vec(),
        )
        .has_search(true)
        .has_select_all(true)
        .has_clear(true)
        .trigger_display(MultiSelectorTriggerDisplay::Labels)
        .on_change(Some(SyncCallbackProp::new(
            move |(next, _): (Vec<SharedString>, Option<MultiSelectorChange>)| value.set(next),
        )))
}
