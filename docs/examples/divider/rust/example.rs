use astryx_nsh::{DividerVariant, divider};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    view()
        .gap(px(12.))
        .child(divider().label(Some("Today".into())))
        .child(divider().variant(DividerVariant::Strong))
}
