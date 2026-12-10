use astryx_nsh::{MultiSelectorChange, SelectorItem, SyncCallbackProp, multi_selector};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let value = signal(Vec::<SharedString>::new());
    let options = ["Name", "Email", "Role", "Status", "Created"]
        .map(SelectorItem::from)
        .to_vec();

    view().p(px(24.0)).child(
        multi_selector()
            .width(DefiniteLength::from(px(300.0)))
            .label("Columns")
            .options(options)
            .value(value)
            .placeholder("Select columns...")
            .on_change(Some(SyncCallbackProp::new(
                move |(next, _): (Vec<SharedString>, Option<MultiSelectorChange>)| {
                    value.set(next)
                },
            ))),
    )
}
