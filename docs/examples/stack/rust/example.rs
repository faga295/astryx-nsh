use astryx_nsh::{StackDirection, card, stack};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    view().p(px(24.0)).child(
        stack()
            .direction(StackDirection::Horizontal)
            .gap(2.)
            .child(card().padding(3.).children(Some("Item 1".into())))
            .child(card().padding(3.).children(Some("Item 2".into())))
            .child(card().padding(3.).children(Some("Item 3".into()))),
    )
}
