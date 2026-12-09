use astryx_nsh::{StatusDotVariant, status_dot};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    view().p(px(24.0)).child(
        status_dot()
            .label("Online")
            .variant(StatusDotVariant::Success),
    )
}
