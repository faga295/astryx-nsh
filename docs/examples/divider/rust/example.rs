use astryx_nsh::{DividerVariant, NodeContent, divider, stack};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    view().p(px(24.0)).child(
        stack()
            .gap(4.0)
            .width(DefiniteLength::from(px(500.0)))
            .max_width(DefiniteLength::from(relative(1.0)))
            .child(divider().variant(DividerVariant::Subtle))
            .child(divider().variant(DividerVariant::Strong))
            .child(divider().label(Some(NodeContent::from("or")))),
    )
}
