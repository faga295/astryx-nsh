use super::TimestampAbsoluteFormat as F;
use chrono::{DateTime, NaiveDate, NaiveDateTime, TimeZone, Utc};
use chrono_tz::Tz;
use icu_calendar::cal::Gregorian;
use icu_datetime::{
    FixedCalendarDateTimeFormatter,
    fieldsets::{T, YMD, YMDE, zone},
};
use icu_experimental::relativetime::{
    RelativeTimeFormatter as Relative, RelativeTimeFormatterOptions, options::Numeric,
};
use icu_locale_core::Locale;

pub(super) fn parse_iso(value: &str, viewer: Tz) -> Option<DateTime<Utc>> {
    if let Ok(d) = DateTime::parse_from_rfc3339(value) {
        return Some(d.to_utc());
    }
    if let Ok(date) = value.parse::<NaiveDate>() {
        return Some(date.and_hms_opt(0, 0, 0)?.and_utc());
    }
    let local = value.parse::<NaiveDateTime>().ok()?;
    viewer
        .from_local_datetime(&local)
        .earliest()
        .map(|d| d.to_utc())
}

pub(crate) fn absolute(
    date: DateTime<Tz>,
    shape: F,
    locale: &Locale,
    zone_shown: bool,
    spoken: bool,
) -> String {
    macro_rules! format_date {
        ($fields:expr) => {{
            let input: icu_time::ZonedDateTime<
                Gregorian,
                icu_time::TimeZoneInfo<icu_time::zone::models::AtTime>,
            > = (&date).into();
            FixedCalendarDateTimeFormatter::<Gregorian, _>::try_new(locale.clone().into(), $fields)
                .map(|f| f.format(&input).to_string())
                .unwrap_or_default()
        }};
    }
    match shape {
        F::SystemDate => date.format("%Y-%m-%d").to_string(),
        F::SystemDateTime => date.format("%Y-%m-%d %H:%M:%S").to_string(),
        F::SystemTime => date.format("%H:%M:%S").to_string(),
        F::UnixSeconds => date.timestamp().to_string(),
        F::Date => format_date!(YMD::medium()),
        F::DateLong => format_date!(YMD::long()),
        F::DateWeekday => format_date!(YMDE::medium()),
        F::DateTime if zone_shown => {
            format_date!(YMD::medium().with_time_hm().with_zone(zone::SpecificShort))
        }
        F::DateTime => format_date!(YMD::medium().with_time_hm()),
        F::Time if zone_shown => format_date!(T::hm().with_zone(zone::SpecificShort)),
        F::Time => format_date!(T::hm()),
        F::Full if spoken => {
            format_date!(YMD::long().with_time_hms().with_zone(zone::SpecificLong))
        }
        F::Full => format_date!(YMD::long().with_time_hms().with_zone(zone::SpecificShort)),
    }
}

pub(super) fn relative(seconds: i64, narrow: bool, locale: &Locale) -> String {
    let magnitude = seconds.unsigned_abs();
    let now = magnitude < 10 || (seconds < 0 && magnitude <= 30);
    let (divisor, numeric) = match magnitude {
        0..60 => (1, if now { Numeric::Auto } else { Numeric::Always }),
        60..3600 => (60, Numeric::Always),
        3600..86400 => (3600, Numeric::Always),
        86400..2592000 => (
            86400,
            if !narrow && seconds / 86400 == 1 {
                Numeric::Auto
            } else {
                Numeric::Always
            },
        ),
        2592000..31536000 => (2592000, Numeric::Always),
        _ => (31536000, Numeric::Always),
    };
    let prefs = locale.clone().into();
    let options = RelativeTimeFormatterOptions::default().with_numeric(numeric);
    let formatter = match (divisor, narrow) {
        (1, false) => Relative::try_new_long_second(prefs, options),
        (1, true) => Relative::try_new_narrow_second(prefs, options),
        (60, false) => Relative::try_new_long_minute(prefs, options),
        (60, true) => Relative::try_new_narrow_minute(prefs, options),
        (3600, false) => Relative::try_new_long_hour(prefs, options),
        (3600, true) => Relative::try_new_narrow_hour(prefs, options),
        (86400, false) => Relative::try_new_long_day(prefs, options),
        (86400, true) => Relative::try_new_narrow_day(prefs, options),
        (2592000, false) => Relative::try_new_long_month(prefs, options),
        (2592000, true) => Relative::try_new_narrow_month(prefs, options),
        (_, false) => Relative::try_new_long_year(prefs, options),
        (_, true) => Relative::try_new_narrow_year(prefs, options),
    };
    let count = if now { 0 } else { -(seconds / divisor) };
    formatter
        .map(|f| f.format(count.into()).to_string())
        .unwrap_or_default()
}
