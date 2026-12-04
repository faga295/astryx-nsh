use super::PowerSearchOperatorValue;
use crate::{SelectorItem, SelectorOptionData};
use chrono::{DateTime, NaiveDate, TimeZone};
use chrono_tz::Tz;
use nsh_core::element::locale_settings;
use serde_json::{Value, json};

/// Day-only values default to UTC. Instants without an explicit zone use the viewer's zone.
pub(super) fn zone(requested: Option<&str>, day_only: bool) -> Tz {
    requested.and_then(|s| s.parse().ok()).unwrap_or_else(|| {
        if day_only {
            chrono_tz::UTC
        } else {
            locale_settings()
                .time_zone
                .as_str()
                .parse()
                .unwrap_or(chrono_tz::UTC)
        }
    })
}

pub(super) fn read_range_part(part: &Value, now: f64, tz: Tz) -> Option<String> {
    let seconds = match part.get("type")?.as_str()? {
        "ABSOLUTE" => part.get("unixSeconds")?.as_i64()?,
        "NOW" => now.floor() as i64,
        "RELATIVE" => {
            let unit = match part.get("unit")?.as_str()? {
                "second" => 1.,
                "minute" => 60.,
                "hour" => 3600.,
                "day" => 86400.,
                "week" => 604800.,
                "month" => 2592000.,
                "year" => 31536000.,
                _ => return None,
            };
            (now - part.get("backValue")?.as_f64()? * unit).floor() as i64
        }
        _ => return None,
    };
    Some(
        DateTime::from_timestamp(seconds, 0)?
            .with_timezone(&tz)
            .format("%Y-%m-%d")
            .to_string(),
    )
}

pub(super) fn range_value(start: &str, end: &str, tz: Tz) -> Option<Value> {
    let midnight = |s: &str| {
        tz.from_local_datetime(&s.trim().parse::<NaiveDate>().ok()?.and_hms_opt(0, 0, 0)?)
            .earliest()
            .map(|t| t.timestamp())
    };
    let start = midnight(start)?;
    let end = midnight(end)?;
    (start <= end).then(|| {
        json!({"type":"date_range","value":{
            "start":{"type":"ABSOLUTE","unixSeconds":start},
            "end":{"type":"ABSOLUTE","unixSeconds":end}
        }})
    })
}

pub(super) fn relative_options(kind: &PowerSearchOperatorValue) -> Vec<SelectorItem> {
    let zh = nsh_core::element::locale().language() == "zh";
    let mut options = vec![];
    for (unit, chinese, amounts) in [
        ("day", "天", &[1, 3, 7, 14, 30][..]),
        ("week", "周", &[1, 2, 4][..]),
        ("month", "个月", &[1, 3, 6, 12][..]),
    ] {
        for &n in amounts {
            for (past, allowed) in [
                (true, kind.is_past_allowed),
                (false, kind.is_future_allowed),
            ] {
                if allowed == Some(false) {
                    continue;
                }
                let suffix = if past { "ago" } else { "from_now" };
                let value = format!("{n}{}_{suffix}", &unit[..1]);
                let label = if zh {
                    format!("{n}{chinese}{}", if past { "前" } else { "后" })
                } else {
                    format!(
                        "{n} {unit}{} {}",
                        if n == 1 { "" } else { "s" },
                        if past { "ago" } else { "from now" }
                    )
                };
                options.push(SelectorItem::Option(SelectorOptionData {
                    value: value.into(),
                    label: Some(label.into()),
                    ..Default::default()
                }));
            }
        }
    }
    options
}
