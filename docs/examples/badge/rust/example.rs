use astryx_nsh::{BadgeVariant, badge};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    view()
        .gap(px(12.))
        .child(badge().variant(BadgeVariant::Success).label("Ready"))
        .child(badge().variant(BadgeVariant::Purple).label("Design"))
        .child(badge().label(3.0))
}
