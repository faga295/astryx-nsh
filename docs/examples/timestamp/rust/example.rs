use astryx_nsh::{TextColor, TimestampValue, timestamp};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    view().p(px(24.)).child(
        timestamp()
            .value(TimestampValue::Iso("2026-03-25T12:00:00Z".into()))
            .color(Some(TextColor::Primary)),
    )
}
