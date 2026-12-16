//! Combined date and time input with calendar popover and WAI-ARIA listbox time-preset dropdown.
use super::action_lifecycle::OptimisticAction;
use super::calendar::{CalendarMode, CalendarValue};
use super::date_time_core::{
    ControlledState, ControlledValue, DateConstraint, DateInputEntryError, DateInputFormat,
    DayOfWeek, TimeHourFormat, adjust_time, date_error_message, date_passes_constraints,
    format_date_display, format_display_time, format_iso_date, format_iso_datetime,
    is_complete_date_text, is_complete_time_text, is_time_in_range, parse_flexible_date,
    parse_flexible_time, parse_iso_datetime, resolve_hour_format, time_error_message,
    time_preset_options,
};
use super::field::{
    FieldLabelIds, accent_muted, announce_busy, body_input_font_size, control_foreground,
    control_surface, effective_rtl, field_props, hover_inset_ring_color, inline_row,
    input_clear_button, local, tip,
};
use super::interaction::{self, InteractiveChromeOptions};
use crate::{
    EntryErrorBehavior, FieldSize, IconColor, IconSize, InputStatus, InputStatusType, SpinnerSize,
    SyncCallbackProp, TextSize, TextWeight, theme,
};
use chrono::{NaiveDate, NaiveDateTime, NaiveTime};
use nsh_core::{
    element::{announce_for_accessibility, input, overlay, spawn},
    prelude::*,
};

#[derive(Clone, Debug, Event)]
pub enum DateTimeInputEvent {
    #[args(event)]
    Change(Option<SharedString>),
    #[args(event)]
    EntryErrorChange(Option<DateInputEntryError>),
}

field_props! {
    DateTimeInputProps {
        #[prop(default)]
        pub value: Prop<ControlledValue<SharedString>>,
        pub default_value: Prop<Option<SharedString>>,
        pub min: Prop<Option<SharedString>>,
        pub max: Prop<Option<SharedString>>,
        /// Custom date constraint functions. A date is disabled if any predicate returns `false`.
        #[prop(default)]
        pub date_constraints: Prop<Vec<DateConstraint>>,
        #[prop(default)]
        pub has_seconds: Prop<bool>,
        #[prop(default)]
        pub hour_format: Prop<Option<TimeHourFormat>>,
        #[prop(default = 1u32)]
        pub time_increment: Prop<u32>,
        pub time_option_interval: Prop<Option<u32>>,
        #[prop(default)]
        pub has_clear: Prop<bool>,
        pub placeholder: Prop<Option<SharedString>>,
        pub time_placeholder: Prop<Option<SharedString>>,
        /// Accessible label for the time portion. Defaults to `"{label} (Time)"`.
        pub time_label: Prop<Option<SharedString>>,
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
        pub entry_error_behavior: Prop<Option<EntryErrorBehavior>>,
        pub change_action: Prop<Option<SyncCallbackProp<Option<SharedString>>>>,
        /// NSH utility classes applied to the control row.
        pub control_class_name: Prop<Option<SharedString>>,
        /// Native style applied to the control row.
        #[prop(default)]
        pub control_style: Prop<nsh_core::element::Style>,
    }
}

#[component]
pub fn DateTimeInput(
    props: DateTimeInputProps,
    cx: Scope<DateTimeInputEvent>,
) -> impl IntoElement {
    let host = cx.__host();
    let owner = Owner::current();
    let mut field = props.field().with_detached_when(|| true);
    let effective_size = computed(move || props.size.get());
    let form_error_behavior = field.form.map(|f| f.entry_errors);
    let effective_error_behavior = move || {
        props
            .entry_error_behavior
            .get_untracked()
            .or_else(|| form_error_behavior.and_then(|p| p.get_untracked()))
            .unwrap_or_default()
    };
    let hour_format = computed(move || {
        resolve_hour_format(
            &super::i18n::current_locale(),
            props.hour_format.get(),
        )
    });
    let resolved_time_label = move || -> SharedString {
        props
            .time_label
            .get()
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| format!("{} ({})", field.name(), local("Time", "时间")).into())
    };

    let cal_open = signal(false);
    let cal_auto_focus = signal(false);
    let time_open = signal(false);
    let active_time_index = signal(Option::<usize>::None);
    let reveal_active_time = signal(0u64);
    let time_highlight_follows_typing = signal(false);
    let date_draft = signal(Option::<SharedString>::None);
    let time_draft = signal(Option::<SharedString>::None);
    let date_error = signal(Option::<DateInputEntryError>::None);
    let time_error = signal(Option::<SharedString>::None);
    let date_box_ref = element_ref();
    let cal_panel_ref = element_ref();
    let date_entry_ref = element_ref();
    let time_box_ref = element_ref();
    let time_box_width = signal(px(196.));
    let time_entry_ref = element_ref();
    let time_list_ref = element_ref();
    let time_option_refs = stored(Vec::<ElementRef>::new());
    let date_focused = signal(false);
    let time_focused = signal(false);
    let validation_gen = stored(0u64);

    let set_date_error = move |next: Option<DateInputEntryError>| {
        if date_error.get_untracked() != next {
            date_error.set(next.clone());
            cx.emit(DateTimeInputEvent::EntryErrorChange(next));
        }
    };
    let set_time_error = move |next: Option<SharedString>| {
        if time_error.get_untracked() != next {
            time_error.set(next);
        }
    };

    let controlled = ControlledState::new(props.value, props.default_value, move || {
        validation_gen.with(|g| *g += 1);
        date_draft.set(None);
        time_draft.set(None);
        set_date_error(None);
        set_time_error(None);
    });
    let action = OptimisticAction::<Option<SharedString>>::new();
    let effective_value = move || action.value(|| controlled.get());

    let parsed_value = move || effective_value().as_deref().and_then(parse_iso_datetime);
    let min_dt = move || props.min.get().as_deref().and_then(parse_iso_datetime);
    let max_dt = move || props.max.get().as_deref().and_then(parse_iso_datetime);

    let busy = move || props.is_loading.get() || action.is_pending();
    let frozen = move || props.is_disabled.get() || busy();
    announce_busy(busy);

    effect(move || {
        if frozen() {
            validation_gen.with(|g| *g += 1);
            if cal_open.get_untracked() {
                cal_open.set(false);
            }
            if time_open.get_untracked() {
                time_open.set(false);
            }
            date_draft.set(None);
            time_draft.set(None);
            set_date_error(None);
            set_time_error(None);
        }
    });

    // Scroll highlighted time option into view on open, arrow/Home/End navigation, and typing follow (not hover).
    effect(move || {
        let open = time_open.get();
        let idx = active_time_index.get();
        let _tick = reveal_active_time.get();
        if open
            && let Some(i) = idx
            && let Some(opt_ref) = time_option_refs.with(|r| r.get(i).copied())
        {
            after_answer(move || {
                opt_ref.reveal(
                    RevealOptions::default()
                        .vertical(ScrollAlignment::Nearest)
                        .animated(!reduce_motion()),
                );
            });
        }
    });

    let commit_dt = move |next: Option<NaiveDateTime>| {
        if frozen() {
            return;
        }
        validation_gen.with(|g| *g += 1);
        let formatted = next.map(|dt| format_iso_datetime(dt, props.has_seconds.get_untracked()));
        controlled.commit_internal(formatted.clone());
        date_draft.set(None);
        time_draft.set(None);
        set_date_error(None);
        set_time_error(None);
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

    // Match upstream DateTimeInput: without a chosen date, do not apply a boundary date's time bounds.
    let current_time_bounds = move || -> (Option<NaiveTime>, Option<NaiveTime>) {
        match parsed_value().map(|dt| dt.date()) {
            Some(date) => time_bounds_for_date(date),
            None => (None, None),
        }
    };

    let current_time_options = move || -> Vec<NaiveTime> {
        let Some(interval) = props.time_option_interval.get_untracked() else {
            return Vec::new();
        };
        let (min_t, max_t) = current_time_bounds();
        time_preset_options(interval, min_t, max_t)
    };

    let closest_option_index = move |target: NaiveTime| -> Option<usize> {
        let options = current_time_options();
        if options.is_empty() {
            return None;
        }
        let mut best = 0usize;
        for (i, &opt) in options.iter().enumerate() {
            if opt <= target {
                best = i;
            } else {
                break;
            }
        }
        Some(best)
    };

    let apply_date = move |date: NaiveDate| {
        if frozen() {
            return;
        }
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
        if frozen() {
            return;
        }
        // Match upstream DateTimeInput: never fabricate a date when none is chosen (avoids bypassing dateConstraints).
        let Some(date) = parsed_value().map(|dt| dt.date()) else {
            time_draft.set(None);
            set_time_error(None);
            return;
        };
        let (min_t, max_t) = time_bounds_for_date(date);
        if !is_time_in_range(time, min_t, max_t) {
            set_time_error(Some("outOfRange".into()));
            return;
        }
        commit_dt(Some(NaiveDateTime::new(date, time)));
    };

    let validate_and_commit_date_text = move |raw: &str, final_commit: bool| {
        if frozen() {
            return;
        }
        let token = validation_gen.with(|g| {
            *g += 1;
            *g
        });
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            if final_commit {
                commit_dt(None);
            } else {
                set_date_error(None);
            }
            return;
        }
        if !final_commit && !is_complete_date_text(trimmed) {
            return;
        }
        match parse_flexible_date(trimmed) {
            Some(date) => {
                let min_d = min_dt().map(|dt| dt.date());
                let max_d = max_dt().map(|dt| dt.date());
                let out_of_range =
                    min_d.is_some_and(|lo| date < lo) || max_d.is_some_and(|hi| date > hi);
                if out_of_range {
                    if final_commit || effective_error_behavior() == EntryErrorBehavior::Complete {
                        set_date_error(Some(DateInputEntryError {
                            kind: "outOfRange".into(),
                            text: trimmed.to_owned().into(),
                            date: Some(format_iso_date(date)),
                        }));
                    }
                    return;
                }
                let constraints = props.date_constraints.get_untracked();
                if constraints.is_empty() {
                    if final_commit {
                        apply_date(date);
                    } else {
                        set_date_error(None);
                    }
                    return;
                }
                let trimmed_owned: SharedString = trimmed.to_owned().into();
                let complete_mode = effective_error_behavior() == EntryErrorBehavior::Complete;
                spawn(async move {
                    let allowed = date_passes_constraints(&constraints, date).await;
                    if validation_gen.get() != token || frozen() {
                        return;
                    }
                    if !allowed {
                        if final_commit || complete_mode {
                            set_date_error(Some(DateInputEntryError {
                                kind: "unavailable".into(),
                                text: trimmed_owned,
                                date: Some(format_iso_date(date)),
                            }));
                        }
                    } else if final_commit {
                        apply_date(date);
                    } else {
                        set_date_error(None);
                    }
                });
            }
            None => {
                if final_commit {
                    set_date_error(Some(DateInputEntryError {
                        kind: "unreadable".into(),
                        text: trimmed.to_owned().into(),
                        date: None,
                    }));
                }
            }
        }
    };

    let validate_and_commit_time_text = move |raw: &str, final_commit: bool| {
        if frozen() {
            return;
        }
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            if final_commit {
                // An emptied time restores the committed time: a date-time is never half cleared.
                time_draft.set(None);
            }
            set_time_error(None);
            return;
        }
        match parse_flexible_time(trimmed) {
            Some(t) => {
                let (min_t, max_t) = current_time_bounds();
                if !is_time_in_range(t, min_t, max_t) {
                    if final_commit
                        || (effective_error_behavior() == EntryErrorBehavior::Complete
                            && is_complete_time_text(
                                trimmed,
                                hour_format.get_untracked(),
                                props.has_seconds.get_untracked(),
                            ))
                    {
                        set_time_error(Some("outOfRange".into()));
                    }
                } else if final_commit {
                    apply_time(t);
                } else {
                    set_time_error(None);
                }
            }
            None => {
                if final_commit {
                    set_time_error(Some("unreadable".into()));
                }
            }
        }
    };

    let open_time_listbox = move || {
        if frozen() || props.time_option_interval.get_untracked().is_none() {
            return;
        }
        let options = current_time_options();
        let selected_idx = parsed_value()
            .map(|dt| dt.time())
            .and_then(|cur| options.iter().position(|&t| t == cur))
            .or_else(|| (!options.is_empty()).then_some(0));
        time_highlight_follows_typing.set(false);
        active_time_index.set(selected_idx);
        time_open.set(true);
        reveal_active_time.update(|n| *n += 1);
        time_entry_ref.focus();
        after_answer(move || time_entry_ref.focus());
    };

    let step_time = move |direction: i32| {
        if frozen() {
            return;
        }
        let Some(date) = parsed_value().map(|dt| dt.date()) else {
            return;
        };
        let (min_t, max_t) = time_bounds_for_date(date);
        let step = props.time_increment.get_untracked().max(1) as i32;
        let base = parsed_value()
            .map(|dt| dt.time())
            .or(min_t)
            .unwrap_or_else(|| NaiveTime::from_hms_opt(0, 0, 0).unwrap());
        let next = adjust_time(base, direction * step, min_t, max_t);
        if is_time_in_range(next, min_t, max_t) {
            let has_seconds = props.has_seconds.get_untracked();
            commit_dt(Some(NaiveDateTime::new(date, next)));
            announce_for_accessibility(
                format_display_time(next, hour_format.get_untracked(), has_seconds)
                    .to_string(),
            );
        }
    };

    let move_time_option = move |delta: i32| {
        let options = current_time_options();
        if options.is_empty() {
            active_time_index.set(None);
            return;
        }
        time_highlight_follows_typing.set(false);
        let last = options.len() - 1;
        let next = match active_time_index.get_untracked() {
            Some(cur) if delta > 0 => (cur + delta as usize).min(last),
            Some(cur) => cur.saturating_sub(delta.unsigned_abs() as usize),
            None if delta >= 0 => 0,
            None => last,
        };
        active_time_index.set(Some(next));
        reveal_active_time.update(|n| *n += 1);
    };

    effect(move || {
        if !time_focused.get() || frozen() {
            return;
        }
        let has_presets = props.time_option_interval.get().is_some();
        let list_open = has_presets && time_open.get();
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
                    if !time_focused.get_untracked() || frozen() {
                        return;
                    }
                    if time_open.get_untracked()
                        && props.time_option_interval.get_untracked().is_some()
                    {
                        move_time_option(-dir);
                    } else {
                        step_time(dir);
                    }
                },
            );
        }
        if has_presets {
            on_key_with(
                "alt+down",
                KeyOptions {
                    when: nsh_core::keymap::When::Always,
                    for_focus: true,
                    ..Default::default()
                },
                move |_| {
                    if time_focused.get_untracked() && !frozen() {
                        open_time_listbox();
                    }
                },
            );
        }
        if list_open {
            on_key_with(
                "home",
                KeyOptions {
                    when: nsh_core::keymap::When::Always,
                    for_focus: true,
                    ..Default::default()
                },
                move |_| {
                    let options = current_time_options();
                    if !options.is_empty() {
                        time_highlight_follows_typing.set(false);
                        active_time_index.set(Some(0));
                        reveal_active_time.update(|n| *n += 1);
                    }
                },
            );
            on_key_with(
                "end",
                KeyOptions {
                    when: nsh_core::keymap::When::Always,
                    for_focus: true,
                    ..Default::default()
                },
                move |_| {
                    let options = current_time_options();
                    if !options.is_empty() {
                        time_highlight_follows_typing.set(false);
                        active_time_index.set(Some(options.len() - 1));
                        reveal_active_time.update(|n| *n += 1);
                    }
                },
            );
            on_key_with(
                "escape",
                KeyOptions {
                    when: nsh_core::keymap::When::Always,
                    for_focus: true,
                    ..Default::default()
                },
                move |_| {
                    time_open.set(false);
                },
            );
            for tab_stroke in ["tab", "shift+tab"] {
                on_key_with(
                    tab_stroke,
                    KeyOptions {
                        when: nsh_core::keymap::When::Always,
                        for_focus: true,
                        pass_through: true,
                        ..Default::default()
                    },
                    move |_| {
                        time_open.set(false);
                    },
                );
            }
        }
    });
    effect(move || {
        if !date_focused.get() || frozen() {
            return;
        }
        if !cal_open.get() {
            on_key_with(
                "down",
                KeyOptions {
                    when: nsh_core::keymap::When::Always,
                    for_focus: true,
                    ..Default::default()
                },
                move |_| {
                    if date_focused.get_untracked() && !frozen() {
                        cal_auto_focus.set(false);
                        cal_open.set(true);
                    }
                },
            );
        } else {
            on_key_with(
                "escape",
                KeyOptions {
                    when: nsh_core::keymap::When::Always,
                    for_focus: true,
                    ..Default::default()
                },
                move |_| {
                    cal_open.set(false);
                },
            );
        }
    });

    let status_prop = props.status;
    let date_segment_status = move || -> Option<InputStatus> {
        if let Some(err) = date_error.get() {
            return Some(InputStatus {
                r#type: InputStatusType::Error,
                message: Some(date_error_message(&err.kind)),
            });
        }
        status_prop.get()
    };
    let time_segment_status = move || -> Option<InputStatus> {
        if let Some(kind) = time_error.get() {
            return Some(InputStatus {
                r#type: InputStatusType::Error,
                message: Some(time_error_message(&kind)),
            });
        }
        status_prop.get()
    };
    let status_border_color = move |status: Option<InputStatus>| -> AdaptiveColor {
        match status.map(|s| s.r#type) {
            Some(InputStatusType::Error) => theme::danger(),
            Some(InputStatusType::Warning) => theme::warning(),
            Some(InputStatusType::Success) => theme::success(),
            None => super::field::control_border(),
        }
    };
    field.status = Prop::bind(move || {
        if let Some(err) = date_error.get() {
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
        if let Some(kind) = time_error.get() {
            if let Some(s) = status_prop.get()
                && s.r#type == InputStatusType::Error
                && s.message.as_ref().is_some_and(|m| !m.is_empty())
            {
                return Some(s);
            }
            return Some(InputStatus {
                r#type: InputStatusType::Error,
                message: Some(time_error_message(&kind)),
            });
        }
        status_prop.get()
    });

    if let Some(group) = use_context::<super::input_group::InputGroupRejections>() {
        let id = group.register(move || {
            if frozen() {
                return None;
            }
            if let Some(s) = props.status.get()
                && s.r#type == InputStatusType::Error
                && s.message.as_ref().is_some_and(|m| !m.is_empty())
            {
                return None;
            }
            if let Some(err) = date_error.get() {
                return Some(date_error_message(&err.kind).into());
            }
            if let Some(kind) = time_error.get() {
                return Some(time_error_message(&kind).into());
            }
            None
        });
        cleanup(move || group.release(id));
    }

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
                format_display_time(dt.time(), hour_format.get(), props.has_seconds.get())
                    .to_string()
            })
            .unwrap_or_default()
    };

    let make_disabled_tip = move || {
        tip(move || {
            if props.is_disabled.get() {
                props.disabled_message.get().unwrap_or_default()
            } else {
                SharedString::default()
            }
        })
    };

    let calendar_toggle_btn = interaction::interactive_chrome(
        view()
            .role(AccessibilityRole::Button)
            .disabled(frozen)
            .focusable(move || !frozen())
            .label(move || {
                if cal_open.get() {
                    local("Close calendar", "关闭日历")
                } else {
                    local("Open calendar", "打开日历")
                }
            })
            .accessibility_state(move || AccessibilityState {
                expanded: Some(cal_open.get()),
                ..Default::default()
            })
            .w(px(20.))
            .h(px(20.))
            .flex_shrink_0()
            .rounded(theme::radius_inner)
            .items_center()
            .justify_center()
            .style_with(|s| theme::transition_colors(s, theme::MotionSpec::FAST))
            .on_press(move || {
                if !frozen() {
                    let next = !cal_open.get_untracked();
                    cal_auto_focus.set(next);
                    cal_open.set(next);
                    if next {
                        after_answer(move || cal_panel_ref.focus());
                    }
                }
            })
            .child(
                crate::icon("calendar")
                    .size(IconSize::Sm)
                    .color(IconColor::Secondary),
            ),
        move || !frozen(),
        interaction::transparent_fill,
        InteractiveChromeOptions::default(),
    );

    let date_box = view()
        .element_ref(&date_box_ref)
        .style_with(move |s| inline_row(s, effective_rtl()))
        .items_center()
        .gap(px(8.))
        .px(px(8.))
        .min_w(px(0.))
        .w_full()
        .h(move || props.size.get().height())
        .z_index(1)
        .rounded(theme::radius_element)
        .border(px(1.))
        .border_color(move || status_border_color(date_segment_status()))
        .text_color(control_foreground)
        .bg(control_surface)
        .project_data("disabled", props.is_disabled)
        .style_with(|s| theme::transition_surface(s, theme::MotionSpec::FAST))
        .hover(move |s| {
            s.inset_ring(move || {
                if date_focused.get() || !props.is_disabled.get() {
                    px(2.)
                } else {
                    px(0.)
                }
            })
            .inset_ring_color(move || {
                if date_focused.get() {
                    accent_muted()
                } else {
                    hover_inset_ring_color(date_segment_status())
                }
            })
        })
        .focus_within(move |s| {
            s.z_index(2)
                .border_color(move || {
                    let st = date_segment_status();
                    if st.is_some() {
                        status_border_color(st)
                    } else {
                        theme::accent()
                    }
                })
                .inset_ring(px(2.))
                .inset_ring_color(accent_muted)
        })
        .opacity(move || if props.is_disabled.get() { 0.5_f32 } else { 1. })
        .style_when(move || props.is_disabled.get(), |s| s.cursor(Cursor::Default))
        .tooltip(make_disabled_tip())
        .child(calendar_toggle_btn)
        .child(
            input()
                .element_ref(&date_entry_ref)
                .role(AccessibilityRole::Combobox)
                .label(move || format!("{} ({})", field.name(), local("Date", "日期")))
                .accessibility_state(move || AccessibilityState {
                    invalid: date_segment_status()
                        .is_some_and(|s| s.r#type == InputStatusType::Error),
                    busy: busy(),
                    expanded: Some(cal_open.get()),
                    has_popup: true,
                    ..Default::default()
                })
                .optional_accessibility_description(move || {
                    field.description(props.disabled_message.get(), false)
                })
                .focusable(true)
                .project_data("disabled", props.is_disabled)
                .style_when(move || props.is_disabled.get(), |s| s.cursor(Cursor::Default))
                .readonly(frozen)
                .submit_behavior(nsh_core::SubmitBehavior::Submit)
                .min_w(px(0.))
                .flex_1()
                .h(move || px((props.size.get().height().0 - 2.0).max(16.0)))
                .text_size(body_input_font_size)
                .style_with(|s| s.placeholder_color(theme::secondary_foreground))
                .text_color(move || {
                    if date_error.get().is_some() {
                        theme::secondary_foreground()
                    } else {
                        control_foreground()
                    }
                })
                .value(date_display)
                .placeholder(move || {
                    props
                        .placeholder
                        .get()
                        .unwrap_or_else(|| local("Select a date", "选择日期").into())
                        .to_string()
                })
                .on_focus(move || date_focused.set(true))
                .on_change(move |next: &str| {
                    if frozen() {
                        return;
                    }
                    date_draft.set(Some(next.to_owned().into()));
                    if next.trim().is_empty() {
                        set_date_error(None);
                    } else if effective_error_behavior() == EntryErrorBehavior::Complete
                        || date_error.get_untracked().is_some()
                    {
                        validate_and_commit_date_text(next, false);
                    }
                })
                .on_submit(move |val: &str| {
                    if !frozen() {
                        validate_and_commit_date_text(val, true);
                    }
                })
                .on_blur(move || {
                    date_focused.set(false);
                    if let Some(raw) = date_draft.get_untracked()
                        && !frozen()
                    {
                        validate_and_commit_date_text(&raw, true);
                    }
                }),
        );

    let effective_months = computed(move || {
        super::calendar::responsive_months(
            props.number_of_months.get(),
            props.has_week_numbers.get(),
        )
    });
    let cal_presence =
        theme::LayerPresence::new(move || cal_open.get(), theme::DURATION_EXIT, false);
    let date_overlay = when(
        move || cal_presence.rendered.get(),
        move || {
            overlay()
                .closing(move || cal_presence.rendered.get() && !cal_open.get())
                .element_ref(&cal_panel_ref)
                .anchor(&date_box_ref)
                .placement(Placement::Bottom)
                .align(Align::Start)
                .offset(px(6.))
                .margin(px(8.))
                .role(AccessibilityRole::Dialog)
                .label(local("Choose date", "选择日期"))
                .focusable(move || cal_open.get() && cal_auto_focus.get())
                .focus_visible(|s| s.outline(px(2.)).outline_color(theme::focus))
                .w(move || {
                    super::calendar::intrinsic_width(
                        effective_months.get(),
                        props.has_week_numbers.get(),
                    )
                })
                .max_w(relative(1.))
                .max_h(relative(1.))
                .rounded(px(12.))
                .border(px(1.))
                .border_color(theme::portal_border)
                .bg(theme::surface)
                .text_color(theme::portal_foreground)
                .shadow_lg()
                .style_with(move |s| {
                    theme::layer_enter_style(
                        s,
                        cal_presence.entered.get(),
                        theme::LayerMotionPlacement::Below,
                        effective_rtl(),
                    )
                })
                .pointer_events(move || {
                    if cal_open.get() {
                        PointerEvents::Auto
                    } else {
                        PointerEvents::None
                    }
                })
                .accessibility_elements_hidden(move || !cal_open.get())
                .on_press_outside(move |_: &Point<Points>| {
                    cal_open.set(false);
                })
                .on_cancel(move || {
                    cal_open.set(false);
                    owner.run(move || after_answer(move || date_entry_ref.focus()));
                })
                .child(super::table::layer_content(move || {
                    view().p(px(12.)).child(
                        crate::calendar()
                            .mode(CalendarMode::Single)
                            .value(move || {
                                parsed_value()
                                    .map(|dt| CalendarValue::Single(format_iso_date(dt.date())))
                            })
                            .min(move || min_dt().map(|dt| format_iso_date(dt.date())))
                            .max(move || max_dt().map(|dt| format_iso_date(dt.date())))
                            .date_constraints(props.date_constraints)
                            .number_of_months(move || effective_months.get())
                            .week_starts_on(props.week_starts_on)
                            .has_outside_days(props.has_outside_days)
                            .has_week_numbers(props.has_week_numbers)
                            .on_change(move |val: &CalendarValue| {
                                if frozen() {
                                    return;
                                }
                                if let CalendarValue::Single(iso) = val
                                    && let Some(date) = parse_flexible_date(&iso)
                                {
                                    apply_date(date);
                                    cal_open.set(false);
                                    owner.run(move || after_answer(move || date_entry_ref.focus()));
                                }
                            }),
                    )
                }))
        },
    );
    let date_segment = date_box.child(date_overlay);

    let time_box = view()
        .element_ref(&time_box_ref)
        .on_layout(move |bounds: &Bounds<Points>| {
            if bounds.size.width.0 > 0.0 {
                time_box_width.set(bounds.size.width);
            }
        })
        .style_with(move |s| inline_row(s, effective_rtl()))
        .items_center()
        .gap(px(8.))
        .px(px(8.))
        .min_w(px(0.))
        .w_full()
        .h(move || props.size.get().height())
        .z_index(1)
        .rounded(theme::radius_element)
        .border(px(1.))
        .border_color(move || status_border_color(time_segment_status()))
        .text_color(control_foreground)
        .bg(control_surface)
        .project_data("disabled", props.is_disabled)
        .style_with(|s| theme::transition_surface(s, theme::MotionSpec::FAST))
        .hover(move |s| {
            s.inset_ring(move || {
                if time_focused.get() || !props.is_disabled.get() {
                    px(2.)
                } else {
                    px(0.)
                }
            })
            .inset_ring_color(move || {
                if time_focused.get() {
                    accent_muted()
                } else {
                    hover_inset_ring_color(time_segment_status())
                }
            })
        })
        .focus_within(move |s| {
            s.z_index(2)
                .border_color(move || {
                    let st = time_segment_status();
                    if st.is_some() {
                        status_border_color(st)
                    } else {
                        theme::accent()
                    }
                })
                .inset_ring(px(2.))
                .inset_ring_color(accent_muted)
        })
        .opacity(move || if props.is_disabled.get() { 0.5_f32 } else { 1. })
        .style_when(move || props.is_disabled.get(), |s| s.cursor(Cursor::Default))
        .tooltip(make_disabled_tip())
        .child(
            crate::icon("clock")
                .size(IconSize::Sm)
                .color(IconColor::Secondary),
        )
        .child(
            input()
                .element_ref(&time_entry_ref)
                .role(move || {
                    if props.time_option_interval.get().is_some() {
                        AccessibilityRole::Combobox
                    } else {
                        AccessibilityRole::Textbox
                    }
                })
                .label(move || resolved_time_label())
                .accessibility_controls(move || {
                    (time_open.get() && props.time_option_interval.get().is_some())
                        .then_some(time_list_ref)
                })
                .accessibility_active_descendant(move || {
                    if time_open.get() && props.time_option_interval.get().is_some() {
                        active_time_index
                            .get()
                            .and_then(|i| time_option_refs.with(|r| r.get(i).copied()))
                    } else {
                        None
                    }
                })
                .accessibility_state(move || AccessibilityState {
                    invalid: time_segment_status()
                        .is_some_and(|s| s.r#type == InputStatusType::Error),
                    busy: busy(),
                    expanded: props.time_option_interval.get().map(|_| time_open.get()),
                    has_popup: props.time_option_interval.get().is_some(),
                    ..Default::default()
                })
                .optional_accessibility_description(move || {
                    field.description(props.disabled_message.get(), false)
                })
                .focusable(true)
                .project_data("disabled", props.is_disabled)
                .style_when(move || props.is_disabled.get(), |s| s.cursor(Cursor::Default))
                .readonly(frozen)
                .submit_behavior(nsh_core::SubmitBehavior::Submit)
                .min_w(px(0.))
                .flex_1()
                .h(move || px((props.size.get().height().0 - 2.0).max(16.0)))
                .text_size(body_input_font_size)
                .style_with(|s| s.placeholder_color(theme::secondary_foreground))
                .text_color(move || {
                    if time_error.get().is_some() {
                        theme::secondary_foreground()
                    } else {
                        control_foreground()
                    }
                })
                .value(time_display)
                .placeholder(move || {
                    props
                        .time_placeholder
                        .get()
                        .unwrap_or_else(|| local("Select a time", "选择时间").into())
                        .to_string()
                })
                .on_press_down(move || {
                    if props.time_option_interval.get_untracked().is_some()
                        && !frozen()
                        && !time_open.get_untracked()
                    {
                        open_time_listbox();
                    }
                })
                .on_focus(move || time_focused.set(true))
                .on_change(move |next: &str| {
                    if frozen() {
                        return;
                    }
                    time_draft.set(Some(next.to_owned().into()));
                    if time_open.get_untracked()
                        && props.time_option_interval.get_untracked().is_some()
                        && let Some(parsed) = parse_flexible_time(next)
                    {
                        time_highlight_follows_typing.set(true);
                        active_time_index.set(closest_option_index(parsed));
                        reveal_active_time.update(|n| *n += 1);
                    }
                    if next.trim().is_empty() {
                        set_time_error(None);
                    } else if effective_error_behavior() == EntryErrorBehavior::Complete
                        || time_error.get_untracked().is_some()
                    {
                        validate_and_commit_time_text(next, false);
                    }
                })
                .on_submit(move |val: &str| {
                    if frozen() {
                        return;
                    }
                    if time_open.get_untracked()
                        && props.time_option_interval.get_untracked().is_some()
                    {
                        if time_highlight_follows_typing.get_untracked()
                            && time_draft.get_untracked().is_some()
                        {
                            validate_and_commit_time_text(val, true);
                            time_open.set(false);
                            return;
                        }
                        if let Some(idx) = active_time_index.get_untracked() {
                            let options = current_time_options();
                            if let Some(&chosen) = options.get(idx) {
                                apply_time(chosen);
                                time_open.set(false);
                                return;
                            }
                        }
                    }
                    validate_and_commit_time_text(val, true);
                })
                .on_blur(move || {
                    time_focused.set(false);
                    after_answer(move || {
                        if !time_focused.get_untracked() {
                            if time_open.get_untracked() {
                                time_open.set(false);
                            }
                            if let Some(raw) = time_draft.get_untracked()
                                && !frozen()
                            {
                                validate_and_commit_time_text(&raw, true);
                            }
                        }
                    });
                }),
        )
        .child(when(
            move || props.time_option_interval.get().is_some(),
            move || {
                interaction::interactive_chrome(
                    view()
                        .role(AccessibilityRole::Button)
                        .disabled(frozen)
                        .focusable(false)
                        .label(local("Choose preset time", "选择预设时间"))
                        .accessibility_state(move || AccessibilityState {
                            expanded: Some(time_open.get()),
                            ..Default::default()
                        })
                        .w(px(20.))
                        .h(px(20.))
                        .flex_shrink_0()
                        .rounded(theme::radius_inner)
                        .items_center()
                        .justify_center()
                        .style_with(|s| theme::transition_colors(s, theme::MotionSpec::FAST))
                        .on_press(move || {
                            if !frozen() {
                                if time_open.get_untracked() {
                                    time_open.set(false);
                                    time_entry_ref.focus();
                                } else {
                                    open_time_listbox();
                                }
                            }
                        })
                        .child(
                            crate::icon("chevronDown")
                                .size(IconSize::Xsm)
                                .color(IconColor::Secondary),
                        ),
                    move || !frozen(),
                    interaction::transparent_fill,
                    InteractiveChromeOptions::default(),
                )
            },
        ))
        .child(when(
            move || props.has_clear.get() && effective_value().is_some() && !frozen(),
            move || {
                input_clear_button(
                    move || {
                        let label = props.label.get();
                        super::i18n::translate_key_with(
                            "@astryx.dateInput.clear",
                            "Clear {label}",
                            "清除 {label}",
                            &[("label", label.as_str())],
                        )
                        .to_string()
                    },
                    move || {
                        commit_dt(None);
                        focus_date();
                    },
                )
            },
        ))
        .child(when(busy, || crate::spinner().size(SpinnerSize::Sm)))
        .child(when(move || !busy(), move || field.indicator()));

    let time_popup_open = move || time_open.get() && props.time_option_interval.get().is_some();
    let time_presence =
        theme::LayerPresence::new(time_popup_open, theme::DURATION_EXIT, false);
    let time_overlay = when(
        move || time_presence.rendered.get(),
        move || {
            overlay()
                .closing(move || time_presence.rendered.get() && !time_popup_open())
                .anchor(&time_box_ref)
                .placement(Placement::Bottom)
                .align(Align::Start)
                .offset(px(6.))
                .margin(px(8.))
                .min_w(move || time_box_width.get().max(px(140.)))
                .max_w(relative(1.))
                .max_h(relative(1.))
                .rounded(px(12.))
                .border(px(1.))
                .border_color(theme::portal_border)
                .bg(theme::surface)
                .text_color(theme::portal_foreground)
                .shadow_lg()
                .style_with(move |s| {
                    theme::layer_enter_style(
                        s,
                        time_presence.entered.get(),
                        theme::LayerMotionPlacement::Below,
                        effective_rtl(),
                    )
                })
                .pointer_events(move || {
                    if time_popup_open() {
                        PointerEvents::Auto
                    } else {
                        PointerEvents::None
                    }
                })
                .accessibility_elements_hidden(move || !time_popup_open())
                .on_press_outside(move |_: &Point<Points>| {
                    time_open.set(false);
                })
                .on_cancel(move || {
                    time_open.set(false);
                    owner.run(move || after_answer(move || time_entry_ref.focus()));
                })
                .child(super::table::layer_content(move || {
                    let interval = props.time_option_interval.get().unwrap_or(30);
                    let (min_t, max_t) = current_time_bounds();
                    let options = time_preset_options(interval, min_t, max_t);
                    let current_time = parsed_value().map(|dt| dt.time());
                    let fmt = hour_format.get();
                    let secs = props.has_seconds.get();
                    let opt_py = match props.size.get() {
                        FieldSize::Sm => px(4.),
                        FieldSize::Md => px(6.),
                        FieldSize::Lg => px(8.),
                    };
                    let refs: Vec<ElementRef> =
                        (0..options.len()).map(|_| element_ref()).collect();
                    time_option_refs.replace(refs.clone());

                    scroll()
                        .element_ref(&time_list_ref)
                        .role(AccessibilityRole::Listbox)
                        .label(move || {
                            let label = resolved_time_label();
                            super::i18n::translate_key_with(
                                "@astryx.dateTimeInput.timeOptionsLabel",
                                "{label} options",
                                "{label}选项",
                                &[("label", label.as_str())],
                            )
                        })
                        .w_full()
                        .max_h(px(300.))
                        .p(px(4.))
                        .child(
                            view().gap(px(2.)).children(
                                options.into_iter().enumerate().map(move |(idx, t)| {
                                    let label = format_display_time(t, fmt, secs);
                                    let is_selected = current_time == Some(t);
                                    let opt_ref = refs[idx];
                                    interaction::non_focusable_option_press(
                                        view()
                                            .element_ref(&opt_ref)
                                            .role(AccessibilityRole::Option)
                                            .label(label.clone())
                                            .accessibility_state(AccessibilityState {
                                                selected: is_selected,
                                                ..Default::default()
                                            })
                                            .w_full()
                                            .px(px(8.))
                                            .py(opt_py)
                                            .rounded(theme::radius_element)
                                            .style_with(|s| {
                                                theme::transition_colors(s, theme::MotionSpec::FAST)
                                            })
                                            .bg(move || {
                                                if active_time_index.get() == Some(idx) {
                                                    theme::button_hover(AdaptiveColor::TRANSPARENT)
                                                } else {
                                                    AdaptiveColor::TRANSPARENT
                                                }
                                            })
                                            .hover(|s| {
                                                s.bg(|| {
                                                    theme::button_hover(AdaptiveColor::TRANSPARENT)
                                                })
                                            })
                                            .on_mouse_move(move |_: &nsh_core::MouseEvent| {
                                                time_highlight_follows_typing.set(false);
                                                active_time_index.set(Some(idx));
                                            })
                                            .child(
                                                crate::text(label)
                                                    .size(TextSize::Base)
                                                    .weight(if is_selected {
                                                        TextWeight::Medium
                                                    } else {
                                                        TextWeight::Normal
                                                    }),
                                            ),
                                        frozen,
                                        move |_| {
                                            apply_time(t);
                                            time_open.set(false);
                                            time_entry_ref.focus();
                                            owner.run(move || {
                                                after_answer(move || time_entry_ref.focus())
                                            });
                                        },
                                    )
                                }),
                            ),
                        )
                }))
        },
    );
    let time_segment = time_box.child(time_overlay);

    let row = view()
        .app_class(props.control_class_name)
        .inline_style(props.control_style)
        .style_with(move |s| inline_row(s, effective_rtl()))
        .flex_wrap()
        .gap(px(8.))
        .child(
            view()
                .flex_grow(1.0_f32)
                .flex_shrink(1.0_f32)
                .basis(px(196.))
                .min_w(px(0.))
                .child(date_segment),
        )
        .child(
            view()
                .flex_grow(1.0_f32)
                .flex_shrink(1.0_f32)
                .basis(px(196.))
                .min_w(px(0.))
                .child(time_segment),
        );

    field.wrap_sized(
        row,
        focus_date,
        None,
        FieldLabelIds::default(),
        host,
        effective_size,
    )
}
