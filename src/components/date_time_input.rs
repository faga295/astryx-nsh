//! Combined date and time input with calendar popover and optional time-preset dropdown.
use super::action_lifecycle::OptimisticAction;
use super::calendar::{CalendarMode, CalendarValue};
use super::date_time_core::{
    DateInputEntryError, DateInputFormat, DayOfWeek, TimeHourFormat,
    adjust_time, date_error_message, format_date_display, format_display_time, format_iso_date,
    format_iso_datetime, is_time_in_range, parse_flexible_date, parse_flexible_time,
    parse_iso_datetime, time_preset_options, today_date,
};
use super::field::{FieldLabelIds, announce_busy, field_props, local, tip};
use crate::{
    EntryErrorBehavior, FieldSize, IconSize, InputStatus, InputStatusType, LayerPlacement,
    NodeContent, SpinnerSize, SyncCallbackProp, TextSize, theme,
};
use chrono::{NaiveDate, NaiveDateTime, NaiveTime};
use nsh_core::{element::{input, spawn}, prelude::*};

#[derive(Clone, Debug, Event)]
pub enum DateTimeInputEvent {
    #[args(event)]
    Change(Option<SharedString>),
    #[args(event)]
    EntryErrorChange(Option<DateInputEntryError>),
}

field_props! {
    DateTimeInputProps {
        pub value: Prop<Option<SharedString>>,
        pub default_value: Prop<Option<SharedString>>,
        pub min: Prop<Option<SharedString>>,
        pub max: Prop<Option<SharedString>>,
        #[prop(default)]
        pub has_seconds: Prop<bool>,
        #[prop(default)]
        pub hour_format: Prop<TimeHourFormat>,
        #[prop(default = 1u32)]
        pub time_increment: Prop<u32>,
        pub time_option_interval: Prop<Option<u32>>,
        #[prop(default)]
        pub has_clear: Prop<bool>,
        pub placeholder: Prop<Option<SharedString>>,
        pub time_placeholder: Prop<Option<SharedString>>,
        #[prop(default)]
        pub size: Prop<FieldSize>,
        #[prop(default = 1u32)]
        pub number_of_months: Prop<u32>,
        #[prop(default)]
        pub week_starts_on: Prop<DayOfWeek>,
        #[prop(default = true)]
        pub has_outside_days: Prop<bool>,
        #[prop(default)]
        pub has_week_numbers: Prop<bool>,
        #[prop(default)]
        pub is_loading: Prop<bool>,
        pub disabled_message: Prop<Option<SharedString>>,
        #[prop(default)]
        pub entry_error_behavior: Prop<EntryErrorBehavior>,
        pub change_action: Prop<Option<SyncCallbackProp<Option<SharedString>>>>,
    }
}

#[component]
pub fn DateTimeInput(
    props: DateTimeInputProps,
    cx: Scope<DateTimeInputEvent>,
) -> impl IntoElement {
    let host = cx.__host();
    let internal_value = signal(props.default_value.get_untracked());
    let action = OptimisticAction::<Option<SharedString>>::new();
    let effective_value = move || {
        action.value(|| props.value.get().or_else(|| internal_value.get()))
    };

    let parsed_value = move || effective_value().as_deref().and_then(parse_iso_datetime);
    let min_dt = move || props.min.get().as_deref().and_then(parse_iso_datetime);
    let max_dt = move || props.max.get().as_deref().and_then(parse_iso_datetime);

    let cal_open = signal(false);
    let time_open = signal(false);
    let date_draft = signal(Option::<SharedString>::None);
    let time_draft = signal(Option::<SharedString>::None);
    let entry_error = signal(Option::<DateInputEntryError>::None);
    let date_entry_ref = element_ref();
    let time_focused = signal(false);

    let busy = move || props.is_loading.get() || action.is_pending();
    let frozen = move || props.is_disabled.get() || busy();
    announce_busy(busy);

    let set_entry_error = move |next: Option<DateInputEntryError>| {
        if entry_error.get_untracked() != next {
            entry_error.set(next.clone());
            cx.emit(DateTimeInputEvent::EntryErrorChange(next));
        }
    };

    let commit_dt = move |next: Option<NaiveDateTime>| {
        let formatted = next.map(|dt| format_iso_datetime(dt, props.has_seconds.get_untracked()));
        if props.value.get_untracked().is_none() {
            internal_value.set(formatted.clone());
        }
        date_draft.set(None);
        time_draft.set(None);
        set_entry_error(None);
        cx.emit(DateTimeInputEvent::Change(formatted.clone()));
        if let Some(cb) = props.change_action.get_untracked() {
            action.begin_action(formatted.clone());
            spawn(async move {
                let _ = cb.call(formatted).await;
                action.end_action();
            });
        }
    };

    let time_bounds_for_date = move |date: NaiveDate| -> (Option<NaiveTime>, Option<NaiveTime>) {
        let min_t = min_dt().and_then(|lo| (lo.date() == date).then(|| lo.time()));
        let max_t = max_dt().and_then(|hi| (hi.date() == date).then(|| hi.time()));
        (min_t, max_t)
    };

    let apply_date = move |date: NaiveDate| {
        let (min_t, max_t) = time_bounds_for_date(date);
        let mut t = parsed_value()
            .map(|dt| dt.time())
            .unwrap_or_else(|| NaiveTime::from_hms_opt(0, 0, 0).unwrap());
        if let Some(lo) = min_t
            && t < lo
        {
            t = lo;
        }
        if let Some(hi) = max_t
            && t > hi
        {
            t = hi;
        }
        commit_dt(Some(NaiveDateTime::new(date, t)));
    };

    let apply_time = move |time: NaiveTime| {
        let date = parsed_value()
            .map(|dt| dt.date())
            .or_else(|| min_dt().map(|dt| dt.date()))
            .unwrap_or_else(today_date);
        let (min_t, max_t) = time_bounds_for_date(date);
        if !is_time_in_range(time, min_t, max_t) {
            set_entry_error(Some(DateInputEntryError {
                kind: "outOfRange".into(),
                text: format_iso_datetime(
                    NaiveDateTime::new(date, time),
                    props.has_seconds.get_untracked(),
                ),
                date: Some(format_iso_date(date)),
            }));
            return;
        }
        commit_dt(Some(NaiveDateTime::new(date, time)));
    };

    let step_time = move |direction: i32| {
        if frozen() {
            return;
        }
        let date = parsed_value()
            .map(|dt| dt.date())
            .or_else(|| min_dt().map(|dt| dt.date()))
            .unwrap_or_else(today_date);
        let (min_t, max_t) = time_bounds_for_date(date);
        let step = props.time_increment.get_untracked().max(1) as i32;
        let base = parsed_value()
            .map(|dt| dt.time())
            .or(min_t)
            .unwrap_or_else(|| NaiveTime::from_hms_opt(0, 0, 0).unwrap());
        let next = adjust_time(base, direction * step, min_t, max_t);
        commit_dt(Some(NaiveDateTime::new(date, next)));
    };

    for (stroke, dir) in [("up", 1), ("down", -1)] {
        on_key_with(
            stroke,
            KeyOptions {
                when: nsh_core::keymap::When::Always,
                for_focus: true,
                repeat: true,
                ..Default::default()
            },
            move |_| {
                if time_focused.get_untracked() {
                    step_time(dir);
                }
            },
        );
    }

    let mut field = props.field();
    let status_prop = props.status;
    field.status = Prop::bind(move || {
        if let Some(err) = entry_error.get() {
            if let Some(s) = status_prop.get()
                && s.r#type == InputStatusType::Error
                && s.message.as_ref().is_some_and(|m| !m.is_empty())
            {
                return Some(s);
            }
            return Some(InputStatus {
                r#type: InputStatusType::Error,
                message: Some(date_error_message(&err.kind)),
            });
        }
        status_prop.get()
    });

    let focus_date = move || date_entry_ref.focus();

    let date_display = move || -> String {
        if let Some(d) = date_draft.get() {
            return d.to_string();
        }
        parsed_value()
            .map(|dt| format_date_display(dt.date(), DateInputFormat::Date).to_string())
            .unwrap_or_default()
    };

    let time_display = move || -> String {
        if let Some(d) = time_draft.get() {
            return d.to_string();
        }
        parsed_value()
            .map(|dt| {
                format_display_time(dt.time(), props.hour_format.get(), props.has_seconds.get())
                    .to_string()
            })
            .unwrap_or_default()
    };

    let disabled_tip = tip(move || {
        if props.is_disabled.get() {
            props.disabled_message.get().unwrap_or_default()
        } else {
            SharedString::default()
        }
    });

    let date_box = view()
        .flex_row()
        .items_center()
        .gap(px(6.))
        .px(px(10.))
        .min_w(px(0.))
        .w_full()
        .h(move || props.size.get().height())
        .rounded(px(10.))
        .border_1()
        .border_color(move || field.status_color())
        .text_color(theme::foreground)
        .bg(move || {
            if props.is_disabled.get() {
                theme::neutral()
            } else {
                theme::surface()
            }
        })
        .tooltip(disabled_tip)
        .child(
            input()
                .element_ref(&date_entry_ref)
                .label(move || format!("{} ({})", field.name(), local("Date", "日期")))
                .accessibility_state(move || AccessibilityState {
                    invalid: field.invalid(),
                    disabled: props.is_disabled.get(),
                    busy: busy(),
                    ..Default::default()
                })
                .disabled(props.is_disabled)
                .readonly(frozen)
                .min_w(px(0.))
                .flex_1()
                .text_color(theme::foreground)
                .text_size(px(14.))
                .value(date_display)
                .placeholder(move || {
                    props
                        .placeholder
                        .get()
                        .unwrap_or_else(|| local("Select a date", "选择日期").into())
                        .to_string()
                })
                .on_change(move |next: &str| {
                    if !frozen() {
                        date_draft.set(Some(next.to_owned().into()));
                    }
                })
                .on_submit(move |val: &str| {
                    if frozen() {
                        return;
                    }
                    let trimmed = val.trim();
                    if trimmed.is_empty() {
                        commit_dt(None);
                    } else if let Some(date) = parse_flexible_date(trimmed) {
                        let min_d = min_dt().map(|dt| dt.date());
                        let max_d = max_dt().map(|dt| dt.date());
                        if min_d.is_some_and(|lo| date < lo) || max_d.is_some_and(|hi| date > hi) {
                            set_entry_error(Some(DateInputEntryError {
                                kind: "outOfRange".into(),
                                text: trimmed.to_owned().into(),
                                date: Some(format_iso_date(date)),
                            }));
                        } else {
                            apply_date(date);
                        }
                    } else {
                        set_entry_error(Some(DateInputEntryError {
                            kind: "unreadable".into(),
                            text: trimmed.to_owned().into(),
                            date: None,
                        }));
                    }
                })
                .on_blur(move || {
                    if let Some(raw) = date_draft.get_untracked()
                        && !frozen()
                    {
                        let trimmed = raw.trim();
                        if trimmed.is_empty() {
                            commit_dt(None);
                        } else if let Some(date) = parse_flexible_date(trimmed) {
                            apply_date(date);
                        } else {
                            set_entry_error(Some(DateInputEntryError {
                                kind: "unreadable".into(),
                                text: trimmed.to_owned().into(),
                                date: None,
                            }));
                        }
                    }
                }),
        )
        .child(
            view()
                .role(AccessibilityRole::Button)
                .focusable(move || !frozen())
                .label(local("Open calendar", "打开日历"))
                .accessibility_state(move || AccessibilityState {
                    expanded: Some(cal_open.get()),
                    disabled: frozen(),
                    ..Default::default()
                })
                .w(px(24.))
                .h(px(24.))
                .rounded(px(4.))
                .items_center()
                .justify_center()
                .hover(move |h| if !frozen() { h.bg(theme::neutral) } else { h })
                .on_press(move || {
                    if !frozen() {
                        cal_open.set(!cal_open.get_untracked());
                    }
                })
                .child(crate::icon("calendar").size(IconSize::Sm)),
        );

    let effective_months = computed(move || {
        super::calendar::responsive_months(
            props.number_of_months.get(),
            props.has_week_numbers.get(),
        )
    });
    let date_popover = crate::popover()
        .is_enabled(false)
        .is_open(move || Some(cal_open.get()))
        .padding(Some(crate::SpacingStep::from(0.)))
        .width(move || {
            Some(
                super::calendar::intrinsic_width(
                    effective_months.get(),
                    props.has_week_numbers.get(),
                )
                .into(),
            )
        })
        .placement(LayerPlacement::Below)
        .on_open_change(move |next: &bool| cal_open.set(*next))
        .content(move || {
            NodeContent::element(
                crate::calendar()
                    .mode(CalendarMode::Single)
                    .value(move || {
                        parsed_value().map(|dt| CalendarValue::Single(format_iso_date(dt.date())))
                    })
                    .min(move || min_dt().map(|dt| format_iso_date(dt.date())))
                    .max(move || max_dt().map(|dt| format_iso_date(dt.date())))
                    .number_of_months(move || effective_months.get())
                    .week_starts_on(props.week_starts_on)
                    .has_outside_days(props.has_outside_days)
                    .has_week_numbers(props.has_week_numbers)
                    .on_change(move |val: &CalendarValue| {
                        if let CalendarValue::Single(iso) = val
                            && let Some(date) = parse_flexible_date(&iso)
                        {
                            apply_date(date);
                            cal_open.set(false);
                        }
                    }),
            )
        })
        .child(date_box);

    let time_box = view()
        .flex_row()
        .items_center()
        .gap(px(6.))
        .px(px(10.))
        .min_w(px(0.))
        .w_full()
        .h(move || props.size.get().height())
        .rounded(px(10.))
        .border_1()
        .border_color(move || field.status_color())
        .text_color(theme::foreground)
        .bg(move || {
            if props.is_disabled.get() {
                theme::neutral()
            } else {
                theme::surface()
            }
        })
        .child(crate::icon("clock").size(IconSize::Sm))
        .child(
            input()
                .label(move || format!("{} ({})", field.name(), local("Time", "时间")))
                .accessibility_state(move || AccessibilityState {
                    invalid: field.invalid(),
                    disabled: props.is_disabled.get(),
                    busy: busy(),
                    ..Default::default()
                })
                .disabled(props.is_disabled)
                .readonly(frozen)
                .min_w(px(0.))
                .flex_1()
                .text_color(theme::foreground)
                .text_size(px(14.))
                .value(time_display)
                .placeholder(move || {
                    props
                        .time_placeholder
                        .get()
                        .unwrap_or_else(|| local("Select a time", "选择时间").into())
                        .to_string()
                })
                .on_focus(move || time_focused.set(true))
                .on_change(move |next: &str| {
                    if !frozen() {
                        time_draft.set(Some(next.to_owned().into()));
                    }
                })
                .on_submit(move |val: &str| {
                    if frozen() {
                        return;
                    }
                    let trimmed = val.trim();
                    if let Some(t) = parse_flexible_time(trimmed) {
                        apply_time(t);
                    } else if !trimmed.is_empty() {
                        set_entry_error(Some(DateInputEntryError {
                            kind: "unreadable".into(),
                            text: trimmed.to_owned().into(),
                            date: None,
                        }));
                    }
                })
                .on_blur(move || {
                    time_focused.set(false);
                    if let Some(raw) = time_draft.get_untracked()
                        && !frozen()
                    {
                        let trimmed = raw.trim();
                        if let Some(t) = parse_flexible_time(trimmed) {
                            apply_time(t);
                        } else if !trimmed.is_empty() {
                            set_entry_error(Some(DateInputEntryError {
                                kind: "unreadable".into(),
                                text: trimmed.to_owned().into(),
                                date: None,
                            }));
                        }
                    }
                })
                .on_key_down(move |key: &KeyEvent| {
                    if frozen() || key.modifiers != Default::default() {
                        return;
                    }
                    match key.key.as_ref() {
                        "ArrowUp" | "up" => step_time(1),
                        "ArrowDown" | "down" => step_time(-1),
                        _ => {}
                    }
                }),
        )
        .child(when(
            move || props.time_option_interval.get().is_some(),
            move || {
                view()
                    .role(AccessibilityRole::Button)
                    .focusable(move || !frozen())
                    .label(local("Choose preset time", "选择预设时间"))
                    .accessibility_state(move || AccessibilityState {
                        expanded: Some(time_open.get()),
                        disabled: frozen(),
                        ..Default::default()
                    })
                    .w(px(22.))
                    .h(px(22.))
                    .rounded(px(4.))
                    .items_center()
                    .justify_center()
                    .hover(move |h| if !frozen() { h.bg(theme::neutral) } else { h })
                    .on_press(move || {
                        if !frozen() {
                            time_open.set(!time_open.get_untracked());
                        }
                    })
                    .child(crate::icon("chevronDown").size(IconSize::Xsm))
            },
        ))
        .child(when(
            move || props.has_clear.get() && effective_value().is_some() && !frozen(),
            move || {
                view()
                    .role(AccessibilityRole::Button)
                    .focusable(true)
                    .label(local("Clear date and time", "清除日期和时间"))
                    .w(px(20.))
                    .h(px(20.))
                    .rounded(px(4.))
                    .items_center()
                    .justify_center()
                    .hover(|s| s.bg(theme::neutral))
                    .on_press(move || {
                        commit_dt(None);
                        focus_date();
                    })
                    .child(crate::icon("close").size(IconSize::Xsm))
            },
        ))
        .child(when(busy, || crate::spinner().size(SpinnerSize::Sm)))
        .child(when(move || !busy(), move || field.indicator()));

    let time_popover = crate::popover()
        .is_enabled(false)
        .is_open(move || Some(time_open.get() && props.time_option_interval.get().is_some()))
        .placement(LayerPlacement::Below)
        .on_open_change(move |next: &bool| time_open.set(*next))
        .content(move || {
            let interval = props.time_option_interval.get().unwrap_or(30);
            let date = parsed_value()
                .map(|dt| dt.date())
                .or_else(|| min_dt().map(|dt| dt.date()))
                .unwrap_or_else(today_date);
            let (min_t, max_t) = time_bounds_for_date(date);
            let options = time_preset_options(interval, min_t, max_t);
            let current_time = parsed_value().map(|dt| dt.time());
            let fmt = props.hour_format.get();
            let secs = props.has_seconds.get();

            NodeContent::element(
                scroll()
                    .max_h(px(220.))
                    .min_w(px(140.))
                    .bg(theme::surface)
                    .rounded(px(8.))
                    .p(px(4.))
                    .child(view().gap(px(2.)).children(options.into_iter().map(move |t| {
                        let label = format_display_time(t, fmt, secs);
                        let is_selected = current_time == Some(t);
                        view()
                            .role(AccessibilityRole::Button)
                            .focusable(true)
                            .label(label.clone())
                            .accessibility_state(AccessibilityState {
                                selected: is_selected,
                                ..Default::default()
                            })
                            .px(px(10.))
                            .py(px(6.))
                            .rounded(px(4.))
                            .bg(if is_selected {
                                theme::info_muted()
                            } else {
                                AdaptiveColor::TRANSPARENT
                            })
                            .hover(|s| s.bg(theme::neutral))
                            .on_press(move || {
                                apply_time(t);
                                time_open.set(false);
                            })
                            .child(crate::text(label).size(TextSize::Small))
                    }))),
            )
        })
        .child(time_box);

    let row = view()
        .flex_row()
        .flex_wrap()
        .gap(px(8.))
        .child(
            view()
                .flex_grow(1.0_f32)
                .flex_shrink(1.0_f32)
                .basis(px(176.))
                .min_w(px(0.))
                .child(date_popover),
        )
        .child(
            view()
                .flex_grow(1.0_f32)
                .flex_shrink(1.0_f32)
                .basis(px(196.))
                .min_w(px(0.))
                .child(time_popover),
        );

    field.wrap(row, focus_date, None, FieldLabelIds::default(), host)
}
