use super::{
    dates,
    model::{self, PowerSearchConfig, PowerSearchFilter},
};
use crate::{
    SearchableItem, SelectorItem,
    components::{field::local, timestamp},
};
use icu_list::{
    ListFormatter,
    options::{ListFormatterOptions, ListLength},
};
use nsh_core::prelude::SharedString;
use serde_json::Value;
use unicode_segmentation::UnicodeSegmentation;

fn truncate(value: String, limit: usize) -> String {
    let mut characters = value.grapheme_indices(true);
    let Some((cut, _)) = characters.nth(limit) else {
        return value;
    };
    if characters.nth(2).is_none() {
        return value;
    }
    format!("{}...", &value[..cut])
}

fn count_text(count: usize, filters: bool) -> String {
    let noun = match (filters, count == 1) {
        (true, true) => local("filter", "个筛选条件"),
        (true, false) => local("filters", "个筛选条件"),
        (false, true) => local("item", "个项目"),
        (false, false) => local("items", "个项目"),
    };
    format!("{count} {noun}")
}

pub(super) fn parts(
    f: &PowerSearchFilter,
    config: &PowerSearchConfig,
    timezone: Option<&str>,
    max_length: u32,
    custom: Option<SharedString>,
) -> (SharedString, Option<SharedString>) {
    let Some(field) = config.fields.iter().find(|n| n.key == f.field) else {
        return (f.field.clone(), None);
    };
    let Some(op) = field.operator(Some(&f.operator)) else {
        return (field.label.clone(), None);
    };
    let operator_label = op.title();
    let label = if operator_label.is_empty() {
        field.label.to_string()
    } else {
        format!("{}: {}", field.label, operator_label)
    };
    let limit = (max_length as usize)
        .saturating_sub(field.label.encode_utf16().count() + operator_label.encode_utf16().count())
        .max(10);
    let value = value_text(f, &op.value, timezone, limit, custom).map(SharedString::from);
    (label.into(), value)
}

pub(super) fn token(
    index: usize,
    f: &PowerSearchFilter,
    config: &PowerSearchConfig,
    timezone: Option<&str>,
    max_length: u32,
    custom: Option<SharedString>,
) -> SearchableItem {
    let (label, value) = parts(f, config, timezone, max_length, custom);
    let full = match value {
        Some(value) => format!("{label} {value}"),
        None => label.to_string(),
    };
    SearchableItem {
        id: index.to_string().into(),
        label: full.into(),
        ..Default::default()
    }
}

pub(super) fn value_text(
    f: &PowerSearchFilter,
    kind: &super::PowerSearchOperatorValue,
    timezone: Option<&str>,
    limit: usize,
    custom: Option<SharedString>,
) -> Option<String> {
    let raw = f.value.0.get("value").unwrap_or(&Value::Null);
    let label_for_option = |key: &str| {
        kind.values
            .as_ref()
            .and_then(|options| options.iter().find(|o| o.value.as_ref() == key))
            .map_or_else(|| key.to_owned(), |o| o.title().to_string())
    };
    let value = match f.value.0.get("type").and_then(Value::as_str) {
        Some("enum") if kind.r#type.as_ref() == "enum" => {
            truncate(label_for_option(raw.as_str().unwrap_or_default()), limit)
        }
        Some("enum" | "string") => truncate(model::label(raw), limit),
        Some(list @ ("enum_list" | "string_list" | "entity_list")) => {
            let labels = raw
                .as_array()
                .into_iter()
                .flatten()
                .map(|v| {
                    if list == "enum_list" && kind.r#type.as_ref() == list {
                        label_for_option(v.as_str().unwrap_or_default())
                    } else {
                        model::label(v)
                    }
                })
                .collect::<Vec<_>>();
            match labels.len() {
                0 => return None,
                1 => truncate(labels.into_iter().next().unwrap(), limit),
                count
                    if (list == "enum_list" && kind.r#type.as_ref() != list)
                        || labels
                            .iter()
                            .map(|s| s.encode_utf16().count())
                            .sum::<usize>()
                            > limit =>
                {
                    count_text(count, false)
                }
                _ => {
                    let locale = nsh_core::element::locale()
                        .as_str()
                        .parse()
                        .unwrap_or(icu_locale_core::Locale::UNKNOWN);
                    ListFormatter::try_new_and(
                        locale.into(),
                        ListFormatterOptions::default().with_length(ListLength::Narrow),
                    )
                    .map(|fmt| fmt.format(labels.iter().map(String::as_str)).to_string())
                    .unwrap_or_else(|_| labels.join(", "))
                }
            }
        }
        Some("nested") => count_text(raw.as_array().map_or(0, Vec::len), true),
        Some("custom") if kind.r#type.as_ref() == "custom" => truncate(
            custom
                .map(|v| v.to_string())
                .unwrap_or_else(|| model::label(raw)),
            limit,
        ),
        Some("integer" | "float") => {
            let base = model::label(raw);
            match kind.units.as_ref() {
                Some(units) if !units.is_empty() => format!("{base} {units}"),
                _ => base,
            }
        }
        Some("custom" | "time" | "boolean") => model::label(raw),
        Some("date_range") => {
            let range = raw;
            let now = nsh_core::time::unix_ms() / 1000.;
            let zone = dates::zone(timezone, true);
            let language = nsh_core::element::locale()
                .as_str()
                .parse()
                .unwrap_or(icu_locale_core::Locale::UNKNOWN);
            let read = |which: &str| -> Option<String> {
                let part = range.get(which)?;
                let seconds = match part.get("type").and_then(Value::as_str)? {
                    "NOW" => now,
                    "ABSOLUTE" => part.get("unixSeconds")?.as_f64()?,
                    "RELATIVE" => {
                        let back = part.get("backValue")?.as_f64()?;
                        let unit = match part.get("unit").and_then(Value::as_str)? {
                            "second" => 1.,
                            "minute" => 60.,
                            "hour" => 3600.,
                            "day" => 86400.,
                            "week" => 604800.,
                            "month" => 2592000.,
                            "year" => 31536000.,
                            _ => return None,
                        };
                        now - back * unit
                    }
                    _ => return None,
                };
                chrono::DateTime::from_timestamp(seconds as i64, 0).map(|t| {
                    timestamp::format::absolute(
                        t.with_timezone(&zone),
                        crate::TimestampAbsoluteFormat::Date,
                        &language,
                        false,
                        false,
                    )
                })
            };
            match (read("start"), read("end")) {
                (Some(start), Some(end)) if start == end => truncate(start, limit),
                (Some(start), Some(end)) => truncate(format!("{start} – {end}"), limit),
                _ => local("date range", "日期范围").to_owned(),
            }
        }
        Some("date_relative") => {
            let key = raw.as_str().unwrap_or_default();
            truncate(
                (kind.r#type.as_ref() == "date_relative")
                    .then(|| dates::relative_options(kind))
                    .into_iter()
                    .flatten()
                    .find_map(|option| match option {
                        SelectorItem::Option(o) if o.value.as_ref() == key => {
                            Some(o.title().to_string())
                        }
                        _ => None,
                    })
                    .unwrap_or_else(|| key.to_owned()),
                limit,
            )
        }
        Some("date_absolute") => {
            let day_only =
                kind.r#type.as_ref() != "date_absolute" || kind.is_date_only != Some(false);
            let zone = dates::zone(timezone, day_only);
            let language = nsh_core::element::locale()
                .as_str()
                .parse()
                .unwrap_or(icu_locale_core::Locale::UNKNOWN);
            let shape = if day_only {
                crate::TimestampAbsoluteFormat::Date
            } else {
                crate::TimestampAbsoluteFormat::DateTime
            };
            truncate(
                f.value
                    .0
                    .get("unixSeconds")
                    .and_then(Value::as_i64)
                    .and_then(|t| chrono::DateTime::from_timestamp(t, 0))
                    .map(|t| {
                        timestamp::format::absolute(
                            t.with_timezone(&zone),
                            shape,
                            &language,
                            false,
                            false,
                        )
                    })
                    .unwrap_or_default(),
                limit,
            )
        }
        _ => return None,
    };
    Some(value)
}
