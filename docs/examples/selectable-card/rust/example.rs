use astryx_nsh::selectable_card;
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let selected = signal(false);
    selectable_card()
        .label("Daily digest")
        .is_selected(selected)
        .on_change(move |next: &bool| selected.set(*next))
        .children(Some("Receive a daily digest".into()))
}
