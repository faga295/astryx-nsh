use astryx_nsh::{StackCrossAlignment, StatusDotVariant, h_stack, status_dot};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    view().p(px(24.0)).child(
        h_stack()
            .gap(2.0)
            .v_align(Some(StackCrossAlignment::Center))
            .child(status_dot().variant(StatusDotVariant::Success).label("Positive"))
            .child(status_dot().variant(StatusDotVariant::Warning).label("Warning"))
            .child(status_dot().variant(StatusDotVariant::Error).label("Negative"))
            .child(status_dot().variant(StatusDotVariant::Accent).label("Info"))
            .child(status_dot().variant(StatusDotVariant::Neutral).label("Neutral")),
    )
}
