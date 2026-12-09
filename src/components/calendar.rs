//! Single-date and date-range month calendar grid with keyboard navigation.
use super::callback::UiCommand;
use super::control_ref::ControlRef;
use super::date_time_core::{
    DateInputFormat, DateRange, DayOfWeek, add_months, build_month_weeks, clamp_date,
    format_date_display, format_iso_date, is_day_disabled, month_title, parse_iso_date,
    shift_months, today_date, weekday_headers,
};
use super::field::local;
use crate::{IconSize, TextSize, TextWeight, theme};
use chrono::{Datelike, Duration, NaiveDate};
use nsh_core::{
    element::{JsHost, JsIn, JsOwned, JsValue, PropError, TsTypes},
    prelude::*,
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
pub enum CalendarMode {
    #[default]
    Single,
    Range,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CalendarValue {
    Single(SharedString),
    Range(DateRange),
}

impl Default for CalendarValue {
    fn default() -> Self {
        Self::Single(SharedString::default())
    }
}

impl From<&str> for CalendarValue {
    fn from(value: &str) -> Self {
        Self::Single(value.to_owned().into())
    }
}

impl From<SharedString> for CalendarValue {
    fn from(value: SharedString) -> Self {
        Self::Single(value)
    }
}

impl From<DateRange> for CalendarValue {
    fn from(value: DateRange) -> Self {
        Self::Range(value)
    }
}

impl JsValue for CalendarValue {
    fn ts_type(types: &mut TsTypes) -> String {
        DateRange::ts_type(types);
        types.declare("ISODateString", |_| {
            "export type ISODateString = string;".into()
        });
        types.declare("CalendarValue", |_| {
            "export type CalendarValue = ISODateString | DateRange;".into()
        })
    }

    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        if let Some(s) = value.as_string() {
            return Ok(Self::Single(s.into()));
        }
        DateRange::from_js(value).map(Self::Range)
    }

    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        match self {
            Self::Single(s) => s.to_js(host),
            Self::Range(r) => r.to_js(host),
        }
    }
}

#[class(interface)]
pub struct CalendarHandle {
    commands: UiCommand<NaiveDate>,
}

#[class]
impl CalendarHandle {
    pub fn navigate_to(&self, date: String) {
        if let Some(parsed) = parse_iso_date(&date) {
            self.commands.send(parsed);
        }
    }
}

#[derive(Clone, Debug, Event)]
pub enum CalendarEvent {
    #[args(event)]
    Change(CalendarValue),
    #[args(event)]
    FocusDateChange(SharedString),
}

#[derive(Clone, Debug, PartialEq, Props)]
pub struct CalendarProps {
    #[prop(default)]
    pub mode: Prop<CalendarMode>,
    pub value: Prop<Option<CalendarValue>>,
    pub default_value: Prop<Option<CalendarValue>>,
    #[prop(default = 1u32)]
    pub number_of_months: Prop<u32>,
    pub min: Prop<Option<SharedString>>,
    pub max: Prop<Option<SharedString>>,
    pub min_range_span: Prop<Option<u32>>,
    pub max_range_span: Prop<Option<u32>>,
    pub focus_date: Prop<Option<SharedString>>,
    #[prop(default = true)]
    pub has_outside_days: Prop<bool>,
    #[prop(default)]
    pub has_week_numbers: Prop<bool>,
    #[prop(default)]
    pub has_variable_row_count: Prop<bool>,
    #[prop(default)]
    pub week_starts_on: Prop<DayOfWeek>,
    pub handle_ref: Prop<Option<ControlRef<CalendarHandle>>>,
    pub class_name: Prop<Option<SharedString>>,
    #[prop(default)]
    pub style: Prop<nsh_core::element::Style>,
}

fn initial_anchor_date(
    focus_date: Option<SharedString>,
    value: Option<CalendarValue>,
    min: Option<NaiveDate>,
    max: Option<NaiveDate>,
) -> NaiveDate {
    if let Some(d) = focus_date.as_deref().and_then(parse_iso_date) {
        return d;
    }
    if let Some(v) = value {
        let iso = match v {
            CalendarValue::Single(s) => s,
            CalendarValue::Range(r) => r.start,
        };
        if let Some(d) = parse_iso_date(&iso) {
            return d;
        }
    }
    clamp_date(today_date(), min, max)
}

#[component]
pub fn Calendar(props: CalendarProps, cx: Scope<CalendarEvent>) -> impl IntoElement {
    let min_date = move || props.min.get().as_deref().and_then(parse_iso_date);
    let max_date = move || props.max.get().as_deref().and_then(parse_iso_date);

    let internal_value = signal(props.default_value.get_untracked());
    let current_value = move || props.value.get().or_else(|| internal_value.get());

    let pending_start = signal(Option::<NaiveDate>::None);
    let hovered_day = signal(Option::<NaiveDate>::None);

    let seed = initial_anchor_date(
        props.focus_date.get_untracked(),
        props
            .value
            .get_untracked()
            .or_else(|| props.default_value.get_untracked()),
        min_date(),
        max_date(),
    );
    let visible_date = signal(seed);
    let focused_day = signal(seed);

    let effective_visible = move || {
        props
            .focus_date
            .get()
            .as_deref()
            .and_then(parse_iso_date)
            .unwrap_or_else(|| visible_date.get())
    };

    let navigate_to = move |target: NaiveDate| {
        visible_date.set(target);
        focused_day.set(target);
        cx.emit(CalendarEvent::FocusDateChange(format_iso_date(target)));
    };

    let commands = UiCommand::<NaiveDate>::new(navigate_to);
    ControlRef::install(props.handle_ref, move || CalendarHandle {
        commands: commands.clone(),
    });

    let select_day = move |day: NaiveDate| {
        let min_d = min_date();
        let max_d = max_date();
        let anchor = if props.mode.get_untracked() == CalendarMode::Range {
            pending_start.get_untracked()
        } else {
            None
        };
        if is_day_disabled(
            day,
            min_d,
            max_d,
            anchor,
            props.min_range_span.get_untracked(),
            props.max_range_span.get_untracked(),
        ) {
            return;
        }
        focused_day.set(day);
        match props.mode.get_untracked() {
            CalendarMode::Single => {
                let next = CalendarValue::Single(format_iso_date(day));
                if props.value.get_untracked().is_none() {
                    internal_value.set(Some(next.clone()));
                }
                cx.emit(CalendarEvent::Change(next));
            }
            CalendarMode::Range => {
                if let Some(start) = pending_start.get_untracked() {
                    if day == start {
                        let min_span = props.min_range_span.get_untracked().unwrap_or(1);
                        if min_span <= 1 {
                            let iso = format_iso_date(day);
                            let next = CalendarValue::Range(DateRange {
                                start: iso.clone(),
                                end: iso,
                            });
                            pending_start.set(None);
                            hovered_day.set(None);
                            if props.value.get_untracked().is_none() {
                                internal_value.set(Some(next.clone()));
                            }
                            cx.emit(CalendarEvent::Change(next));
                        } else {
                            pending_start.set(None);
                            hovered_day.set(None);
                        }
                    } else {
                        let (lo, hi) = if start <= day {
                            (start, day)
                        } else {
                            (day, start)
                        };
                        let next = CalendarValue::Range(DateRange {
                            start: format_iso_date(lo),
                            end: format_iso_date(hi),
                        });
                        pending_start.set(None);
                        hovered_day.set(None);
                        if props.value.get_untracked().is_none() {
                            internal_value.set(Some(next.clone()));
                        }
                        cx.emit(CalendarEvent::Change(next));
                    }
                } else {
                    pending_start.set(Some(day));
                }
            }
        }
    };

    let day_refs = stored(std::collections::HashMap::<NaiveDate, ElementRef>::new());
    let pending_focus = signal(None::<NaiveDate>);
    let move_focus = move |next: NaiveDate| {
        focused_day.set(next);
        let base = effective_visible();
        let months = props.number_of_months.get_untracked().clamp(1, 2) as i32;
        let (end_y, end_m) = add_months(base.year(), base.month(), months - 1);
        let before_start = (next.year(), next.month()) < (base.year(), base.month());
        let after_end = (next.year(), next.month()) > (end_y, end_m);
        if before_start || after_end {
            pending_focus.set(Some(next));
            navigate_to(next);
        } else if let Some(target) = day_refs.with(|map| map.get(&next).copied()) {
            after_answer(move || target.focus());
        } else {
            pending_focus.set(Some(next));
        }
    };

    let shift_visible_month = move |delta: i32| {
        let base = effective_visible();
        let (ny, nm) = add_months(base.year(), base.month(), delta);
        if let Some(first) = NaiveDate::from_ymd_opt(ny, nm, 1) {
            navigate_to(first);
        }
    };

    let today = today_date();

    view()
        .role(AccessibilityRole::Group)
        .label(local("Calendar", "日历"))
        .self_start()
        .app_class(props.class_name)
        .inline_style(props.style)
        .bg(theme::surface)
        .text_color(theme::foreground)
        .rounded(px(8.))
        .p(px(12.))
        .gap(px(12.))
        .on_key_down(move |key: &KeyEvent| {
            let cur = focused_day.get_untracked();
            match key.key.as_ref() {
                "ArrowLeft" | "left" => move_focus(cur - Duration::days(1)),
                "ArrowRight" | "right" => move_focus(cur + Duration::days(1)),
                "ArrowUp" | "up" => move_focus(cur - Duration::days(7)),
                "ArrowDown" | "down" => move_focus(cur + Duration::days(7)),
                "Home" | "home" => {
                    let ws = props.week_starts_on.get_untracked().index() as i64;
                    let dow = cur.weekday().num_days_from_sunday() as i64;
                    let delta = (dow - ws).rem_euclid(7);
                    move_focus(cur - Duration::days(delta));
                }
                "End" | "end" => {
                    let ws = props.week_starts_on.get_untracked().index() as i64;
                    let dow = cur.weekday().num_days_from_sunday() as i64;
                    let delta = 6 - (dow - ws).rem_euclid(7);
                    move_focus(cur + Duration::days(delta));
                }
                "PageUp" | "pageup" => {
                    let delta = if key.modifiers.shift { -12 } else { -1 };
                    move_focus(shift_months(cur, delta));
                }
                "PageDown" | "pagedown" => {
                    let delta = if key.modifiers.shift { 12 } else { 1 };
                    move_focus(shift_months(cur, delta));
                }
                "Enter" | "enter" | "return" | " " | "space" => select_day(cur),
                _ => {}
            }
        })
        .child(dynamic(move || {
            day_refs.with(|map| map.clear());
            let base = effective_visible();
            let months_count = props.number_of_months.get().clamp(1, 2);
            let week_start = props.week_starts_on.get().index();
            let show_outside = props.has_outside_days.get();
            let show_weeks = props.has_week_numbers.get();
            let variable_rows = props.has_variable_row_count.get();
            let headers = weekday_headers(week_start);

            view()
                .flex_row()
                .gap(px(16.))
                .children((0..months_count).map(move |idx| {
                    let (year, month) = add_months(base.year(), base.month(), idx as i32);
                    let weeks = build_month_weeks(year, month, week_start, variable_rows);
                    let title = month_title(year, month);
                    let show_prev = idx == 0;
                    let show_next = idx + 1 == months_count;

                    let header_row = view()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .mb(px(8.))
                        .child(if show_prev {
                            view()
                                .role(AccessibilityRole::Button)
                                .focusable(true)
                                .label(local("Previous month", "上个月"))
                                .w(px(28.))
                                .h(px(28.))
                                .rounded(px(6.))
                                .items_center()
                                .justify_center()
                                .hover(|s| s.bg(theme::neutral))
                                .focus(|s| s.border_2().border_color(theme::focus))
                                .on_press(move || shift_visible_month(-1))
                                .child(crate::icon("chevronLeft").size(IconSize::Sm))
                                .into_element()
                        } else {
                            view().w(px(28.)).h(px(28.)).into_element()
                        })
                        .child(
                            crate::text(title)
                                .size(TextSize::Base)
                                .weight(TextWeight::Semibold)
                                .into_element(),
                        )
                        .child(if show_next {
                            view()
                                .role(AccessibilityRole::Button)
                                .focusable(true)
                                .label(local("Next month", "下个月"))
                                .w(px(28.))
                                .h(px(28.))
                                .rounded(px(6.))
                                .items_center()
                                .justify_center()
                                .hover(|s| s.bg(theme::neutral))
                                .focus(|s| s.border_2().border_color(theme::focus))
                                .on_press(move || shift_visible_month(1))
                                .child(crate::icon("chevronRight").size(IconSize::Sm))
                                .into_element()
                        } else {
                            view().w(px(28.)).h(px(28.)).into_element()
                        });

                    let mut weekday_row = view().flex_row().gap(px(2.)).mb(px(4.));
                    if show_weeks {
                        weekday_row = weekday_row.child(
                            view().w(px(28.)).h(px(24.)).items_center().justify_center().child(
                                crate::text(local("Wk", "周"))
                                    .size(TextSize::Small)
                                    .color(crate::TextColor::Secondary),
                            ),
                        );
                    }
                    for (short, full) in headers.iter() {
                        weekday_row = weekday_row.child(
                            view()
                                .w(px(32.))
                                .h(px(24.))
                                .items_center()
                                .justify_center()
                                .label(full.clone())
                                .child(
                                    crate::text(short.clone())
                                        .size(TextSize::Small)
                                        .color(crate::TextColor::Secondary),
                                ),
                        );
                    }

                    let grid = view().gap(px(2.)).children(weeks.into_iter().map(move |week| {
                        let mut row = view().flex_row().gap(px(2.)).items_center();
                        if show_weeks {
                            row = row.child(
                                view().w(px(28.)).h(px(32.)).items_center().justify_center().child(
                                    crate::text(week.iso_week.to_string())
                                        .size(TextSize::Small)
                                        .color(crate::TextColor::Secondary),
                                ),
                            );
                        }
                        for cell in week.days {
                            if !cell.in_month && !show_outside {
                                row = row.child(view().w(px(32.)).h(px(32.)));
                                continue;
                            }
                            let day = cell.date;
                            let in_month = cell.in_month;
                            let day_num = day.day().to_string();
                            let day_label = format_date_display(day, DateInputFormat::DateLong);
                            let is_today = day == today;

                            let disabled = move || {
                                let anchor = if props.mode.get() == CalendarMode::Range {
                                    pending_start.get()
                                } else {
                                    None
                                };
                                is_day_disabled(
                                    day,
                                    min_date(),
                                    max_date(),
                                    anchor,
                                    props.min_range_span.get(),
                                    props.max_range_span.get(),
                                )
                            };

                            let range_bounds = move || -> Option<(NaiveDate, NaiveDate)> {
                                if props.mode.get() != CalendarMode::Range {
                                    return None;
                                }
                                if let Some(anchor) = pending_start.get() {
                                    let end = hovered_day.get().unwrap_or(anchor);
                                    return Some(if anchor <= end {
                                        (anchor, end)
                                    } else {
                                        (end, anchor)
                                    });
                                }
                                if let Some(CalendarValue::Range(r)) = current_value()
                                    && let (Some(s), Some(e)) =
                                        (parse_iso_date(&r.start), parse_iso_date(&r.end))
                                {
                                    return Some(if s <= e { (s, e) } else { (e, s) });
                                }
                                None
                            };

                            let is_endpoint = move || match props.mode.get() {
                                CalendarMode::Single => match current_value() {
                                    Some(CalendarValue::Single(s)) => parse_iso_date(&s) == Some(day),
                                    _ => false,
                                },
                                CalendarMode::Range => {
                                    if let Some(anchor) = pending_start.get() {
                                        anchor == day
                                    } else if let Some((s, e)) = range_bounds() {
                                        day == s || day == e
                                    } else {
                                        false
                                    }
                                }
                            };

                            let is_in_range = move || {
                                range_bounds().is_some_and(|(s, e)| day > s && day < e)
                            };

                            let day_ref = element_ref();
                            if in_month {
                                day_refs.with(|map| {
                                    map.insert(day, day_ref);
                                });
                                if pending_focus.get_untracked() == Some(day) {
                                    pending_focus.set(None);
                                    after_answer(move || day_ref.focus());
                                }
                            }
                            row = row.child(
                                view()
                                    .element_ref(&day_ref)
                                    .role(AccessibilityRole::Button)
                                    .focusable(move || !disabled())
                                    .on_focus(move || focused_day.set(day))
                                    .label(day_label)
                                    .accessibility_state(move || AccessibilityState {
                                        selected: is_endpoint(),
                                        disabled: disabled(),
                                        ..Default::default()
                                    })
                                    .w(px(32.))
                                    .h(px(32.))
                                    .rounded(px(6.))
                                    .items_center()
                                    .justify_center()
                                    .bg(move || {
                                        if is_endpoint() {
                                            theme::accent()
                                        } else if is_in_range() {
                                            theme::info_muted()
                                        } else {
                                            AdaptiveColor::TRANSPARENT
                                        }
                                    })
                                    .style_when(move || is_today && !is_endpoint(), |s| {
                                        s.border_1().border_color(theme::accent)
                                    })
                                    .hover(move |h| {
                                        if !disabled() && !is_endpoint() {
                                            h.bg(theme::neutral)
                                        } else {
                                            h
                                        }
                                    })
                                    .focus(|s| s.border_2().border_color(theme::focus))
                                    .on_mouse_enter(move |_: &nsh_core::MouseEvent| {
                                        if pending_start.get_untracked().is_some() {
                                            hovered_day.set(Some(day));
                                        }
                                    })
                                    .on_press(move || {
                                        if !disabled() {
                                            select_day(day);
                                        }
                                    })
                                    .child(
                                        text(day_num)
                                            .text_size(px(13.))
                                            .whitespace_nowrap()
                                            .text_color(move || {
                                                if is_endpoint() {
                                                    theme::on_accent()
                                                } else if disabled() {
                                                    theme::text_disabled()
                                                } else if !in_month {
                                                    theme::secondary_foreground()
                                                } else {
                                                    theme::foreground()
                                                }
                                            }),
                                    ),
                            );
                        }
                        row
                    }));

                    view()
                        .child(header_row)
                        .child(weekday_row)
                        .child(grid)
                }))
        }))
}

/// Compact intrinsic width of a Calendar (including Popover's 2pt border when padding is 0).
pub(crate) fn intrinsic_width(months: u32, has_week_numbers: bool) -> Points {
    let count = months.clamp(1, 2) as f32;
    let month_w = 7. * 32. + 6. * 2. + if has_week_numbers { 30. } else { 0. };
    let total = count * month_w + (count - 1.) * 16. + 24. + 2.;
    px(total)
}

/// Drop a 2-month calendar popover to 1 month when the viewport cannot fit two months cleanly.
pub(crate) fn responsive_months(requested: u32, has_week_numbers: bool) -> u32 {
    let requested = requested.clamp(1, 2);
    if requested > 1 && intrinsic_width(2, has_week_numbers).0 + 16. > window().width.0 {
        1
    } else {
        requested
    }
}
