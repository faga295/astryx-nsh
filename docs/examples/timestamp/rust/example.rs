use astryx_nsh::{
    TimestampAbsoluteFormat, TimestampFormat, TimestampTooltipEntry, TimestampValue, timestamp,
};
use nsh_core::prelude::*;
pub fn scene() -> impl IntoElement {
    timestamp()
        .value(TimestampValue::Iso("2026-03-08T10:00:00Z".into()))
        .timezone_id(Some("America/Los_Angeles".into()))
        .format(TimestampFormat::Absolute(TimestampAbsoluteFormat::DateTime))
        .is_timezone_shown(true)
        .tooltip_entries(vec![TimestampTooltipEntry {
            timezone_id: Some("UTC".into()),
            format: Some(TimestampAbsoluteFormat::SystemDateTime),
            label: Some("UTC".into()),
            is_copyable: Some(true),
        }])
}
