use astryx_nsh::{SelectorItem, SyncCallbackProp, selector};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let value = signal(None::<SharedString>);

    view().p(px(24.0)).child(
        selector("Fruit")
            .width(Some(DefiniteLength::from(px(300.0))))
            .options(
                ["Apple", "Banana", "Orange", "Mango", "Pineapple"]
                    .into_iter()
                    .map(SelectorItem::from)
                    .collect::<Vec<_>>(),
            )
            .placeholder("Select a fruit...")
            .value(value)
            .on_change(Some(SyncCallbackProp::new(move |next| value.set(next)))),
    )
}
