use astryx_nsh::{StatusDotVariant, status_dot};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    view()
        .gap(px(12.))
        .child(
            status_dot()
                .label("Online")
                .variant(StatusDotVariant::Success),
        )
        .child(
            status_dot()
                .label("Connecting")
                .variant(StatusDotVariant::Accent)
                .is_pulsing(true)
                .tooltip("Connecting"),
        )
}
