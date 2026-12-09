use astryx_nsh::{BadgeVariant, badge};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    view()
        .p(px(24.))
        .child(badge().label("Badge").variant(BadgeVariant::Neutral))
}
