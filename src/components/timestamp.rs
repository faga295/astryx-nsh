pub(super) mod format;
use super::button::ButtonElevation;
use super::field::local;
use crate::{
    LayerPlacement, ButtonSize, ButtonVariant, IconColor, IconSize, LinkComponentType, LinkDestination,
    NodeContent, TextColor, TextSize, TextType, TextWeight, ThemedTextColor, theme,
};
use chrono::{DateTime, Datelike, NaiveDate, SecondsFormat, Utc};
use chrono_tz::Tz;
use nsh_core::{
    element::{JsHost, JsIn, JsOwned, PropError, Spawned, TsTypes, locale_settings, set_timeout},
    prelude::*,
};
use std::{cell::RefCell, rc::Rc, time::Duration};

#[derive(Clone, Debug, PartialEq)]
pub enum TimestampValue {
    Numeric(f64),
    Iso(SharedString),
}
impl Default for TimestampValue {
    fn default() -> Self {
        Self::Iso(SharedString::default())
    }
}
impl JsValue for TimestampValue {
    fn ts_type(_: &mut TsTypes) -> String {
        "number | string".into()
    }
    fn from_js(v: JsIn<'_>) -> Result<Self, PropError> {
        if let Some(n) = v.as_number() {
            Ok(Self::Numeric(n))
        } else {
            SharedString::from_js(v).map(Self::Iso)
        }
    }
    fn to_js<'a>(&self, h: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        match self {
            Self::Numeric(n) => n.to_js(h),
            Self::Iso(v) => v.to_js(h),
        }
    }
}
impl TimestampValue {
    fn instant(&self, viewer: Tz) -> Option<DateTime<Utc>> {
        match self {
            Self::Numeric(n) if n.is_finite() => {
                DateTime::from_timestamp_millis(if *n < 1e12 { n * 1000. } else { *n } as i64)
            }
            Self::Numeric(_) => None,
            Self::Iso(s) => format::parse_iso(s.trim(), viewer),
        }
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, PropEnum)]
pub enum TimestampAbsoluteFormat {
    #[default]
    Full,
    Date,
    #[prop(rename = "date_long")]
    DateLong,
    #[prop(rename = "date_weekday")]
    DateWeekday,
    #[prop(rename = "date_time")]
    DateTime,
    Time,
    #[prop(rename = "system_date")]
    SystemDate,
    #[prop(rename = "system_date_time")]
    SystemDateTime,
    #[prop(rename = "system_time")]
    SystemTime,
    #[prop(rename = "unix_seconds")]
    UnixSeconds,
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum TimestampFormat {
    #[default]
    Auto,
    Relative,
    RelativeShort,
    Absolute(TimestampAbsoluteFormat),
}
impl JsValue for TimestampFormat {
    fn ts_type(t: &mut TsTypes) -> String {
        TimestampAbsoluteFormat::ts_type(t);
        t.declare("TimestampFormat", |_|"export type TimestampFormat = 'auto' | 'relative' | 'relative_short' | Exclude<TimestampAbsoluteFormat, 'full'>;".into())
    }
    fn from_js(v: JsIn<'_>) -> Result<Self, PropError> {
        match v.as_string().as_deref() {
            Some("auto") => Ok(Self::Auto),
            Some("relative") => Ok(Self::Relative),
            Some("relative_short") => Ok(Self::RelativeShort),
            Some("full") => Err(v.expected("a visible timestamp format")),
            _ => TimestampAbsoluteFormat::from_js(v).map(Self::Absolute),
        }
    }
    fn to_js<'a>(&self, h: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        SharedString::from(match self {
            Self::Auto => "auto",
            Self::Relative => "relative",
            Self::RelativeShort => "relative_short",
            Self::Absolute(f) => return f.to_js(h),
        })
        .to_js(h)
    }
}
#[derive(Clone, Debug, Default, PartialEq, JsObject)]
pub struct TimestampTooltipEntry {
    #[prop(rename = "timezoneID")]
    pub timezone_id: Option<SharedString>,
    pub format: Option<TimestampAbsoluteFormat>,
    pub label: Option<SharedString>,
    pub is_copyable: Option<bool>,
}
#[derive(Clone, Debug, PartialEq, Props)]
pub struct TimestampProps {
    pub value: Prop<TimestampValue>,
    #[prop(default)]
    pub format: Prop<TimestampFormat>,
    #[prop(rename = "timezoneID")]
    pub timezone_id: Prop<Option<SharedString>>,
    #[prop(default = 604800u32)]
    pub auto_threshold: Prop<u32>,
    #[prop(default = true)]
    pub has_tooltip: Prop<bool>,
    #[prop(default)]
    pub tooltip_entries: Prop<Vec<TimestampTooltipEntry>>,
    #[prop(default)]
    pub is_timezone_shown: Prop<bool>,
    #[prop(default)]
    pub is_live: Prop<bool>,
    #[prop(rename="type",default=TextType::Supporting)]
    pub text_type: Prop<TextType>,
    pub size: Prop<Option<TextSize>>,
    pub color: Prop<Option<TextColor>>,
    pub weight: Prop<Option<TextWeight>>,
    /// Destination that makes the timestamp a link.
    pub href: Prop<Option<SharedString>>,
    /// Custom link component for `href`.
    #[prop(rename = "as")]
    pub link_as: Prop<Option<LinkComponentType>>,
    /// Browsing-context hint for the link.
    pub target: Prop<Option<SharedString>>,
    /// Link relationship tokens.
    pub rel: Prop<Option<SharedString>>,
}
fn is_leap_year(year: i32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

fn days_in_month(year: i32, month: u32) -> u32 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if is_leap_year(year) => 29,
        2 => 28,
        _ => 30,
    }
}

fn add_months_clamped(date: NaiveDate, months: i32) -> NaiveDate {
    let total_months = date.year() * 12 + (date.month() as i32 - 1) + months;
    let year = total_months.div_euclid(12);
    let month = (total_months.rem_euclid(12) + 1) as u32;
    let day = date.day().min(days_in_month(year, month));
    NaiveDate::from_ymd_opt(year, month, day).unwrap_or(date)
}

fn calendar_days_diff(a: NaiveDate, b: NaiveDate) -> i64 {
    (b - a).num_days()
}

fn calendar_months_diff(a: NaiveDate, b: NaiveDate) -> i64 {
    let (sign, from, to) = if b < a { (-1i64, b, a) } else { (1i64, a, b) };
    let mut months = (to.year() - from.year()) * 12 + (to.month() as i32 - from.month() as i32);
    if months > 0 && add_months_clamped(from, months) > to {
        months -= 1;
    }
    if months == 0 {
        0
    } else {
        sign * i64::from(months)
    }
}

fn relative_calendar(
    instant: DateTime<Utc>,
    now: DateTime<Utc>,
    tz: Tz,
    narrow: bool,
    locale: &icu_locale_core::Locale,
) -> String {
    use icu_experimental::relativetime::{
        RelativeTimeFormatter as Relative, RelativeTimeFormatterOptions, options::Numeric,
    };
    let seconds = now.timestamp() - instant.timestamp();
    let abs_diff = seconds.unsigned_abs();
    if abs_diff < 86_400 {
        return format::relative(seconds, narrow, locale);
    }
    let date_local = instant.with_timezone(&tz).date_naive();
    let now_local = now.with_timezone(&tz).date_naive();
    let months = calendar_months_diff(date_local, now_local).abs();
    let (unit, mut count) = if months >= 12 {
        ("year", months / 12)
    } else if months >= 1 {
        ("month", months)
    } else {
        ("day", (abs_diff / 86_400) as i64)
    };
    let is_past = seconds > 0;
    let (final_unit, value) = if unit == "day" && is_past {
        let calendar_days = calendar_days_diff(date_local, now_local);
        if calendar_days < 1 {
            // On a 25-hour DST fall-back day an instant earlier today can be
            // over 24 hours old; keep it in hours.
            ("hour", -((abs_diff / 3600) as i64))
        } else {
            ("day", -calendar_days)
        }
    } else {
        if is_past {
            count = -count;
        }
        (unit, count)
    };
    let numeric = if final_unit == "day" && !narrow && value == -1 {
        Numeric::Auto
    } else {
        Numeric::Always
    };
    let prefs = locale.clone().into();
    let options = RelativeTimeFormatterOptions::default().with_numeric(numeric);
    let formatter = match (final_unit, narrow) {
        ("hour", false) => Relative::try_new_long_hour(prefs, options),
        ("hour", true) => Relative::try_new_narrow_hour(prefs, options),
        ("day", false) => Relative::try_new_long_day(prefs, options),
        ("day", true) => Relative::try_new_narrow_day(prefs, options),
        ("month", false) => Relative::try_new_long_month(prefs, options),
        ("month", true) => Relative::try_new_narrow_month(prefs, options),
        (_, false) => Relative::try_new_long_year(prefs, options),
        (_, true) => Relative::try_new_narrow_year(prefs, options),
    };
    formatter
        .map(|f| f.format(value.into()).to_string())
        .unwrap_or_default()
}

fn timestamp_direction(shape: TimestampFormat, locale_str: &str) -> LayoutDirection {
    match shape {
        TimestampFormat::Absolute(
            TimestampAbsoluteFormat::SystemDate
            | TimestampAbsoluteFormat::SystemDateTime
            | TimestampAbsoluteFormat::SystemTime
            | TimestampAbsoluteFormat::UnixSeconds,
        ) => LayoutDirection::Ltr,
        _ => match super::i18n::get_locale_direction(locale_str) {
            crate::TextDirection::Rtl => LayoutDirection::Rtl,
            crate::TextDirection::Ltr => LayoutDirection::Ltr,
        },
    }
}

fn zone(name: Option<&str>, viewer: Tz) -> Tz {
    name.and_then(|v| v.parse().ok()).unwrap_or(viewer)
}

const COPY_FEEDBACK_MS: u64 = 1500;

#[derive(Clone, Debug, PartialEq, Props)]
struct TimestampCopyButtonProps {
    value: Prop<SharedString>,
}
#[component]
fn TimestampCopyButton(props: TimestampCopyButtonProps) -> impl IntoElement {
    let copied = signal(false);
    let failed = signal(false);
    let generation = Rc::new(std::cell::Cell::new(0_u64));
    let reset: Rc<RefCell<Option<Spawned<()>>>> = Rc::new(RefCell::new(None));
    let reset_cleanup = Rc::clone(&reset);
    cleanup(move || {
        if let Some(task) = reset_cleanup.borrow_mut().take() {
            task.cancel();
        }
    });
    let copy = move || {
        let value = props.value.get_untracked();
        failed.set(false);
        let job = set_clipboard_text(value.to_string());
        let generation = Rc::clone(&generation);
        let reset = Rc::clone(&reset);
        spawn(async move {
            let result = job.await;
            if result == nsh_core::element::ClipboardWrite::Failed {
                copied.set(false);
                failed.set(true);
                announce_for_accessibility(local("Copy failed", "复制失败"));
            } else {
                failed.set(false);
                copied.set(true);
                announce_for_accessibility(local("Copied", "已复制"));
                let stamp = generation.get().wrapping_add(1);
                generation.set(stamp);
                if let Some(old) = reset.borrow_mut().take() {
                    old.cancel();
                }
                let timer_generation = Rc::clone(&generation);
                *reset.borrow_mut() = Some(set_timeout(
                    Duration::from_millis(COPY_FEEDBACK_MS),
                    move || {
                        if timer_generation.get() == stamp {
                            copied.set(false);
                            failed.set(false);
                        }
                    },
                ));
            }
        });
    };
    let tooltip = move || {
        if failed.get() {
            local("Copy failed", "复制失败").into()
        } else if copied.get() {
            local("Copied", "已复制").into()
        } else {
            local("Copy", "复制").into()
        }
    };
    let label = move || -> SharedString {
        if failed.get() {
            local("Copy failed", "复制失败").into()
        } else if copied.get() {
            local("Copied", "已复制").into()
        } else {
            format!("{} {}", local("Copy", "复制"), props.value.get()).into()
        }
    };
    crate::icon_button(label, NodeContent::new(move || {
        let name = if failed.get() {
            "close"
        } else if copied.get() {
            "check"
        } else {
            "copy"
        };
        crate::icon(name).size(IconSize::Sm).color(IconColor::Inherit)
    }))
    .variant(ButtonVariant::Ghost)
    .size(ButtonSize::Sm)
    .tooltip(move || Some(tooltip()))
    .on_click(copy)
}

fn time_zone_label(date: &DateTime<Tz>) -> SharedString {
    date.format("%Z").to_string().into()
}

/// An instant displayed in the viewer’s language, with a named zone or a live relative reading.
#[component]
pub fn Timestamp(props: TimestampProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let viewer = computed(|| {
        locale_settings()
            .time_zone
            .as_str()
            .parse::<Tz>()
            .unwrap_or(chrono_tz::UTC)
    });
    let instant = computed(move || props.value.get().instant(viewer.get()));
    let iso = computed(move || {
        instant
            .get()
            .map(|i| i.to_rfc3339_opts(SecondsFormat::Millis, true))
    });
    let language = computed(|| {
        super::i18n::current_locale()
            .as_str()
            .parse::<icu_locale_core::Locale>()
            .unwrap_or(icu_locale_core::Locale::UNKNOWN)
    });
    let calendar = computed(|| super::i18n::current_calendar());
    let display_zone = computed(move || zone(props.timezone_id.get().as_deref(), viewer.get()));
    let linked_href = computed(move || {
        props
            .href
            .get()
            .filter(|href| super::valid_destination(href))
    });
    let is_linked = computed(move || linked_href.get().is_some());
    let now = signal(nsh_core::time::unix_ms());
    let seconds = computed(move || {
        instant.get().map_or(0, |i| {
            ((now.get() - i.timestamp_millis() as f64) / 1000.).round() as i64
        })
    });
    let effective = computed(move || match props.format.get() {
        TimestampFormat::Auto
            if seconds.get().unsigned_abs() <= u64::from(props.auto_threshold.get()) =>
        {
            TimestampFormat::Relative
        }
        TimestampFormat::Auto => TimestampFormat::Absolute(TimestampAbsoluteFormat::DateTime),
        other => other,
    });
    let focused = signal(false);
    effect(move || {
        // Changing the input or the live flag reads a fresh clock even after a long idle period.
        let _ = (
            instant.get(),
            props.is_live.get(),
            props.format.get(),
            focused.get(),
        );
        if !focused.get_untracked() {
            now.set(nsh_core::time::unix_ms());
        }
    });
    effect(move || {
        if !props.is_live.get()
            || focused.get()
            || instant.get().is_none()
            || matches!(effective.get(), TimestampFormat::Absolute(_))
        {
            return;
        }
        let delay = match seconds.get().unsigned_abs() {
            0..60 => 1,
            60..3600 => 30,
            3600..86400 => 60,
            _ => 300,
        };
        let handle = nsh_core::element::set_timeout(Duration::from_secs(delay), move || {
            now.set(nsh_core::time::unix_ms())
        });
        cleanup(move || handle.cancel());
    });
    let card_open = signal(false);
    let pointer_inside = signal(false);
    let panel_focused = signal(false);
    let close_task = stored(None::<Spawned<()>>);
    let cancel_close = move || {
        if let Some(task) = close_task.replace(None) {
            task.cancel();
        }
    };
    let schedule_close = move || {
        cancel_close();
        let task = set_timeout(Duration::from_millis(180), move || {
            if !focused.get_untracked()
                && !panel_focused.get_untracked()
                && !pointer_inside.get_untracked()
            {
                card_open.set(false);
            }
        });
        close_task.replace(Some(task));
    };
    cleanup(move || cancel_close());
    let anchor_ref = element_ref();
    let display = computed(move || {
        let _ = calendar.get();
        let Some(i) = instant.get() else {
            return String::new();
        };
        match effective.get() {
            TimestampFormat::Absolute(f) => format::absolute(
                i.with_timezone(&display_zone.get()),
                f,
                &language.get(),
                props.is_timezone_shown.get(),
                false,
            ),
            rel => {
                let now_dt = DateTime::from_timestamp_millis(now.get() as i64)
                    .unwrap_or(i);
                relative_calendar(
                    i,
                    now_dt,
                    display_zone.get(),
                    rel == TimestampFormat::RelativeShort,
                    &language.get(),
                )
            }
        }
    });
    let spoken = computed(move || -> SharedString {
        let label = display.get();
        if matches!(effective.get(), TimestampFormat::Absolute(_)) {
            return label.into();
        }
        instant.get().map_or_else(
            || label.clone().into(),
            |i| {
                format!(
                    "{label}, {}",
                    format::absolute(
                        i.with_timezone(&viewer.get()),
                        TimestampAbsoluteFormat::Full,
                        &language.get(),
                        true,
                        true
                    )
                )
                .into()
            },
        )
    });
    let entries_configured = computed(move || !props.tooltip_entries.with(Vec::is_empty));
    let show_tooltip = computed(move || {
        instant.get().is_some()
            && props.has_tooltip.get()
            && (matches!(
                effective.get(),
                TimestampFormat::Relative | TimestampFormat::RelativeShort
            ) || entries_configured.get())
    });
    let card_is_open = move || card_open.get() && show_tooltip.get();
    let card_presence = theme::LayerPresence::new(card_is_open, theme::DURATION_EXIT, false);
    anchor_ref.on_focus_in(move || {
        focused.set(true);
        cancel_close();
        if show_tooltip.get_untracked() {
            card_open.set(true);
        }
    });
    anchor_ref.on_focus_out(move || {
        focused.set(false);
        panel_focused.set(false);
        pointer_inside.set(false);
        card_open.set(false);
    });
    let panel_ref = element_ref();
    panel_ref.on_focus_in(move || {
        panel_focused.set(true);
        cancel_close();
    });
    panel_ref.on_focus_out(move || {
        panel_focused.set(false);
        schedule_close();
    });
    let color = move || {
        Some(
            props
                .color
                .get()
                .unwrap_or(TextColor::Secondary),
        )
    };
    let time_content = move || -> AnyElement {
        view()
            .web_element(nsh_core::WebElement::Time)
            .direction(move || {
                timestamp_direction(effective.get(), &super::i18n::current_locale())
            })
            .focusable(move || show_tooltip.get() && !is_linked.get())
            .focus_visible(|s| {
                s.outline(px(2.))
                    .outline_offset(px(2.))
                    .outline_color(theme::focus())
            })
            .on_focus(move || {
                focused.set(true);
                cancel_close();
                if show_tooltip.get_untracked() {
                    card_open.set(true);
                }
            })
            .on_blur(move || {
                focused.set(false);
                schedule_close();
            })
            .app_class(Some("w-fit".into()))
            .max_w(relative(1.))
            .optional_label(move || {
                if matches!(
                    effective.get(),
                    TimestampFormat::Relative | TimestampFormat::RelativeShort
                ) {
                    Some(spoken.get())
                } else {
                    None
                }
            })
            .child(
                crate::text(move || display.get())
                    .text_type(props.text_type)
                    .size(props.size)
                    .color(color)
                    .weight(props.weight),
            )
            .child(dynamic(move || {
                iso.get().map(|iso| {
                    view()
                        .size(px(0.))
                        .invisible()
                        .pointer_events(PointerEvents::None)
                        .accessibility_elements_hidden(true)
                        .test_id(&format!("astryx-datetime:{iso}"))
                })
            }))
            .into_element()
    };
    when(
        move || instant.get().is_some(),
        move || {
            let body = move || -> AnyElement {
                if is_linked.get() {
                    crate::link(NodeContent::new(time_content))
                        .href(move || linked_href.get().map(LinkDestination::Path))
                        .link_as(props.link_as)
                        .target(props.target)
                        .rel(props.rel)
                        .label(move || Some(spoken.get()))
                        .color(Some(ThemedTextColor::Builtin(TextColor::Inherit)))
                        .into_element()
                } else {
                    time_content()
                }
            };
            let panel = move || -> AnyElement {
                let Some(i) = instant.get() else {
                    return view().into_element();
                };
                let mut entries = props.tooltip_entries.get();
                if entries.is_empty() {
                    entries.push(TimestampTooltipEntry {
                        timezone_id: Some("local".into()),
                        is_copyable: Some(true),
                        ..Default::default()
                    });
                }
                struct Line {
                    label: Option<SharedString>,
                    zone_name: SharedString,
                    value: SharedString,
                    copyable: bool,
                }
                let lines: Vec<Line> = entries
                    .into_iter()
                    .map(|entry| {
                        let zone = match entry.timezone_id.as_deref() {
                            None | Some("local") => viewer.get(),
                            x => zone(x, viewer.get()),
                        };
                        let zone_date = i.with_timezone(&zone);
                        let value = format::absolute(
                            zone_date,
                            entry.format.unwrap_or_default(),
                            &language.get(),
                            true,
                            false,
                        )
                        .into();
                        Line {
                            label: entry.label.filter(|s| !s.trim().is_empty()),
                            zone_name: time_zone_label(&zone_date),
                            value,
                            copyable: entry.is_copyable == Some(true),
                        }
                    })
                    .collect();
                let has_label = lines.iter().any(|line| line.label.is_some());
                let has_copy = lines.iter().any(|line| line.copyable);
                let columns = match (has_label, has_copy) {
                    (true, true) => "auto 1fr auto",
                    (true, false) => "auto 1fr",
                    (false, true) => "1fr auto",
                    (false, false) => "1fr",
                };
                let mut grid = view()
                    .grid()
                    .test_id("astryx-tag:dl")
                    .grid_template_columns(columns)
                    .style_with(|s| s.gap_x(px(16.)).gap_y(px(8.)).items_center());
                for line in lines {
                    if has_label {
                        if let Some(label) = line.label.clone() {
                            grid = grid.child(
                                view()
                                    .test_id("astryx-tag:dt")
                                    .child(
                                        text(label)
                                            .text_size(px(12.))
                                            .line_height(nsh_core::LineHeight::Points(px(20.)))
                                            .text_color(theme::secondary_foreground()),
                                    ),
                            );
                        } else {
                            grid = grid.child(crate::visually_hidden(line.zone_name.clone()));
                        }
                    }
                    grid = grid.child(
                        view()
                            .test_id("astryx-tag:dd")
                            .child(
                                text(line.value.clone())
                                    .text_size(px(14.))
                                    .line_height(nsh_core::LineHeight::Points(px(20.)))
                                    .text_color(theme::foreground()),
                            ),
                    );
                    if has_copy {
                        if line.copyable {
                            grid = grid.child(
                                view().flex_row().justify_end().items_center().child(
                                    timestamp_copy_button().value(line.value.clone()),
                                ),
                            );
                        } else {
                            grid = grid.child(view());
                        }
                    }
                }
                view()
                    .element_ref(&panel_ref)
                    .rounded(theme::radius_container)
                    .p(px(12.))
                    .bg(theme::surface())
                    .text_color(theme::portal_foreground())
                    .role(AccessibilityRole::Group)
                    .style_with(move |s| {
                        let s = ButtonElevation::Med.style(s);
                        super::anchored_overlay::tooltip_enter_style(
                            s,
                            card_presence.entered.get(),
                            theme::LayerMotionPlacement::Above,
                            super::field::effective_rtl(),
                        )
                    })
                    .on_mouse_enter(move |_: &nsh_core::MouseEvent| {
                        pointer_inside.set(true);
                        cancel_close();
                    })
                    .on_mouse_leave(move |_: &nsh_core::MouseEvent| {
                        pointer_inside.set(false);
                        schedule_close();
                    })
                    .child(grid)
                    .into_element()
            };
            view()
                .element_ref(&anchor_ref)
                .on_mouse_enter(move |_: &nsh_core::MouseEvent| {
                    pointer_inside.set(true);
                    cancel_close();
                    if show_tooltip.get_untracked() {
                        card_open.set(true);
                    }
                })
                .on_mouse_leave(move |_: &nsh_core::MouseEvent| {
                    pointer_inside.set(false);
                    schedule_close();
                })
                .on_key_down(move |event: &KeyEvent| {
                    if event.key.as_ref() == "Escape" {
                        card_open.set(false);
                    }
                })
                .child(body())
                .child(when(
                    move || card_presence.rendered.get(),
                    move || {
                        let closing =
                            super::anchored_overlay::presence_closing(card_presence, card_is_open);
                        super::anchored_overlay::AnchoredOverlay::new(
                            super::anchored_overlay::AnchorSource::Content(anchor_ref),
                            closing,
                        )
                            .placement(move || {
                                LayerPlacement::Above.physical(super::field::effective_rtl())
                            })
                            .align(Align::Center)
                            .offset(px(6.))
                            .build()
                            .on_press_outside(move |_: &Point<Points>| card_open.set(false))
                            .on_cancel(move || card_open.set(false))
                            .child(super::table::layer_content(move || panel()))
                    },
                ))
                .into_element()
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    fn en() -> icu_locale_core::Locale {
        "en".parse().expect("valid locale")
    }

    #[test]
    fn relative_months_use_calendar_months() {
        // June 25 seen on Dec 22 is 5 months ago, not 6.
        let date = chrono_tz::UTC
            .with_ymd_and_hms(2026, 6, 25, 12, 0, 0)
            .unwrap()
            .to_utc();
        let now = chrono_tz::UTC
            .with_ymd_and_hms(2026, 12, 22, 12, 0, 0)
            .unwrap()
            .to_utc();
        assert_eq!(
            relative_calendar(date, now, chrono_tz::UTC, false, &en()),
            "5 months ago"
        );

        // 362 days away reads 11 months ago, never 12 months ago.
        let nearly_year = chrono_tz::UTC
            .with_ymd_and_hms(2025, 12, 25, 12, 0, 0)
            .unwrap()
            .to_utc();
        assert_eq!(
            relative_calendar(nearly_year, now, chrono_tz::UTC, false, &en()),
            "11 months ago"
        );

        // Jan 31 to Feb 28 clamps to 1 calendar month.
        let jan31 = NaiveDate::from_ymd_opt(2026, 1, 31).unwrap();
        let feb28 = NaiveDate::from_ymd_opt(2026, 2, 28).unwrap();
        assert_eq!(calendar_months_diff(jan31, feb28), 1);
    }

    #[test]
    fn relative_past_days_use_local_calendar_days() {
        // 25 hours ago on the previous calendar day counts as yesterday.
        let date = chrono_tz::UTC
            .with_ymd_and_hms(2026, 12, 21, 9, 0, 0)
            .unwrap()
            .to_utc();
        let now = chrono_tz::UTC
            .with_ymd_and_hms(2026, 12, 22, 10, 0, 0)
            .unwrap()
            .to_utc();
        assert_eq!(
            relative_calendar(date, now, chrono_tz::UTC, false, &en()),
            "yesterday"
        );

        // 25-hour DST fall-back day: 2026-11-01 00:10 EDT -> 2026-11-01 23:50 EST
        // is 24h40m elapsed on the same local calendar day -> stays in hours.
        let ny = chrono_tz::America::New_York;
        let earlier_today = ny.with_ymd_and_hms(2026, 11, 1, 0, 10, 0).earliest().unwrap().to_utc();
        let later_today = ny.with_ymd_and_hms(2026, 11, 1, 23, 50, 0).latest().unwrap().to_utc();
        let rendered = relative_calendar(earlier_today, later_today, ny, false, &en());
        assert!(rendered.contains("hour"), "expected hours on same DST day, got {rendered:?}");
    }

    #[test]
    fn system_and_unix_formats_keep_ltr_direction() {
        assert_eq!(
            timestamp_direction(TimestampFormat::Absolute(TimestampAbsoluteFormat::SystemDate), "ar"),
            LayoutDirection::Ltr
        );
        assert_eq!(
            timestamp_direction(TimestampFormat::Absolute(TimestampAbsoluteFormat::SystemDateTime), "he"),
            LayoutDirection::Ltr
        );
        assert_eq!(
            timestamp_direction(TimestampFormat::Absolute(TimestampAbsoluteFormat::UnixSeconds), "fa"),
            LayoutDirection::Ltr
        );
        assert_eq!(
            timestamp_direction(TimestampFormat::Absolute(TimestampAbsoluteFormat::Date), "ar"),
            LayoutDirection::Rtl
        );
        assert_eq!(
            timestamp_direction(TimestampFormat::Relative, "ar"),
            LayoutDirection::Rtl
        );
    }
}
