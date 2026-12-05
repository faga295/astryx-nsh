use astryx_nsh::{ButtonElevation, CardVariant, card};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    view()
        .gap(px(12.))
        .child(
            card()
                .variant(CardVariant::Muted)
                .padding(3.)
                .children(Some("Daily summary".into())),
        )
        .child(
            card()
                .elevation(ButtonElevation::Low)
                .children(Some("Build complete".into())),
        )
}
