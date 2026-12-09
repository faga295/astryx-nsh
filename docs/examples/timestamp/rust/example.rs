use astryx_nsh::{TimestampValue, timestamp};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    view()
        .p(px(24.))
        .child(timestamp().value(TimestampValue::Iso("2026-02-19T17:00:00Z".into())))
}
