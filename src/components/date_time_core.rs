//! Shared date, calendar grid, time, and datetime domain logic.
use super::field::local;
use crate::SyncCallbackProp;
use chrono::{DateTime, Datelike, Duration, NaiveDate, NaiveDateTime, NaiveTime, Timelike, Weekday};
use chrono_tz::Tz;
use icu_calendar::cal::{Buddhist, Gregorian, Japanese, Roc};
use icu_datetime::{
    FixedCalendarDateTimeFormatter,
    fieldsets::{E, MD, YM, YMD, YMDE},
    input::Date as IcuDate,
};
use icu_locale_core::Locale;
use nsh_core::{
    element::{JsHost, JsIn, JsKind, JsOwned, JsValue, PropError, TsTypes, locale_settings},
    prelude::*,
};

fn is_zh_locale() -> bool {
    let active = super::i18n::current_locale();
    active
        .split(['-', '_'])
        .next()
        .is_some_and(|p| p.eq_ignore_ascii_case("zh"))
}

fn active_locale() -> Locale {
    super::i18n::current_locale()
        .replace('_', "-")
        .parse::<Locale>()
        .unwrap_or(Locale::UNKNOWN)
}

fn active_calendar() -> String {
    super::i18n::current_calendar().to_ascii_lowercase()
}

macro_rules! format_icu_date {
    ($ty:ty, $cal:expr, $date:expr, $locale:expr, $format:expr) => {{
        let date: NaiveDate = $date;
        let locale: &Locale = $locale;
        let iso = IcuDate::try_new_iso(date.year(), date.month() as u8, date.day() as u8).ok()?;
        let d = iso.to_calendar($cal);
        let value = match $format {
            DateInputFormat::Date | DateInputFormat::SystemDate => {
                FixedCalendarDateTimeFormatter::<$ty, _>::try_new(locale.clone().into(), YMD::medium())
                    .ok()?
                    .format(&d)
                    .to_string()
            }
            DateInputFormat::DateLong => {
                FixedCalendarDateTimeFormatter::<$ty, _>::try_new(locale.clone().into(), YMD::long())
                    .ok()?
                    .format(&d)
                    .to_string()
            }
            DateInputFormat::DateWeekday => {
                FixedCalendarDateTimeFormatter::<$ty, _>::try_new(locale.clone().into(), YMDE::medium())
                    .ok()?
                    .format(&d)
                    .to_string()
            }
        };
        (!value.is_empty()).then_some(value)
    }};
}

macro_rules! format_icu_date_field {
    ($ty:ty, $cal:expr, $date:expr, $locale:expr, $fieldset:expr) => {{
        let date: NaiveDate = $date;
        let locale: &Locale = $locale;
        let iso = IcuDate::try_new_iso(date.year(), date.month() as u8, date.day() as u8).ok()?;
        let d = iso.to_calendar($cal);
        let value = FixedCalendarDateTimeFormatter::<$ty, _>::try_new(locale.clone().into(), $fieldset)
            .ok()?
            .format(&d)
            .to_string();
        (!value.is_empty()).then_some(value)
    }};
}

fn format_calendar_range_date(date: NaiveDate, with_year: bool) -> Option<String> {
    let locale = active_locale();
    let calendar = active_calendar();
    macro_rules! month_day {
        ($ty:ty, $cal:expr) => {
            if with_year {
                format_icu_date_field!($ty, $cal, date, &locale, YMD::medium())
            } else {
                format_icu_date_field!($ty, $cal, date, &locale, MD::medium())
            }
        };
    }
    match calendar.as_str() {
        "buddhist" => month_day!(Buddhist, Buddhist),
        "roc" => month_day!(Roc, Roc),
        "japanese" => month_day!(Japanese, Japanese::new()),
        _ => month_day!(Gregorian, Gregorian),
    }
}

fn format_calendar_date(date: NaiveDate, format: DateInputFormat) -> Option<String> {
    let locale = active_locale();
    let calendar = active_calendar();
    match calendar.as_str() {
        "buddhist" => format_icu_date!(Buddhist, Buddhist, date, &locale, format),
        "roc" => format_icu_date!(Roc, Roc, date, &locale, format),
        "japanese" => format_icu_date!(Japanese, Japanese::new(), date, &locale, format),
        _ => format_icu_date!(Gregorian, Gregorian, date, &locale, format),
    }
}

/// Controlled vs uncontrolled prop wrapper. Preserves `T | null` in TypeScript
/// while distinguishing omitted/`undefined` (`Uncontrolled`) from explicit `null` (`Controlled(None)`).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum ControlledValue<T> {
    #[default]
    Uncontrolled,
    Controlled(Option<T>),
}

impl<T> ControlledValue<T> {
    pub fn is_controlled(&self) -> bool {
        matches!(self, Self::Controlled(_))
    }

    pub fn into_option(self) -> Option<T> {
        match self {
            Self::Controlled(v) => v,
            Self::Uncontrolled => None,
        }
    }
}

impl<T> From<Option<T>> for ControlledValue<T> {
    fn from(value: Option<T>) -> Self {
        Self::Controlled(value)
    }
}

impl From<SharedString> for ControlledValue<SharedString> {
    fn from(value: SharedString) -> Self {
        Self::Controlled(Some(value))
    }
}

impl From<&str> for ControlledValue<SharedString> {
    fn from(value: &str) -> Self {
        Self::Controlled(Some(value.to_owned().into()))
    }
}

impl From<String> for ControlledValue<SharedString> {
    fn from(value: String) -> Self {
        Self::Controlled(Some(value.into()))
    }
}

impl From<DateRange> for ControlledValue<DateRange> {
    fn from(value: DateRange) -> Self {
        Self::Controlled(Some(value))
    }
}

impl<T: JsValue> JsValue for ControlledValue<T> {
    fn ts_type(types: &mut TsTypes) -> String {
        format!("{} | null", T::ts_type(types))
    }

    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        match value.kind() {
            JsKind::Undefined => Ok(Self::Uncontrolled),
            JsKind::Null => Ok(Self::Controlled(None)),
            _ => T::from_js(value).map(|v| Self::Controlled(Some(v))),
        }
    }

    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        match self {
            Self::Uncontrolled => Ok(JsOwned::new(host, host.undefined())),
            Self::Controlled(None) => Ok(JsOwned::new(host, host.null())),
            Self::Controlled(Some(v)) => v.to_js(host),
        }
    }
}

/// Calendar date marshaled to JavaScript as a local-midnight native `Date` for
/// `dateConstraints` callbacks (matching upstream `plainDateToDate` across all timezones/DST).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ConstraintDate {
    pub date: NaiveDate,
}

impl ConstraintDate {
    pub fn from_naive(date: NaiveDate) -> Self {
        Self { date }
    }
}

impl JsValue for ConstraintDate {
    fn ts_type(_: &mut TsTypes) -> String {
        "Date".into()
    }

    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        if value.host().date(value.raw()).is_none() {
            return Err(value.expected("a Date"));
        }
        let year = super::js_method::invoke(value, "getFullYear", vec![])?
            .get()
            .as_number()
            .ok_or_else(|| value.expected("a valid Date"))? as i32;
        let month = super::js_method::invoke(value, "getMonth", vec![])?
            .get()
            .as_number()
            .ok_or_else(|| value.expected("a valid Date"))? as u32
            + 1;
        let day = super::js_method::invoke(value, "getDate", vec![])?
            .get()
            .as_number()
            .ok_or_else(|| value.expected("a valid Date"))? as u32;
        let date = NaiveDate::from_ymd_opt(year, month, day)
            .ok_or_else(|| value.expected("a valid Date"))?;
        Ok(Self { date })
    }

    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        let js_date = JsOwned::new(host, host.new_date(0.0)?);
        let zero_args = |h: &'a dyn JsHost| -> Result<Vec<JsOwned<'a>>, PropError> {
            Ok(vec![
                0.0_f64.to_js(h)?,
                0.0_f64.to_js(h)?,
                0.0_f64.to_js(h)?,
                0.0_f64.to_js(h)?,
            ])
        };
        super::js_method::invoke(js_date.get(), "setHours", zero_args(host)?)?;
        let year = (self.date.year() as f64).to_js(host)?;
        let month = (self.date.month0() as f64).to_js(host)?;
        let day = (self.date.day() as f64).to_js(host)?;
        super::js_method::invoke(js_date.get(), "setFullYear", vec![year, month, day])?;
        super::js_method::invoke(js_date.get(), "setHours", zero_args(host)?)?;
        Ok(js_date)
    }
}

/// Single-owner controlled/uncontrolled value helper shared across Calendar and Date/Time inputs.
pub(crate) struct ControlledState<T: Clone + PartialEq + 'static> {
    prop: Prop<ControlledValue<T>>,
    internal: Signal<Option<T>>,
    was_controlled: Signal<bool>,
}

impl<T: Clone + PartialEq + 'static> Clone for ControlledState<T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T: Clone + PartialEq + 'static> Copy for ControlledState<T> {}

impl<T: Clone + PartialEq + 'static> ControlledState<T> {
    pub fn new(
        prop: Prop<ControlledValue<T>>,
        default_value: Prop<Option<T>>,
        on_external_change: impl Fn() + Copy + 'static,
    ) -> Self {
        let internal = signal(default_value.get_untracked());
        let was_controlled = signal(prop.get_untracked().is_controlled());
        let init = stored(false);
        effect(move || {
            let next = prop.get();
            let is_first = !init.replace(true);
            match next {
                ControlledValue::Controlled(_) => {
                    if !was_controlled.get_untracked() {
                        was_controlled.set(true);
                    }
                    if internal.get_untracked().is_some() {
                        internal.set(None);
                    }
                }
                ControlledValue::Uncontrolled => {
                    if was_controlled.get_untracked() && internal.get_untracked().is_some() {
                        internal.set(None);
                    }
                }
            }
            if !is_first {
                on_external_change();
            }
        });
        Self {
            prop,
            internal,
            was_controlled,
        }
    }

    pub fn get(&self) -> Option<T> {
        match self.prop.get() {
            ControlledValue::Controlled(v) => v,
            ControlledValue::Uncontrolled => {
                if self.was_controlled.get() {
                    None
                } else {
                    self.internal.get()
                }
            }
        }
    }

    pub fn is_controlled_untracked(&self) -> bool {
        self.prop.get_untracked().is_controlled() || self.was_controlled.get_untracked()
    }

    pub fn commit_internal(&self, next: Option<T>) {
        if !self.is_controlled_untracked() {
            self.internal.set(next);
        }
    }
}

/// Custom date constraint predicate. Returning `false` disables the date.
pub type DateConstraint = SyncCallbackProp<ConstraintDate, bool>;

/// Evaluates all `dateConstraints` predicates for `date`. Returns `false` if any predicate
/// rejects the date.
pub(crate) async fn date_passes_constraints(constraints: &[DateConstraint], date: NaiveDate) -> bool {
    let arg = ConstraintDate::from_naive(date);
    for constraint in constraints {
        if let Ok(false) = constraint.call(arg).await {
            return false;
        }
    }
    true
}

#[derive(Clone, Debug, Default, PartialEq, Eq, JsObject)]
pub struct DateRange {
    pub start: SharedString,
    pub end: SharedString,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DayOfWeek(pub u8);

impl DayOfWeek {
    pub const SUNDAY: Self = Self(0);
    pub const MONDAY: Self = Self(1);

    pub fn index(self) -> u8 {
        self.0 % 7
    }
}

impl JsValue for DayOfWeek {
    fn ts_type(types: &mut TsTypes) -> String {
        types.declare("DayOfWeek", |_| {
            "export type DayOfWeek = 0 | 1 | 2 | 3 | 4 | 5 | 6 | 'sun' | 'mon' | 'tue' | 'wed' | 'thu' | 'fri' | 'sat';".into()
        })
    }

    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        if let Some(n) = value.as_number() {
            if n.is_finite() && n.fract() == 0.0 && (0.0..=6.0).contains(&n) {
                return Ok(Self(n as u8));
            }
            return Err(value.expected("a day of week (0-6 or 'sun'-'sat')"));
        }
        if let Some(s) = value.as_string() {
            let day = match s.trim().to_ascii_lowercase().as_str() {
                "sun" | "sunday" => 0,
                "mon" | "monday" => 1,
                "tue" | "tuesday" => 2,
                "wed" | "wednesday" => 3,
                "thu" | "thursday" => 4,
                "fri" | "friday" => 5,
                "sat" | "saturday" => 6,
                _ => return Err(value.expected("a day of week (0-6 or 'sun'-'sat')")),
            };
            return Ok(Self(day));
        }
        Err(value.expected("a day of week (0-6 or 'sun'-'sat')"))
    }

    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        (self.index() as f64).to_js(host)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
pub enum DateInputFormat {
    Date,
    #[default]
    #[prop(rename = "date_long")]
    DateLong,
    #[prop(rename = "date_weekday")]
    DateWeekday,
    #[prop(rename = "system_date")]
    SystemDate,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
pub enum TimeHourFormat {
    #[default]
    #[prop(rename = "12h")]
    H12,
    #[prop(rename = "24h")]
    H24,
}

/// Resolve a field's hour format: an explicit choice wins, otherwise the
/// active locale's hour cycle (matching upstream `resolveHourFormat`).
pub(crate) fn resolve_hour_format(
    locale: &str,
    explicit: Option<TimeHourFormat>,
) -> TimeHourFormat {
    if let Some(format) = explicit {
        return format;
    }
    let lower = locale.trim().to_ascii_lowercase().replace('_', "-");
    if lower.contains("-u-hc-h23") || lower.contains("-u-hc-h24") {
        return TimeHourFormat::H24;
    }
    if lower.contains("-u-hc-h11") || lower.contains("-u-hc-h12") {
        return TimeHourFormat::H12;
    }
    let mut parts = lower.split('-');
    let language = parts.next().unwrap_or("en");
    let region = parts.next().unwrap_or("");
    match language {
        "en" => match region {
            "gb" | "ie" | "za" | "sg" | "my" | "hk" | "in" => TimeHourFormat::H24,
            _ => TimeHourFormat::H12,
        },
        "ko" | "ar" => TimeHourFormat::H12,
        _ => TimeHourFormat::H24,
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, JsObject)]
pub struct DateInputEntryError {
    pub kind: SharedString,
    pub text: SharedString,
    pub date: Option<SharedString>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, JsObject)]
pub struct TimeInputEntryError {
    pub kind: SharedString,
    pub text: SharedString,
    pub value: Option<SharedString>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CalendarCell {
    pub date: NaiveDate,
    pub in_month: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CalendarWeek {
    pub iso_week: u32,
    pub days: [CalendarCell; 7],
}

pub fn today_date() -> NaiveDate {
    let ms = nsh_core::time::unix_ms() as i64;
    let instant = DateTime::from_timestamp_millis(ms)
        .unwrap_or_else(|| DateTime::from_timestamp(0, 0).unwrap());
    let tz: Tz = locale_settings()
        .time_zone
        .as_str()
        .parse()
        .unwrap_or(chrono_tz::UTC);
    instant.with_timezone(&tz).date_naive()
}

pub fn parse_iso_date(input: &str) -> Option<NaiveDate> {
    let trimmed = input.trim();
    let bytes = trimmed.as_bytes();
    if bytes.len() != 10
        || bytes[4] != b'-'
        || bytes[7] != b'-'
        || !bytes[..4].iter().all(u8::is_ascii_digit)
        || !bytes[5..7].iter().all(u8::is_ascii_digit)
        || !bytes[8..10].iter().all(u8::is_ascii_digit)
    {
        return None;
    }
    let year = trimmed[..4].parse::<i32>().ok()?;
    let month = trimmed[5..7].parse::<u32>().ok()?;
    let day = trimmed[8..10].parse::<u32>().ok()?;
    if year < 1 {
        return None;
    }
    NaiveDate::from_ymd_opt(year, month, day)
}

pub(crate) fn parse_iso_range(range: &DateRange) -> Option<(NaiveDate, NaiveDate)> {
    Some((parse_iso_date(&range.start)?, parse_iso_date(&range.end)?))
}

pub fn format_iso_date(date: NaiveDate) -> SharedString {
    date.format("%Y-%m-%d").to_string().into()
}

fn take_ascii_digits(s: &str, min: usize, max: usize) -> Option<(&str, &str)> {
    let count = s
        .bytes()
        .take(max)
        .take_while(u8::is_ascii_digit)
        .count();
    if count < min {
        return None;
    }
    Some((&s[..count], &s[count..]))
}

fn take_two_digits_max(s: &str, max_val: u32) -> Option<&str> {
    let bytes = s.as_bytes();
    if bytes.len() < 2 || !bytes[0].is_ascii_digit() || !bytes[1].is_ascii_digit() {
        return None;
    }
    let val = (bytes[0] - b'0') as u32 * 10 + (bytes[1] - b'0') as u32;
    if val > max_val {
        return None;
    }
    Some(&s[2..])
}

fn parse_utc_zone_prefix(s: &str) -> Option<&str> {
    let head = s.get(..3)?;
    if !head.eq_ignore_ascii_case("utc") && !head.eq_ignore_ascii_case("gmt") {
        return None;
    }
    let rest = &s[3..];
    let Some(after_sign) = rest
        .strip_prefix('+')
        .or_else(|| rest.strip_prefix('-'))
        .or_else(|| rest.strip_prefix('\u{2212}'))
    else {
        return Some(rest);
    };
    let (_, after_h) = take_ascii_digits(after_sign, 1, 2)?;
    if let Some(after_colon) = after_h.strip_prefix(':') {
        return take_two_digits_max(after_colon, 59);
    }
    if after_h
        .as_bytes()
        .first()
        .is_some_and(u8::is_ascii_digit)
    {
        return take_two_digits_max(after_h, 59);
    }
    Some(after_h)
}

fn parse_numeric_offset_prefix(s: &str) -> Option<&str> {
    let after_sign = s
        .strip_prefix('+')
        .or_else(|| s.strip_prefix('-'))
        .or_else(|| s.strip_prefix('\u{2212}'))?;
    let bytes = after_sign.as_bytes();
    if bytes.len() < 2
        || !matches!(bytes[0], b'0' | b'1')
        || !bytes[1].is_ascii_digit()
    {
        return None;
    }
    let after_h = &after_sign[2..];
    if let Some(after_colon) = after_h.strip_prefix(':') {
        return take_two_digits_max(after_colon, 59);
    }
    if after_h
        .as_bytes()
        .first()
        .is_some_and(u8::is_ascii_digit)
    {
        return take_two_digits_max(after_h, 59);
    }
    Some(after_h)
}

fn parse_us_tz_prefix(s: &str) -> Option<&str> {
    let head = s.get(..3)?;
    let bytes = head.as_bytes();
    let first = bytes[0].to_ascii_uppercase();
    let second = bytes[1].to_ascii_uppercase();
    let third = bytes[2].to_ascii_uppercase();
    if matches!(first, b'E' | b'C' | b'M' | b'P') && matches!(second, b'S' | b'D') && third == b'T'
    {
        return Some(&s[3..]);
    }
    None
}

fn matches_trailing_time(tail: &str) -> bool {
    let mut rest = if let Some(after_t) = tail.strip_prefix('T').or_else(|| tail.strip_prefix('t')) {
        after_t
    } else {
        let trimmed_ws = tail.trim_start();
        let after_sep = if let Some(after_comma) = trimmed_ws.strip_prefix(',') {
            after_comma.trim_start()
        } else if trimmed_ws.len() < tail.len() {
            trimmed_ws
        } else {
            return false;
        };
        if let Some(head) = after_sep.get(..2)
            && head.eq_ignore_ascii_case("at")
        {
            let after_at = &after_sep[2..];
            let after_at_ws = after_at.trim_start();
            if after_at_ws.len() < after_at.len() {
                after_at_ws
            } else {
                after_sep
            }
        } else {
            after_sep
        }
    };

    if let Some(after_zone) = parse_utc_zone_prefix(rest) {
        rest = after_zone.trim_start();
    }

    let Some((hour_str, after_hour)) = take_ascii_digits(rest, 1, 2) else {
        return false;
    };
    let Ok(hour) = hour_str.parse::<u32>() else {
        return false;
    };
    if hour > 23 {
        return false;
    }
    let Some(after_colon) = after_hour.strip_prefix(':') else {
        return false;
    };
    let Some(after_min) = take_two_digits_max(after_colon, 59) else {
        return false;
    };
    rest = after_min;

    if let Some(after_sec_colon) = rest.strip_prefix(':') {
        let Some(after_sec) = take_two_digits_max(after_sec_colon, 59) else {
            return false;
        };
        rest = after_sec;
        if let Some(after_dot) = rest.strip_prefix('.') {
            let Some((_, after_frac)) = take_ascii_digits(after_dot, 1, usize::MAX) else {
                return false;
            };
            rest = after_frac;
        }
    }

    let after_ampm_ws = rest.trim_start();
    if let Some(head) = after_ampm_ws.get(..2)
        && (head.eq_ignore_ascii_case("am") || head.eq_ignore_ascii_case("pm"))
    {
        rest = &after_ampm_ws[2..];
    }

    let after_tz_ws = rest.trim_start();
    if let Some(after_tz) = parse_utc_zone_prefix(after_tz_ws)
        .or_else(|| after_tz_ws.strip_prefix(['Z', 'z']))
        .or_else(|| parse_numeric_offset_prefix(after_tz_ws))
        .or_else(|| parse_us_tz_prefix(after_tz_ws))
    {
        rest = after_tz;
    }

    let after_paren_ws = rest.trim_start();
    if let Some(inside) = after_paren_ws.strip_prefix('(') {
        let Some((_, after_close)) = inside.split_once(')') else {
            return false;
        };
        rest = after_close;
    }

    rest.trim_start().is_empty()
}

/// Strips a trailing ASCII time (and optional timezone / parenthetical zone)
/// only when immediately preceded by an ASCII digit, keeping the written date.
fn strip_trailing_time(input: &str) -> &str {
    let trimmed = input.trim();
    for (idx, ch) in trimmed.char_indices() {
        if !ch.is_ascii_digit() {
            continue;
        }
        let digit_end = idx + 1;
        if matches_trailing_time(&trimmed[digit_end..]) {
            return &trimmed[..digit_end];
        }
        if trimmed[digit_end..].starts_with('.')
            && matches_trailing_time(&trimmed[digit_end + 1..])
        {
            return &trimmed[..digit_end];
        }
    }
    trimmed
}

pub fn parse_flexible_date(input: &str) -> Option<NaiveDate> {
    let trimmed = input.trim();
    if trimmed.is_empty() || trimmed.starts_with(['+', '-']) {
        return None;
    }
    let date_part = strip_trailing_time(trimmed);
    if let Some(d) = parse_iso_date(date_part) {
        return Some(d);
    }
    let normalized = date_part.replace(['年', '月'], "-").replace('日', "");
    for fmt in [
        "%Y-%m-%d",
        "%Y/%m/%d",
        "%Y.%m.%d",
        "%m/%d/%Y",
        "%m-%d-%Y",
        "%B %d, %Y",
        "%b %d, %Y",
        "%a, %b %d, %Y",
        "%d %b %Y",
        "%d %B %Y",
    ] {
        if let Ok(d) = NaiveDate::parse_from_str(&normalized, fmt)
            && d.year() >= 1
        {
            return Some(d);
        }
    }
    None
}

pub(crate) fn is_complete_date_text(input: &str) -> bool {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return false;
    }
    // Text with a trailing time commits on Enter or blur only.
    if strip_trailing_time(trimmed) != trimmed {
        return false;
    }
    // ISO / slash / dot YMD: require 4-digit year and 2-digit day so "2026-04-1" does not flash mid-typing.
    for sep in ['-', '/', '.'] {
        let parts: Vec<&str> = trimmed.split(sep).collect();
        if parts.len() == 3 && parts.iter().all(|p| !p.is_empty() && p.chars().all(|c| c.is_ascii_digit())) {
            if parts[0].len() == 4 && parts[1].len() <= 2 && parts[2].len() == 2 {
                return true;
            }
            if parts[0].len() <= 2 && parts[1].len() <= 2 && parts[2].len() == 4 {
                return true;
            }
            return false;
        }
    }
    // CJK format "YYYY年M月D日": complete when ending with 日 and 4-digit year.
    if trimmed.ends_with('日') && trimmed.contains('年') && trimmed.contains('月') {
        let year_part = trimmed.split('年').next().unwrap_or_default();
        return year_part.len() == 4 && year_part.chars().all(|c| c.is_ascii_digit());
    }
    // Named-month text ("Apr 15, 2026", "15 Apr 2026"): require a 4-digit year token.
    trimmed
        .split(|c: char| !c.is_ascii_alphanumeric())
        .any(|tok| tok.len() == 4 && tok.chars().all(|c| c.is_ascii_digit()))
}

pub fn format_date_display(date: NaiveDate, format: DateInputFormat) -> SharedString {
    if format == DateInputFormat::SystemDate {
        return format_iso_date(date);
    }
    if let Some(value) = format_calendar_date(date, format) {
        return value.into();
    }
    let is_zh = is_zh_locale();
    if is_zh {
        let wd = zh_weekday_short(date.weekday());
        return match format {
            DateInputFormat::Date | DateInputFormat::DateLong => {
                format!("{}年{}月{}日", date.year(), date.month(), date.day()).into()
            }
            DateInputFormat::DateWeekday => {
                format!("{}年{}月{}日 {wd}", date.year(), date.month(), date.day()).into()
            }
            DateInputFormat::SystemDate => format_iso_date(date),
        };
    }
    match format {
        DateInputFormat::Date => format!(
            "{} {}, {}",
            en_month_short(date.month()),
            date.day(),
            date.year()
        )
        .into(),
        DateInputFormat::DateLong => format!(
            "{} {}, {}",
            en_month_long(date.month()),
            date.day(),
            date.year()
        )
        .into(),
        DateInputFormat::DateWeekday => format!(
            "{}, {} {}, {}",
            en_weekday_short(date.weekday()),
            en_month_short(date.month()),
            date.day(),
            date.year()
        )
        .into(),
        DateInputFormat::SystemDate => format_iso_date(date),
    }
}

pub fn format_range_display(range: &DateRange, today: NaiveDate) -> SharedString {
    let Some((start, end)) = parse_iso_range(range) else {
        return SharedString::default();
    };
    let same_this_year = start.year() == end.year() && start.year() == today.year();
    let format_part = |date: NaiveDate| -> String {
        if let Some(value) = format_calendar_range_date(date, !same_this_year) {
            return value;
        }
        if is_zh_locale() {
            if same_this_year {
                format!("{}月{}日", date.month(), date.day())
            } else {
                format!("{}年{}月{}日", date.year(), date.month(), date.day())
            }
        } else if same_this_year {
            format!("{} {}", en_month_short(date.month()), date.day())
        } else {
            format!("{} {}, {}", en_month_short(date.month()), date.day(), date.year())
        }
    };
    let start_text = format_part(start);
    let end_text = format_part(end);
    super::i18n::translate_key_with(
        "@astryx.dateRangeInput.rangeValue",
        "{start} – {end}",
        "{start} – {end}",
        &[("start", &start_text), ("end", &end_text)],
    )
}

pub fn is_same_day(a: &str, b: &str) -> bool {
    match (parse_iso_date(a), parse_iso_date(b)) {
        (Some(da), Some(db)) => da == db,
        _ => false,
    }
}

pub fn is_date_in_range(date: &str, start: &str, end: &str) -> bool {
    let (Some(d), Some(s), Some(e)) = (
        parse_iso_date(date),
        parse_iso_date(start),
        parse_iso_date(end),
    ) else {
        return false;
    };
    let (lo, hi) = if s <= e { (s, e) } else { (e, s) };
    d >= lo && d <= hi
}

pub fn get_week_number(date: &str) -> u32 {
    parse_iso_date(date)
        .map(|d| d.iso_week().week())
        .unwrap_or(0)
}

pub fn clamp_date(date: NaiveDate, min: Option<NaiveDate>, max: Option<NaiveDate>) -> NaiveDate {
    let mut out = date;
    if let Some(lo) = min
        && out < lo
    {
        out = lo;
    }
    if let Some(hi) = max
        && out > hi
    {
        out = hi;
    }
    out
}

pub fn days_in_month(year: i32, month: u32) -> u32 {
    let (ny, nm) = if month == 12 {
        (year + 1, 1)
    } else {
        (year, month + 1)
    };
    NaiveDate::from_ymd_opt(ny, nm, 1)
        .and_then(|d| d.pred_opt())
        .map(|d| d.day())
        .unwrap_or(30)
}

pub fn add_months(year: i32, month: u32, delta: i32) -> (i32, u32) {
    let total = year * 12 + (month as i32 - 1) + delta;
    let ny = total.div_euclid(12);
    let nm = (total.rem_euclid(12) + 1) as u32;
    (ny, nm)
}

pub fn shift_months(date: NaiveDate, delta: i32) -> NaiveDate {
    let (ny, nm) = add_months(date.year(), date.month(), delta);
    let day = date.day().min(days_in_month(ny, nm));
    NaiveDate::from_ymd_opt(ny, nm, day).unwrap_or(date)
}

pub fn build_month_weeks(
    year: i32,
    month: u32,
    week_starts_on: u8,
    variable_rows: bool,
) -> Vec<CalendarWeek> {
    let first = NaiveDate::from_ymd_opt(year, month, 1)
        .unwrap_or_else(|| NaiveDate::from_ymd_opt(2026, 1, 1).unwrap());
    let first_dow = first.weekday().num_days_from_sunday() as u8;
    let start_offset = ((first_dow as i32 - (week_starts_on % 7) as i32).rem_euclid(7)) as i64;
    let grid_start = first - Duration::days(start_offset);
    let month_days = days_in_month(year, month) as usize;
    let row_count = if variable_rows {
        (start_offset as usize + month_days).div_ceil(7)
    } else {
        6
    };

    let mut weeks = Vec::with_capacity(row_count);
    for row in 0..row_count {
        let mut days = [CalendarCell {
            date: grid_start,
            in_month: false,
        }; 7];
        for col in 0..7 {
            let offset = (row * 7 + col) as i64;
            let date = grid_start + Duration::days(offset);
            days[col] = CalendarCell {
                date,
                in_month: date.year() == year && date.month() == month,
            };
        }
        // ISO 8601 week number belongs to the Thursday of the row, approximated cleanly by day[3].
        let iso_week = days[3].date.iso_week().week();
        weeks.push(CalendarWeek { iso_week, days });
    }
    weeks
}

pub fn month_title(year: i32, month: u32) -> SharedString {
    let locale = active_locale();
    let calendar = active_calendar();
    let date = NaiveDate::from_ymd_opt(year, month, 1)
        .unwrap_or_else(|| NaiveDate::from_ymd_opt(2026, 1, 1).unwrap());
    let formatted = IcuDate::try_new_iso(date.year(), date.month() as u8, date.day() as u8)
        .ok()
        .and_then(|iso| match calendar.as_str() {
            "buddhist" => FixedCalendarDateTimeFormatter::<Buddhist, _>::try_new(
                locale.clone().into(),
                YM::long(),
            )
            .ok()
            .map(|f| f.format(&iso.to_calendar(Buddhist)).to_string()),
            "roc" => FixedCalendarDateTimeFormatter::<Roc, _>::try_new(
                locale.clone().into(),
                YM::long(),
            )
            .ok()
            .map(|f| f.format(&iso.to_calendar(Roc)).to_string()),
            "japanese" => FixedCalendarDateTimeFormatter::<Japanese, _>::try_new(
                locale.clone().into(),
                YM::long(),
            )
            .ok()
            .map(|f| f.format(&iso.to_calendar(Japanese::new())).to_string()),
            _ => FixedCalendarDateTimeFormatter::<Gregorian, _>::try_new(
                locale.clone().into(),
                YM::long(),
            )
            .ok()
            .map(|f| f.format(&iso.to_calendar(Gregorian)).to_string()),
        })
        .filter(|v| !v.is_empty());
    if let Some(value) = formatted {
        return value.into();
    }
    if is_zh_locale() {
        format!("{year}年{month}月").into()
    } else {
        format!("{} {year}", en_month_long(month)).into()
    }
}

pub fn weekday_headers(week_starts_on: u8) -> [(SharedString, SharedString); 7] {
    const EN_SHORT: [&str; 7] = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];
    const EN_LONG: [&str; 7] = [
        "Sunday",
        "Monday",
        "Tuesday",
        "Wednesday",
        "Thursday",
        "Friday",
        "Saturday",
    ];
    const ZH_SHORT: [&str; 7] = ["日", "一", "二", "三", "四", "五", "六"];
    const ZH_LONG: [&str; 7] = [
        "星期日",
        "星期一",
        "星期二",
        "星期三",
        "星期四",
        "星期五",
        "星期六",
    ];
    let is_zh = is_zh_locale();
    let locale = active_locale();
    let short = FixedCalendarDateTimeFormatter::<Gregorian, _>::try_new(
        locale.clone().into(),
        E::short(),
    )
    .ok();
    let long = FixedCalendarDateTimeFormatter::<Gregorian, _>::try_new(
        locale.into(),
        E::long(),
    )
    .ok();
    // 2026-01-04 is a Sunday.
    let sunday = NaiveDate::from_ymd_opt(2026, 1, 4).expect("fixed Sunday");
    let localized = |idx: usize| -> Option<(String, String)> {
        let date = sunday + Duration::days(idx as i64);
        let iso = IcuDate::try_new_iso(date.year(), date.month() as u8, date.day() as u8).ok()?;
        let sg = iso.to_calendar(Gregorian);
        let s = short.as_ref()?.format(&sg).to_string();
        let l = long.as_ref()?.format(&sg).to_string();
        (!s.is_empty() && !l.is_empty()).then_some((s, l))
    };
    let start = (week_starts_on % 7) as usize;
    std::array::from_fn(|i| {
        let idx = (start + i) % 7;
        if let Some((s, l)) = localized(idx) {
            return (s.into(), l.into());
        }
        if is_zh {
            (ZH_SHORT[idx].into(), ZH_LONG[idx].into())
        } else {
            (EN_SHORT[idx].into(), EN_LONG[idx].into())
        }
    })
}

pub fn is_day_disabled(
    day: NaiveDate,
    min: Option<NaiveDate>,
    max: Option<NaiveDate>,
    pending_start: Option<NaiveDate>,
    min_range_span: Option<u32>,
    max_range_span: Option<u32>,
) -> bool {
    if let Some(lo) = min
        && day < lo
    {
        return true;
    }
    if let Some(hi) = max
        && day > hi
    {
        return true;
    }
    if let Some(anchor) = pending_start
        && day != anchor
    {
        let span = ((day - anchor).num_days().unsigned_abs() as u32) + 1;
        if let Some(min_s) = min_range_span
            && span < min_s
        {
            return true;
        }
        if let Some(max_s) = max_range_span
            && span > max_s
        {
            return true;
        }
    }
    false
}

pub fn is_range_valid(
    range: &DateRange,
    min: Option<NaiveDate>,
    max: Option<NaiveDate>,
    min_range_span: Option<u32>,
    max_range_span: Option<u32>,
) -> bool {
    let (Some(start), Some(end)) = (parse_iso_date(&range.start), parse_iso_date(&range.end))
    else {
        return false;
    };
    let (lo, hi) = if start <= end {
        (start, end)
    } else {
        (end, start)
    };
    if let Some(min_d) = min
        && lo < min_d
    {
        return false;
    }
    if let Some(max_d) = max
        && hi > max_d
    {
        return false;
    }
    let span = ((hi - lo).num_days().unsigned_abs() as u32) + 1;
    if let Some(min_s) = min_range_span
        && span < min_s
    {
        return false;
    }
    if let Some(max_s) = max_range_span
        && span > max_s
    {
        return false;
    }
    true
}

pub fn parse_iso_time(input: &str) -> Option<NaiveTime> {
    let trimmed = input.trim();
    let bytes = trimmed.as_bytes();
    match bytes.len() {
        5 if bytes[2] == b':'
            && bytes[..2].iter().all(u8::is_ascii_digit)
            && bytes[3..5].iter().all(u8::is_ascii_digit) =>
        {
            let h = trimmed[..2].parse::<u32>().ok()?;
            let m = trimmed[3..5].parse::<u32>().ok()?;
            NaiveTime::from_hms_opt(h, m, 0)
        }
        8 if bytes[2] == b':'
            && bytes[5] == b':'
            && bytes[..2].iter().all(u8::is_ascii_digit)
            && bytes[3..5].iter().all(u8::is_ascii_digit)
            && bytes[6..8].iter().all(u8::is_ascii_digit) =>
        {
            let h = trimmed[..2].parse::<u32>().ok()?;
            let m = trimmed[3..5].parse::<u32>().ok()?;
            let s = trimmed[6..8].parse::<u32>().ok()?;
            NaiveTime::from_hms_opt(h, m, s)
        }
        _ => None,
    }
}

pub fn format_iso_time(time: NaiveTime, has_seconds: bool) -> SharedString {
    if has_seconds {
        time.format("%H:%M:%S").to_string().into()
    } else {
        time.format("%H:%M").to_string().into()
    }
}

pub fn format_display_time(
    time: NaiveTime,
    hour_format: TimeHourFormat,
    has_seconds: bool,
) -> SharedString {
    match hour_format {
        TimeHourFormat::H24 => format_iso_time(time, has_seconds),
        TimeHourFormat::H12 => {
            let (is_pm, hour12) = time.hour12();
            let suffix = if is_pm { "PM" } else { "AM" };
            if has_seconds {
                format!(
                    "{hour12}:{:02}:{:02} {suffix}",
                    time.minute(),
                    time.second()
                )
                .into()
            } else {
                format!("{hour12}:{:02} {suffix}", time.minute()).into()
            }
        }
    }
}

pub fn parse_flexible_time(input: &str) -> Option<NaiveTime> {
    let raw = input.trim();
    if raw.is_empty() {
        return None;
    }
    if let Some(t) = parse_iso_time(raw) {
        return Some(t);
    }
    let upper = raw.to_ascii_uppercase();
    let (is_am, is_pm, body) = if let Some(b) = upper.strip_suffix("AM") {
        (true, false, b.trim())
    } else if let Some(b) = upper.strip_suffix("PM") {
        (false, true, b.trim())
    } else {
        (false, false, upper.as_str())
    };

    let parts: Vec<&str> = body.split(':').collect();
    let (mut hour, minute, second) = match parts.as_slice() {
        [h] if h.len() == 4 && h.chars().all(|c| c.is_ascii_digit()) => {
            let hh = h[0..2].parse::<u32>().ok()?;
            let mm = h[2..4].parse::<u32>().ok()?;
            (hh, mm, 0)
        }
        [h] if is_am || is_pm => (h.parse::<u32>().ok()?, 0, 0),
        [h, m] => (h.parse::<u32>().ok()?, m.parse::<u32>().ok()?, 0),
        [h, m, s] => (
            h.parse::<u32>().ok()?,
            m.parse::<u32>().ok()?,
            s.parse::<u32>().ok()?,
        ),
        _ => return None,
    };

    if is_am || is_pm {
        if !(1..=12).contains(&hour) {
            return None;
        }
        if is_am && hour == 12 {
            hour = 0;
        } else if is_pm && hour < 12 {
            hour += 12;
        }
    }
    NaiveTime::from_hms_opt(hour, minute, second)
}

pub(crate) fn is_complete_time_text(
    input: &str,
    hour_format: TimeHourFormat,
    has_seconds: bool,
) -> bool {
    let raw = input.trim();
    if raw.is_empty() {
        return false;
    }
    let upper = raw.to_ascii_uppercase();
    let (has_meridiem, body) = if let Some(b) = upper.strip_suffix("AM") {
        (true, b.trim())
    } else if let Some(b) = upper.strip_suffix("PM") {
        (true, b.trim())
    } else {
        (false, upper.as_str())
    };
    let parts: Vec<&str> = body.split(':').collect();
    match parts.as_slice() {
        [h] if h.len() == 4 && h.chars().all(|c| c.is_ascii_digit()) => {
            if has_seconds {
                return false;
            }
            match hour_format {
                TimeHourFormat::H12 => {
                    has_meridiem || h[..2].parse::<u32>().is_ok_and(|n| n == 0 || n >= 13)
                }
                TimeHourFormat::H24 => true,
            }
        }
        [h] if has_meridiem && !h.is_empty() && h.chars().all(|c| c.is_ascii_digit()) => {
            !has_seconds
        }
        [h, m]
            if !h.is_empty()
                && h.len() <= 2
                && m.len() == 2
                && h.chars().all(|c| c.is_ascii_digit())
                && m.chars().all(|c| c.is_ascii_digit()) =>
        {
            if has_seconds {
                return false;
            }
            match hour_format {
                TimeHourFormat::H12 => has_meridiem || h.parse::<u32>().is_ok_and(|n| n == 0 || n >= 13),
                TimeHourFormat::H24 => true,
            }
        }
        [h, m, s]
            if !h.is_empty()
                && h.len() <= 2
                && m.len() == 2
                && s.len() == 2
                && h.chars().all(|c| c.is_ascii_digit())
                && m.chars().all(|c| c.is_ascii_digit())
                && s.chars().all(|c| c.is_ascii_digit()) =>
        {
            match hour_format {
                TimeHourFormat::H12 => has_meridiem || h.parse::<u32>().is_ok_and(|n| n == 0 || n >= 13),
                TimeHourFormat::H24 => true,
            }
        }
        _ => false,
    }
}

pub fn is_time_in_range(time: NaiveTime, min: Option<NaiveTime>, max: Option<NaiveTime>) -> bool {
    if let Some(lo) = min
        && time < lo
    {
        return false;
    }
    if let Some(hi) = max
        && time > hi
    {
        return false;
    }
    true
}

pub fn adjust_time(
    time: NaiveTime,
    delta_minutes: i32,
    min: Option<NaiveTime>,
    max: Option<NaiveTime>,
) -> NaiveTime {
    let total_secs = time.num_seconds_from_midnight() as i64 + (delta_minutes as i64) * 60;
    let candidate_secs = if min.is_none() && max.is_none() {
        total_secs.rem_euclid(86_400)
    } else {
        let lo = min.map_or(0, |t| t.num_seconds_from_midnight() as i64);
        let hi = max.map_or(86_399, |t| t.num_seconds_from_midnight() as i64);
        if lo > hi {
            return time;
        }
        total_secs.clamp(lo, hi)
    };
    NaiveTime::from_num_seconds_from_midnight_opt(candidate_secs as u32, 0).unwrap_or(time)
}

pub fn time_preset_options(
    interval_minutes: u32,
    min: Option<NaiveTime>,
    max: Option<NaiveTime>,
) -> Vec<NaiveTime> {
    let step = interval_minutes.clamp(1, 60);
    let mut out = Vec::new();
    let mut mins = 0u32;
    while mins < 24 * 60 {
        if let Some(t) = NaiveTime::from_hms_opt(mins / 60, mins % 60, 0)
            && is_time_in_range(t, min, max)
        {
            out.push(t);
        }
        mins += step;
    }
    out
}

/// Parses an ISO date-time into a validated calendar date and optional strict time.
/// An invalid date returns `None`; a valid date with a missing or unparseable time
/// keeps the date and returns `None` for the time.
pub(crate) fn parse_iso_datetime_parts(input: &str) -> Option<(NaiveDate, Option<NaiveTime>)> {
    let trimmed = input.trim();
    let (date_str, time_str) = match trimmed.split_once('T').or_else(|| trimmed.split_once(' ')) {
        Some((d, t)) => (d, Some(t)),
        None => (trimmed, None),
    };
    let date = parse_iso_date(date_str)?;
    let time = time_str.and_then(|t| {
        let t = t.trim();
        (!t.is_empty()).then(|| parse_iso_time(t)).flatten()
    });
    Some((date, time))
}

pub fn parse_iso_datetime(input: &str) -> Option<NaiveDateTime> {
    let (date, Some(time)) = parse_iso_datetime_parts(input)? else {
        return None;
    };
    Some(NaiveDateTime::new(date, time))
}

pub fn format_iso_datetime(dt: NaiveDateTime, has_seconds: bool) -> SharedString {
    if has_seconds {
        dt.format("%Y-%m-%dT%H:%M:%S").to_string().into()
    } else {
        dt.format("%Y-%m-%dT%H:%M").to_string().into()
    }
}

pub fn date_error_message(kind: &str) -> SharedString {
    match kind {
        "outOfRange" => local("Date is outside the allowed range", "日期超出允许范围").into(),
        "unavailable" => local("Date is not available", "该日期不可选").into(),
        "unreadable" => local("Enter a valid date", "请输入有效日期").into(),
        _ => local("Invalid date", "日期无效").into(),
    }
}

pub fn time_error_message(kind: &str) -> SharedString {
    match kind {
        "outOfRange" => local("Time is outside the allowed range", "时间超出允许范围").into(),
        "unreadable" => local("Enter a valid time", "请输入有效时间").into(),
        _ => local("Invalid time", "时间无效").into(),
    }
}

fn en_month_long(month: u32) -> &'static str {
    match month {
        1 => "January",
        2 => "February",
        3 => "March",
        4 => "April",
        5 => "May",
        6 => "June",
        7 => "July",
        8 => "August",
        9 => "September",
        10 => "October",
        11 => "November",
        12 => "December",
        _ => "",
    }
}

fn en_month_short(month: u32) -> &'static str {
    match month {
        1 => "Jan",
        2 => "Feb",
        3 => "Mar",
        4 => "Apr",
        5 => "May",
        6 => "Jun",
        7 => "Jul",
        8 => "Aug",
        9 => "Sep",
        10 => "Oct",
        11 => "Nov",
        12 => "Dec",
        _ => "",
    }
}

fn en_weekday_short(wd: Weekday) -> &'static str {
    match wd {
        Weekday::Sun => "Sun",
        Weekday::Mon => "Mon",
        Weekday::Tue => "Tue",
        Weekday::Wed => "Wed",
        Weekday::Thu => "Thu",
        Weekday::Fri => "Fri",
        Weekday::Sat => "Sat",
    }
}

fn zh_weekday_short(wd: Weekday) -> &'static str {
    match wd {
        Weekday::Sun => "周日",
        Weekday::Mon => "周一",
        Weekday::Tue => "周二",
        Weekday::Wed => "周三",
        Weekday::Thu => "周四",
        Weekday::Fri => "周五",
        Weekday::Sat => "周六",
    }
}

#[module]
pub struct CalendarFunctions;

#[module(flat)]
impl CalendarFunctions {
    pub fn is_same_day(a: String, b: String) -> bool {
        is_same_day(&a, &b)
    }

    pub fn is_date_in_range(date: String, start: String, end: String) -> bool {
        is_date_in_range(&date, &start, &end)
    }

    pub fn get_week_number(date: String) -> u32 {
        get_week_number(&date)
    }
}
