//! Single-date and date-range month calendar grid with APG roving keyboard navigation.
use super::callback::UiCommand;
use super::control_ref::ControlRef;
use super::date_time_core::{
    ControlledState, ControlledValue, DateConstraint, DateInputFormat, DateRange, DayOfWeek,
    add_months, build_month_weeks, clamp_date, date_passes_constraints, format_date_display,
    format_iso_date, is_day_disabled, month_title, parse_iso_date, shift_months, today_date,
    weekday_headers,
};
use super::field::{accent_muted, effective_rtl, inline_row, local};
use super::interaction::{self, FocusRingTone, InteractiveChromeOptions};
use crate::{IconSize, TextSize, TextWeight, theme};
use chrono::{Datelike, Duration, NaiveDate};
use nsh_core::{
    AccessibilityCurrent,
    element::{JsHost, JsIn, JsOwned, JsValue, PropError, TsTypes, announce_for_accessibility, spawn},
    keymap::Keystroke,
    prelude::*,
};
use std::collections::{HashMap, HashSet};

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

impl From<CalendarValue> for ControlledValue<CalendarValue> {
    fn from(value: CalendarValue) -> Self {
        Self::Controlled(Some(value))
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
    #[prop(default)]
    pub value: Prop<ControlledValue<CalendarValue>>,
    pub default_value: Prop<Option<CalendarValue>>,
    #[prop(default = 1u32)]
    pub number_of_months: Prop<u32>,
    pub min: Prop<Option<SharedString>>,
    pub max: Prop<Option<SharedString>>,
    /// Custom date constraint functions. A date is disabled if any predicate returns `false`.
    #[prop(default)]
    pub date_constraints: Prop<Vec<DateConstraint>>,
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

fn emphasized_border() -> AdaptiveColor {
    theme::adaptive(
        "astryx-border-emphasized",
        AdaptiveColor::rgb(0xd4d4d4, 0x525252),
    )
}

fn overlay_hover_fill() -> AdaptiveColor {
    theme::button_hover(AdaptiveColor::TRANSPARENT)
}

fn grid_key_capture(capture_escape: bool) -> KeyCapture {
    let mut keys: Vec<Keystroke> = [
        "left",
        "right",
        "up",
        "down",
        "home",
        "end",
        "ctrl+home",
        "ctrl+end",
        "cmd+home",
        "cmd+end",
        "pageup",
        "pagedown",
        "shift+pageup",
        "shift+pagedown",
        "space",
        "enter",
    ]
    .into_iter()
    .map(|key| Keystroke::parse_with(key, false).expect("valid calendar key"))
    .collect();
    if capture_escape {
        keys.push(Keystroke::parse_with("escape", false).expect("valid escape key"));
    }
    KeyCapture::keys(keys)
}

fn month_in_bounds(year: i32, month: u32, min: Option<NaiveDate>, max: Option<NaiveDate>) -> bool {
    if let Some(lo) = min
        && (year, month) < (lo.year(), lo.month())
    {
        return false;
    }
    if let Some(hi) = max
        && (year, month) > (hi.year(), hi.month())
    {
        return false;
    }
    true
}

fn days_in_month(year: i32, month: u32) -> u32 {
    let (ny, nm) = add_months(year, month, 1);
    let next_first = NaiveDate::from_ymd_opt(ny, nm, 1).expect("valid next month");
    (next_first - Duration::days(1)).day()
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

    let controlled = ControlledState::new(props.value, props.default_value, || {});
    let current_value = move || controlled.get();

    let pending_start = signal(Option::<NaiveDate>::None);
    let hovered_day = signal(Option::<NaiveDate>::None);
    let constraint_disabled = signal(HashSet::<NaiveDate>::new());
    let constraint_gen = stored(0u64);

    let seed = initial_anchor_date(
        props.focus_date.get_untracked(),
        props
            .value
            .get_untracked()
            .into_option()
            .or_else(|| props.default_value.get_untracked()),
        min_date(),
        max_date(),
    );
    let visible_date = signal(seed);
    let focused_day = signal(seed);
    let day_refs = stored(HashMap::<NaiveDate, ElementRef>::new());
    let pending_focus = signal(None::<NaiveDate>);
    let grid_has_focus = signal(false);

    let focus_date_sync_init = stored(false);
    effect(move || {
        let next = props.focus_date.get().as_deref().and_then(parse_iso_date);
        let is_first = !focus_date_sync_init.replace(true);
        if !is_first
            && let Some(date) = next
            && pending_focus.get_untracked().is_none()
        {
            focused_day.set(date);
        }
    });

    let effective_visible = move || {
        props
            .focus_date
            .get()
            .as_deref()
            .and_then(parse_iso_date)
            .unwrap_or_else(|| visible_date.get())
    };

    let announced_month = stored(None::<SharedString>);
    effect(move || {
        let base = effective_visible();
        let count = props.number_of_months.get().clamp(1, 2);
        let mut label = String::new();
        for idx in 0..count {
            let (year, month) = add_months(base.year(), base.month(), idx as i32);
            if idx > 0 {
                label.push_str(" – ");
            }
            label.push_str(&month_title(year, month));
        }
        let label: SharedString = label.into();
        if let Some(previous) = announced_month.get()
            && previous != label
        {
            announce_for_accessibility(label.to_string());
        }
        announced_month.replace(Some(label));
    });

    let is_blocked_untracked = move |day: NaiveDate| -> bool {
        let anchor = if props.mode.get_untracked() == CalendarMode::Range {
            pending_start.get_untracked()
        } else {
            None
        };
        is_day_disabled(
            day,
            props.min.get_untracked().as_deref().and_then(parse_iso_date),
            props.max.get_untracked().as_deref().and_then(parse_iso_date),
            anchor,
            props.min_range_span.get_untracked(),
            props.max_range_span.get_untracked(),
        ) || constraint_disabled.get_untracked().contains(&day)
    };

    let first_available_in_month = move |year: i32, month: u32| -> Option<NaiveDate> {
        let count = days_in_month(year, month);
        (1..=count)
            .filter_map(|d| NaiveDate::from_ymd_opt(year, month, d))
            .find(|&day| !is_blocked_untracked(day))
    };

    // Evaluate `dateConstraints` reactively for all days visible in the current month pane(s).
    effect(move || {
        let constraints = props.date_constraints.get();
        let base = effective_visible();
        let months_count = props.number_of_months.get().clamp(1, 2);
        let week_start = props.week_starts_on.get().index();
        let variable_rows = props.has_variable_row_count.get();

        let next_gen = constraint_gen.with(|g| {
            *g += 1;
            *g
        });
        if constraints.is_empty() {
            if !constraint_disabled.get_untracked().is_empty() {
                constraint_disabled.set(HashSet::new());
            }
            return;
        }

        let mut days = Vec::new();
        let mut seen = HashSet::new();
        for idx in 0..months_count {
            let (year, month) = add_months(base.year(), base.month(), idx as i32);
            for week in build_month_weeks(year, month, week_start, variable_rows) {
                for cell in week.days {
                    if seen.insert(cell.date) {
                        days.push(cell.date);
                    }
                }
            }
        }

        spawn(async move {
            let mut blocked = HashSet::new();
            for day in days {
                if !date_passes_constraints(&constraints, day).await {
                    blocked.insert(day);
                }
            }
            if constraint_gen.get() == next_gen {
                constraint_disabled.set(blocked.clone());
                let cur = focused_day.get_untracked();
                if blocked.contains(&cur)
                    && let Some(fallback) = first_available_in_month(cur.year(), cur.month())
                {
                    focused_day.set(fallback);
                    if grid_has_focus.get_untracked()
                        && let Some(target) = day_refs.with(|map| map.get(&fallback).copied())
                    {
                        after_answer(move || target.focus());
                    }
                }
            }
        });
    });

    let is_blocked = move |day: NaiveDate| -> bool {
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
        ) || constraint_disabled.with(|set| set.contains(&day))
    };

    let navigate_to = move |target: NaiveDate| {
        visible_date.set(target);
        if props.focus_date.get_untracked().is_none() {
            focused_day.set(target);
        }
        cx.emit(CalendarEvent::FocusDateChange(format_iso_date(target)));
    };

    let commands = UiCommand::<NaiveDate>::new(navigate_to);
    ControlRef::install(props.handle_ref, move || CalendarHandle {
        commands: commands.clone(),
    });

    let commit_day = move |day: NaiveDate| {
        focused_day.set(day);
        if let Some(target) = day_refs.with(|map| map.get(&day).copied()) {
            after_answer(move || target.focus());
        }
        match props.mode.get_untracked() {
            CalendarMode::Single => {
                let next = CalendarValue::Single(format_iso_date(day));
                controlled.commit_internal(Some(next.clone()));
                cx.emit(CalendarEvent::Change(next));
            }
            CalendarMode::Range => {
                if let Some(start) = pending_start.get_untracked() {
                    if day == start {
                        let min_span = props.min_range_span.get_untracked().unwrap_or(1);
                        let date_label = format_date_display(day, DateInputFormat::DateLong);
                        if min_span <= 1 {
                            let iso = format_iso_date(day);
                            let next = CalendarValue::Range(DateRange {
                                start: iso.clone(),
                                end: iso,
                            });
                            pending_start.set(None);
                            hovered_day.set(None);
                            controlled.commit_internal(Some(next.clone()));
                            cx.emit(CalendarEvent::Change(next));
                            announce_for_accessibility(
                                super::i18n::translate_key_with(
                                    "@astryx.calendar.rangeCompleteAnnounce",
                                    "Selected range: {start} to {end}.",
                                    "已选范围：{start} 至 {end}。",
                                    &[("start", date_label.as_str()), ("end", date_label.as_str())],
                                )
                                .to_string(),
                            );
                        } else {
                            pending_start.set(None);
                            hovered_day.set(None);
                            announce_for_accessibility(
                                super::i18n::translate_key_with(
                                    "@astryx.calendar.rangeClearedAnnounce",
                                    "Cleared start date {date}. Select a start date.",
                                    "已清除开始日期 {date}。请选择开始日期。",
                                    &[("date", date_label.as_str())],
                                )
                                .to_string(),
                            );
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
                        controlled.commit_internal(Some(next.clone()));
                        cx.emit(CalendarEvent::Change(next));
                        let start_label = format_date_display(lo, DateInputFormat::DateLong);
                        let end_label = format_date_display(hi, DateInputFormat::DateLong);
                        announce_for_accessibility(
                            super::i18n::translate_key_with(
                                "@astryx.calendar.rangeCompleteAnnounce",
                                "Selected range: {start} to {end}.",
                                "已选范围：{start} 至 {end}。",
                                &[
                                    ("start", start_label.as_str()),
                                    ("end", end_label.as_str()),
                                ],
                            )
                            .to_string(),
                        );
                    }
                } else {
                    pending_start.set(Some(day));
                    let date_label = format_date_display(day, DateInputFormat::DateLong);
                    announce_for_accessibility(
                        super::i18n::translate_key_with(
                            "@astryx.calendar.rangeStartAnnounce",
                            "Start date {date}. Select an end date.",
                            "开始日期 {date}。请选择结束日期。",
                            &[("date", date_label.as_str())],
                        )
                        .to_string(),
                    );
                }
            }
        }
    };

    let select_day = move |day: NaiveDate, in_month: bool| {
        if !in_month || is_blocked_untracked(day) {
            return;
        }
        let constraints = props.date_constraints.get_untracked();
        if constraints.is_empty() {
            commit_day(day);
            return;
        }
        spawn(async move {
            if date_passes_constraints(&constraints, day).await && !is_blocked_untracked(day) {
                commit_day(day);
            }
        });
    };

    let move_focus = move |raw_target: NaiveDate, step_days: Option<i64>| {
        let mut next = raw_target;
        if let Some(step) = step_days {
            let mut hops = 0;
            while is_blocked_untracked(next) && hops < 31 {
                next += Duration::days(step);
                hops += 1;
            }
            if is_blocked_untracked(next) {
                return;
            }
        } else {
            let min = props.min.get_untracked().as_deref().and_then(parse_iso_date);
            let max = props.max.get_untracked().as_deref().and_then(parse_iso_date);
            if !month_in_bounds(next.year(), next.month(), min, max) {
                let clamped = clamp_date(next, min, max);
                if clamped == focused_day.get_untracked() {
                    return;
                }
                next = clamped;
            }
            if is_blocked_untracked(next) {
                let Some(fallback) = first_available_in_month(next.year(), next.month()) else {
                    return;
                };
                next = fallback;
            }
        }

        let base = effective_visible();
        let months = props.number_of_months.get_untracked().clamp(1, 2) as i32;
        let (end_y, end_m) = add_months(base.year(), base.month(), months - 1);
        let before_start = (next.year(), next.month()) < (base.year(), base.month());
        let after_end = (next.year(), next.month()) > (end_y, end_m);
        if before_start || after_end {
            let next_visible = if after_end && months > 1 {
                let (vy, vm) = add_months(next.year(), next.month(), -(months - 1));
                NaiveDate::from_ymd_opt(vy, vm, 1).unwrap_or(next)
            } else {
                next
            };
            pending_focus.set(Some(next));
            if props.focus_date.get_untracked().is_none() {
                visible_date.set(next_visible);
                focused_day.set(next);
            }
            cx.emit(CalendarEvent::FocusDateChange(format_iso_date(next_visible)));
        } else {
            pending_focus.set(None);
            focused_day.set(next);
            if let Some(target) = day_refs.with(|map| map.get(&next).copied()) {
                after_answer(move || target.focus());
            } else {
                pending_focus.set(Some(next));
            }
        }
    };

    let can_navigate_prev = move || {
        let base = effective_visible();
        let (py, pm) = add_months(base.year(), base.month(), -1);
        month_in_bounds(py, pm, min_date(), max_date())
    };
    let can_navigate_next = move || {
        let base = effective_visible();
        let months = props.number_of_months.get().clamp(1, 2) as i32;
        let (ey, em) = add_months(base.year(), base.month(), months - 1);
        let (ny, nm) = add_months(ey, em, 1);
        month_in_bounds(ny, nm, min_date(), max_date())
    };

    let shift_visible_month = move |delta: i32| {
        if (delta < 0 && !can_navigate_prev()) || (delta > 0 && !can_navigate_next()) {
            return;
        }
        let base = effective_visible();
        let (ny, nm) = add_months(base.year(), base.month(), delta);
        if let Some(first) = NaiveDate::from_ymd_opt(ny, nm, 1) {
            let target = first_available_in_month(ny, nm).unwrap_or(first);
            visible_date.set(first);
            if props.focus_date.get_untracked().is_none() {
                focused_day.set(target);
            }
            cx.emit(CalendarEvent::FocusDateChange(format_iso_date(first)));
        }
    };

    let today = today_date();

    view()
        .role(AccessibilityRole::Group)
        .label(local("Calendar", "日历"))
        .w(move || {
            intrinsic_content_width(props.number_of_months.get(), props.has_week_numbers.get())
        })
        .max_w(relative(1.))
        .app_class(props.class_name)
        .inline_style(props.style)
        .text_color(theme::foreground)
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
                .style_with(move |s| inline_row(s, effective_rtl()))
                .flex_wrap()
                .gap(px(16.))
                .children((0..months_count).map(move |idx| {
                    let (year, month) = add_months(base.year(), base.month(), idx as i32);
                    let weeks = build_month_weeks(year, month, week_start, variable_rows);
                    let title = month_title(year, month);
                    let show_prev = idx == 0;
                    let show_next = idx + 1 == months_count;
                    let month_days: Vec<NaiveDate> = weeks
                        .iter()
                        .flat_map(|w| w.days.iter())
                        .filter(|c| c.in_month)
                        .map(|c| c.date)
                        .collect();

                    // APG roving tabindex: exactly one enabled in-month day is tabbable per month grid.
                    let month_days_for_stop = month_days.clone();
                    let tab_stop_day = computed(move || -> Option<NaiveDate> {
                        let f = focused_day.get();
                        if f.year() == year && f.month() == month && !is_blocked(f) {
                            return Some(f);
                        }
                        match current_value() {
                            Some(CalendarValue::Single(s)) => {
                                if let Some(d) = parse_iso_date(&s)
                                    && d.year() == year
                                    && d.month() == month
                                    && !is_blocked(d)
                                {
                                    return Some(d);
                                }
                            }
                            Some(CalendarValue::Range(r)) => {
                                if let Some(d) = parse_iso_date(&r.start)
                                    && d.year() == year
                                    && d.month() == month
                                    && !is_blocked(d)
                                {
                                    return Some(d);
                                }
                            }
                            None => {}
                        }
                        if today.year() == year && today.month() == month && !is_blocked(today) {
                            return Some(today);
                        }
                        month_days_for_stop
                            .iter()
                            .copied()
                            .find(|&d| !is_blocked(d))
                    });

                    let prev_btn = if show_prev {
                        interaction::interactive_chrome(
                            view()
                                .role(AccessibilityRole::Button)
                                .disabled(move || !can_navigate_prev())
                                .focusable(can_navigate_prev)
                                .label(local("Previous month", "上个月"))
                                .w(px(28.))
                                .h(px(28.))
                                .rounded(theme::radius_element)
                                .items_center()
                                .justify_center()
                                .opacity(move || if can_navigate_prev() { 1.0_f32 } else { 0.3_f32 })
                                .style_with(|s| {
                                    theme::transition_colors(s, theme::MotionSpec::FAST)
                                })
                                .on_press(move || shift_visible_month(-1))
                                .child(
                                    crate::icon(move || {
                                        SharedString::from(if effective_rtl() {
                                            "chevronRight"
                                        } else {
                                            "chevronLeft"
                                        })
                                    })
                                    .size(IconSize::Sm),
                                ),
                            can_navigate_prev,
                            interaction::transparent_fill,
                            InteractiveChromeOptions::default(),
                        )
                        .into_element()
                    } else {
                        view().w(px(28.)).h(px(28.)).into_element()
                    };

                    let next_btn = if show_next {
                        interaction::interactive_chrome(
                            view()
                                .role(AccessibilityRole::Button)
                                .disabled(move || !can_navigate_next())
                                .focusable(can_navigate_next)
                                .label(local("Next month", "下个月"))
                                .w(px(28.))
                                .h(px(28.))
                                .rounded(theme::radius_element)
                                .items_center()
                                .justify_center()
                                .opacity(move || if can_navigate_next() { 1.0_f32 } else { 0.3_f32 })
                                .style_with(|s| {
                                    theme::transition_colors(s, theme::MotionSpec::FAST)
                                })
                                .on_press(move || shift_visible_month(1))
                                .child(
                                    crate::icon(move || {
                                        SharedString::from(if effective_rtl() {
                                            "chevronLeft"
                                        } else {
                                            "chevronRight"
                                        })
                                    })
                                    .size(IconSize::Sm),
                                ),
                            can_navigate_next,
                            interaction::transparent_fill,
                            InteractiveChromeOptions::default(),
                        )
                        .into_element()
                    } else {
                        view().w(px(28.)).h(px(28.)).into_element()
                    };

                    let header_row = view()
                        .style_with(move |s| inline_row(s, effective_rtl()))
                        .items_center()
                        .justify_between()
                        .gap(px(8.))
                        .mb(px(8.))
                        .child(prev_btn)
                        .child(
                            crate::text(title.clone())
                                .size(TextSize::Base)
                                .weight(TextWeight::Semibold)
                                .into_element(),
                        )
                        .child(next_btn);

                    let mut weekday_row = view()
                        .role(AccessibilityRole::Row)
                        .style_with(move |s| inline_row(s, effective_rtl()))
                        .mb(px(4.));
                    if show_weeks {
                        weekday_row = weekday_row.child(
                            view()
                                .role(AccessibilityRole::ColumnHeader)
                                .label(local("Week", "周"))
                                .w(px(32.))
                                .h(px(28.))
                                .items_center()
                                .justify_center()
                                .child(
                                    crate::text(local("Wk", "周"))
                                        .size(TextSize::Small)
                                        .color(crate::TextColor::Secondary),
                                ),
                        );
                    }
                    for (short, full) in headers.iter() {
                        weekday_row = weekday_row.child(
                            view()
                                .role(AccessibilityRole::ColumnHeader)
                                .w(px(32.))
                                .h(px(28.))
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

                    let grid_rows = weeks.into_iter().map(move |week| {
                        let week_days = week.days;
                        let mut row = view()
                            .role(AccessibilityRole::Row)
                            .style_with(move |s| inline_row(s, effective_rtl()))
                            .items_center();
                        if show_weeks {
                            row = row.child(
                                view()
                                    .role(AccessibilityRole::Cell)
                                    .w(px(32.))
                                    .h(px(32.))
                                    .items_center()
                                    .justify_center()
                                    .child(
                                        crate::text(week.iso_week.to_string())
                                            .size(TextSize::Small)
                                            .color(crate::TextColor::Secondary),
                                    ),
                            );
                        }
                        for (day_idx, cell) in week_days.iter().copied().enumerate() {
                            if !cell.in_month && !show_outside {
                                row = row.child(
                                    view()
                                        .role(AccessibilityRole::Cell)
                                        .w(px(32.))
                                        .h(px(32.)),
                                );
                                continue;
                            }
                            let day = cell.date;
                            let in_month = cell.in_month;
                            let day_num = day.day().to_string();
                            let date_label = format_date_display(day, DateInputFormat::DateLong);
                            let is_today = in_month && day == today;

                            let disabled = move || is_blocked(day);
                            let effectively_disabled = move || !in_month || disabled();

                            // Committed range bounds (in-progress anchor is a 1-day committed anchor).
                            let committed_range = move || -> Option<(NaiveDate, NaiveDate)> {
                                if props.mode.get() != CalendarMode::Range {
                                    return None;
                                }
                                if let Some(anchor) = pending_start.get() {
                                    return Some((anchor, anchor));
                                }
                                if let Some(CalendarValue::Range(r)) = current_value()
                                    && let (Some(s), Some(e)) =
                                        (parse_iso_date(&r.start), parse_iso_date(&r.end))
                                {
                                    return Some(if s <= e { (s, e) } else { (e, s) });
                                }
                                None
                            };

                            // Hover preview range bounds during in-progress range selection.
                            let preview_range = move || -> Option<(NaiveDate, NaiveDate)> {
                                if props.mode.get() != CalendarMode::Range {
                                    return None;
                                }
                                let anchor = pending_start.get()?;
                                let hover = hovered_day.get()?;
                                if hover == anchor {
                                    return None;
                                }
                                Some(if anchor < hover {
                                    (anchor, hover)
                                } else {
                                    (hover, anchor)
                                })
                            };

                            let is_single_selected = move || {
                                in_month
                                    && props.mode.get() == CalendarMode::Single
                                    && match current_value() {
                                        Some(CalendarValue::Single(s)) => {
                                            parse_iso_date(&s) == Some(day)
                                        }
                                        _ => false,
                                    }
                            };

                            let is_range_start = move || {
                                in_month
                                    && committed_range().is_some_and(|(s, _)| day == s)
                            };
                            let is_range_end = move || {
                                in_month
                                    && committed_range().is_some_and(|(_, e)| day == e)
                            };
                            let is_in_range = move || {
                                in_month
                                    && !disabled()
                                    && committed_range().is_some_and(|(s, e)| day >= s && day <= e)
                            };
                            let day_label = move || -> SharedString {
                                if is_single_selected() {
                                    super::i18n::translate_key_with(
                                        "@astryx.calendar.daySelected",
                                        "{date}, selected",
                                        "{date}，已选择",
                                        &[("date", date_label.as_str())],
                                    )
                                } else if is_range_start() && is_range_end() {
                                    if pending_start.get().is_some() {
                                        super::i18n::translate_key_with(
                                            "@astryx.calendar.dayRangeStart",
                                            "{date}, range start",
                                            "{date}，范围开始",
                                            &[("date", date_label.as_str())],
                                        )
                                    } else {
                                        super::i18n::translate_key_with(
                                            "@astryx.calendar.dayRangeStartAndEnd",
                                            "{date}, range start and range end",
                                            "{date}，范围开始及结束",
                                            &[("date", date_label.as_str())],
                                        )
                                    }
                                } else if is_range_start() {
                                    super::i18n::translate_key_with(
                                        "@astryx.calendar.dayRangeStart",
                                        "{date}, range start",
                                        "{date}，范围开始",
                                        &[("date", date_label.as_str())],
                                    )
                                } else if is_range_end() {
                                    super::i18n::translate_key_with(
                                        "@astryx.calendar.dayRangeEnd",
                                        "{date}, range end",
                                        "{date}，范围结束",
                                        &[("date", date_label.as_str())],
                                    )
                                } else if is_in_range() {
                                    super::i18n::translate_key_with(
                                        "@astryx.calendar.dayInRange",
                                        "{date}, in range",
                                        "{date}，范围内",
                                        &[("date", date_label.as_str())],
                                    )
                                } else {
                                    date_label.clone().into()
                                }
                            };
                            let is_endpoint = move || {
                                is_single_selected() || is_range_start() || is_range_end()
                            };

                            let is_preview_start = move || {
                                in_month
                                    && preview_range().is_some_and(|(s, _)| day == s)
                            };
                            let is_preview_end = move || {
                                in_month
                                    && preview_range().is_some_and(|(_, e)| day == e)
                            };
                            let is_in_preview = move || {
                                in_month
                                    && !disabled()
                                    && preview_range().is_some_and(|(s, e)| day >= s && day <= e)
                            };

                            let prev_cell = (day_idx > 0).then(|| week_days[day_idx - 1]);
                            let next_cell = (day_idx < 6).then(|| week_days[day_idx + 1]);

                            let cell_in_range = move |c: Option<super::date_time_core::CalendarCell>| {
                                let Some(c) = c else {
                                    return false;
                                };
                                c.in_month
                                    && !is_blocked(c.date)
                                    && committed_range()
                                        .is_some_and(|(s, e)| c.date >= s && c.date <= e)
                            };
                            let cell_in_preview =
                                move |c: Option<super::date_time_core::CalendarCell>| {
                                    let Some(c) = c else {
                                        return false;
                                    };
                                    c.in_month
                                        && !is_blocked(c.date)
                                        && preview_range()
                                            .is_some_and(|(s, e)| c.date >= s && c.date <= e)
                                };

                            let range_round_start = move || {
                                is_range_start() || day_idx == 0 || !cell_in_range(prev_cell)
                            };
                            let range_round_end = move || {
                                is_range_end() || day_idx == 6 || !cell_in_range(next_cell)
                            };

                            let preview_round_start = move || {
                                is_preview_start() || day_idx == 0 || !cell_in_preview(prev_cell)
                            };
                            let preview_round_end = move || {
                                is_preview_end() || day_idx == 6 || !cell_in_preview(next_cell)
                            };

                            let day_ref = element_ref();
                            let day_hovered = signal(false);
                            if in_month {
                                day_refs.with(|map| {
                                    map.insert(day, day_ref);
                                });
                                if pending_focus.get_untracked() == Some(day) {
                                    pending_focus.set(None);
                                    focused_day.set(day);
                                    after_answer(move || day_ref.focus());
                                }
                            }

                            let range_round_left = move || {
                                if effective_rtl() {
                                    range_round_end()
                                } else {
                                    range_round_start()
                                }
                            };
                            let range_round_right = move || {
                                if effective_rtl() {
                                    range_round_start()
                                } else {
                                    range_round_end()
                                }
                            };
                            let range_band = when(is_in_range, move || {
                                view()
                                    .absolute()
                                    .top(px(2.))
                                    .bottom(px(2.))
                                    .left(move || if range_round_left() { px(2.) } else { px(0.) })
                                    .right(move || if range_round_right() { px(2.) } else { px(0.) })
                                    .bg(accent_muted)
                                    .rounded_l(move || {
                                        if range_round_left() {
                                            theme::radius_full()
                                        } else {
                                            px(0.)
                                        }
                                    })
                                    .rounded_r(move || {
                                        if range_round_right() {
                                            theme::radius_full()
                                        } else {
                                            px(0.)
                                        }
                                    })
                            });

                            let preview_round_left = move || {
                                if effective_rtl() {
                                    preview_round_end()
                                } else {
                                    preview_round_start()
                                }
                            };
                            let preview_round_right = move || {
                                if effective_rtl() {
                                    preview_round_start()
                                } else {
                                    preview_round_end()
                                }
                            };
                            let preview_band = when(is_in_preview, move || {
                                view()
                                    .absolute()
                                    .top(px(2.))
                                    .bottom(px(2.))
                                    .left(move || if preview_round_left() { px(2.) } else { px(0.) })
                                    .right(move || if preview_round_right() { px(2.) } else { px(0.) })
                                    .bg(overlay_hover_fill)
                                    .rounded_l(move || {
                                        if preview_round_left() {
                                            theme::radius_full()
                                        } else {
                                            px(0.)
                                        }
                                    })
                                    .rounded_r(move || {
                                        if preview_round_right() {
                                            theme::radius_full()
                                        } else {
                                            px(0.)
                                        }
                                    })
                            });

                            let day_button = interaction::interactive_cursor(
                                view()
                                    .element_ref(&day_ref)
                                    .role(AccessibilityRole::Button)
                                    .disabled(effectively_disabled)
                                    .focusable(move || {
                                        in_month
                                            && !disabled()
                                            && tab_stop_day.get() == Some(day)
                                    })
                                    .on_focus(move || {
                                        if in_month {
                                            grid_has_focus.set(true);
                                            pending_focus.set(None);
                                            focused_day.set(day);
                                        }
                                    })
                                    .on_blur(move || {
                                        grid_has_focus.set(false);
                                        after_answer(move || {
                                            if !grid_has_focus.get_untracked() {
                                                pending_focus.set(None);
                                            }
                                        });
                                    })
                                    .label(move || day_label())
                                    .accessibility_state(move || AccessibilityState {
                                        current: is_today.then_some(AccessibilityCurrent::Date),
                                        ..Default::default()
                                    })
                                    .relative()
                                    .z_index(1)
                                    .w(px(28.))
                                    .h(px(28.))
                                    .rounded(theme::radius_full)
                                    .items_center()
                                    .justify_center()
                                    .style_with(|s| {
                                        theme::transition_colors(s, theme::MotionSpec::FAST)
                                    })
                                    .bg(move || {
                                        if is_endpoint() {
                                            theme::accent()
                                        } else {
                                            AdaptiveColor::TRANSPARENT
                                        }
                                    })
                                    .style_when(
                                        move || is_today && !is_single_selected(),
                                        move |s| {
                                            s.inset_ring(px(1.)).inset_ring_color(move || {
                                                if is_in_range() {
                                                    theme::foreground()
                                                } else {
                                                    emphasized_border()
                                                }
                                            })
                                        },
                                    )
                                    .opacity(move || {
                                        if disabled() {
                                            0.3_f32
                                        } else if !in_month {
                                            0.5_f32
                                        } else {
                                            1.0_f32
                                        }
                                    })
                                    .hover(move |s| {
                                        s.bg(move || {
                                            if effectively_disabled() {
                                                AdaptiveColor::TRANSPARENT
                                            } else if is_endpoint() {
                                                theme::button_hover(theme::accent())
                                            } else {
                                                overlay_hover_fill()
                                            }
                                        })
                                    })
                                    .focus_visible(|s| {
                                        interaction::focus_ring_style(s, FocusRingTone::Accent)
                                    })
                                    .on_mouse_enter(move |_: &nsh_core::MouseEvent| {
                                        if !effectively_disabled() {
                                            day_hovered.set(true);
                                            if pending_start.get_untracked().is_some() {
                                                hovered_day.set(Some(day));
                                            }
                                        }
                                    })
                                    .on_mouse_leave(move |_: &nsh_core::MouseEvent| {
                                        day_hovered.set(false);
                                        if hovered_day.get_untracked() == Some(day) {
                                            hovered_day.set(None);
                                        }
                                    })
                                    .on_press(move || {
                                        select_day(day, in_month);
                                    })
                                    .child(
                                        text(day_num)
                                            .text_size(px(14.))
                                            .whitespace_nowrap()
                                            .style_with(move |s| {
                                                let emphasized = !effectively_disabled()
                                                    && (is_endpoint()
                                                        || is_in_range()
                                                        || day_hovered.get());
                                                s.font_weight(if emphasized {
                                                    FontWeight::SEMIBOLD
                                                } else {
                                                    FontWeight::NORMAL
                                                })
                                            })
                                            .text_color(move || {
                                                if is_endpoint() {
                                                    theme::on_accent()
                                                } else if effectively_disabled() {
                                                    if !in_month {
                                                        theme::secondary_foreground()
                                                    } else {
                                                        theme::foreground()
                                                    }
                                                } else if is_in_range() || day_hovered.get() {
                                                    theme::foreground()
                                                } else {
                                                    theme::secondary_foreground()
                                                }
                                            }),
                                    ),
                                move || !effectively_disabled(),
                            );

                            row = row.child(
                                view()
                                    .role(AccessibilityRole::Cell)
                                    .accessibility_state(move || AccessibilityState {
                                        selected: is_endpoint() || is_in_range(),
                                        ..Default::default()
                                    })
                                    .relative()
                                    .w(px(32.))
                                    .h(px(32.))
                                    .p(px(2.))
                                    .items_center()
                                    .justify_center()
                                    .child(range_band)
                                    .child(preview_band)
                                    .child(day_button),
                            );
                        }
                        row
                    });

                    let grid = view()
                        .role(AccessibilityRole::Grid)
                        .label(title)
                        .capture_keys(move || grid_key_capture(pending_start.get().is_some()))
                        .on_mouse_leave(move |_: &nsh_core::MouseEvent| {
                            if hovered_day.get_untracked().is_some() {
                                hovered_day.set(None);
                            }
                        })
                        .on_key_down(move |key: &KeyEvent| {
                            let cur = focused_day.get_untracked();
                            let rtl = effective_rtl();
                            match key.key.as_ref() {
                                "ArrowLeft" | "left" => {
                                    let step = if rtl { 1 } else { -1 };
                                    move_focus(cur + Duration::days(step), Some(step));
                                }
                                "ArrowRight" | "right" => {
                                    let step = if rtl { -1 } else { 1 };
                                    move_focus(cur + Duration::days(step), Some(step));
                                }
                                "ArrowUp" | "up" => move_focus(cur - Duration::days(7), Some(-7)),
                                "ArrowDown" | "down" => {
                                    move_focus(cur + Duration::days(7), Some(7))
                                }
                                "Home" | "home" => {
                                    if key.modifiers.ctrl || key.modifiers.cmd {
                                        let count = days_in_month(year, month);
                                        if let Some(target) = (1..=count)
                                            .filter_map(|d| NaiveDate::from_ymd_opt(year, month, d))
                                            .find(|&d| !is_blocked_untracked(d))
                                        {
                                            move_focus(target, None);
                                        }
                                    } else {
                                        let ws = props.week_starts_on.get_untracked().index() as i64;
                                        let dow = cur.weekday().num_days_from_sunday() as i64;
                                        let delta = (dow - ws).rem_euclid(7);
                                        let week_start_day = cur - Duration::days(delta);
                                        let month_first =
                                            NaiveDate::from_ymd_opt(cur.year(), cur.month(), 1)
                                                .unwrap_or(cur);
                                        let mut target = week_start_day.max(month_first);
                                        while target <= cur && is_blocked_untracked(target) {
                                            target += Duration::days(1);
                                        }
                                        if !is_blocked_untracked(target) {
                                            move_focus(target, Some(1));
                                        }
                                    }
                                }
                                "End" | "end" => {
                                    if key.modifiers.ctrl || key.modifiers.cmd {
                                        let count = days_in_month(year, month);
                                        if let Some(target) = (1..=count)
                                            .rev()
                                            .filter_map(|d| NaiveDate::from_ymd_opt(year, month, d))
                                            .find(|&d| !is_blocked_untracked(d))
                                        {
                                            move_focus(target, None);
                                        }
                                    } else {
                                        let ws = props.week_starts_on.get_untracked().index() as i64;
                                        let dow = cur.weekday().num_days_from_sunday() as i64;
                                        let delta = 6 - (dow - ws).rem_euclid(7);
                                        let week_end_day = cur + Duration::days(delta);
                                        let month_last = NaiveDate::from_ymd_opt(
                                            cur.year(),
                                            cur.month(),
                                            days_in_month(cur.year(), cur.month()),
                                        )
                                        .unwrap_or(cur);
                                        let mut target = week_end_day.min(month_last);
                                        while target >= cur && is_blocked_untracked(target) {
                                            target -= Duration::days(1);
                                        }
                                        if !is_blocked_untracked(target) {
                                            move_focus(target, Some(-1));
                                        }
                                    }
                                }
                                "PageUp" | "pageup" => {
                                    let delta = if key.modifiers.shift { -12 } else { -1 };
                                    move_focus(shift_months(cur, delta), None);
                                }
                                "PageDown" | "pagedown" => {
                                    let delta = if key.modifiers.shift { 12 } else { 1 };
                                    move_focus(shift_months(cur, delta), None);
                                }
                                "Escape" | "escape" => {
                                    if pending_start.get_untracked().is_some() {
                                        pending_start.set(None);
                                        hovered_day.set(None);
                                    }
                                }
                                "Enter" | "enter" | "return" | " " | "space" => {
                                    if !key.repeat
                                        && day_refs.with(|map| map.contains_key(&cur))
                                    {
                                        select_day(cur, true);
                                    }
                                }
                                _ => {}
                            }
                        })
                        .child(weekday_row)
                        .children(grid_rows);

                    view().child(header_row).child(grid)
                }))
        }))
}

/// Content width of a standalone Calendar (without Popover padding/border).
pub(crate) fn intrinsic_content_width(months: u32, has_week_numbers: bool) -> Points {
    let count = months.clamp(1, 2) as f32;
    let month_w = 7. * 32. + if has_week_numbers { 32. } else { 0. };
    let total = count * month_w + (count - 1.) * 16.;
    px(total)
}

/// Compact intrinsic width of a Calendar inside a Popover (including 12pt padding each side + 2pt border).
pub(crate) fn intrinsic_width(months: u32, has_week_numbers: bool) -> Points {
    px(intrinsic_content_width(months, has_week_numbers).0 + 24. + 2.)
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
