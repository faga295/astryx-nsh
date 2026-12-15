//! Time input field with typed parsing, 12h/24h formatting, and arrow-key stepping.
use super::action_lifecycle::OptimisticAction;
use super::date_time_core::{
    ControlledValue, TimeHourFormat, TimeInputEntryError, adjust_time, format_display_time,
    format_iso_time, is_complete_time_text, is_time_in_range, parse_flexible_time, parse_iso_time,
    time_error_message,
};
use super::field::{
    FieldLabelIds, accent_muted, announce_busy, body_input_font_size, control_foreground,
    control_surface, effective_rtl, field_props, hover_inset_ring_color, inline_row,
    input_clear_button, input_group_item_class, local, tip,
};
use crate::{
    EntryErrorBehavior, FieldSize, IconColor, IconSize, InputStatus, InputStatusType, SpinnerSize,
    SyncCallbackProp, theme,
};
use chrono::NaiveTime;
use nsh_core::{
    element::{input, spawn},
    prelude::*,
};

#[derive(Clone, Debug, Event)]
pub enum TimeInputEvent {
    #[args(event)]
    Change(Option<SharedString>),
    #[args(event)]
    EntryErrorChange(Option<TimeInputEntryError>),
}

field_props! {
    TimeInputProps {
        #[prop(default)]
        pub value: Prop<ControlledValue<SharedString>>,
        pub default_value: Prop<Option<SharedString>>,
        pub min: Prop<Option<SharedString>>,
        pub max: Prop<Option<SharedString>>,
        #[prop(default)]
        pub has_seconds: Prop<bool>,
        #[prop(default)]
        pub has_clear: Prop<bool>,
        #[prop(default)]
        pub has_auto_focus: Prop<bool>,
        #[prop(default)]
        pub hour_format: Prop<TimeHourFormat>,
        #[prop(default = 1u32)]
        pub increment: Prop<u32>,
        pub placeholder: Prop<Option<SharedString>>,
        pub size: Prop<Option<FieldSize>>,
        #[prop(default)]
        pub is_loading: Prop<bool>,
        pub disabled_message: Prop<Option<SharedString>>,
        pub entry_error_behavior: Prop<Option<EntryErrorBehavior>>,
        pub change_action: Prop<Option<SyncCallbackProp<Option<SharedString>>>>,
        /// NSH utility classes applied to the control surface.
        pub control_class_name: Prop<Option<SharedString>>,
        /// Native style applied to the control surface.
        #[prop(default)]
        pub control_style: Prop<nsh_core::element::Style>,
    }
}

#[component]
pub fn TimeInput(props: TimeInputProps, cx: Scope<TimeInputEvent>) -> impl IntoElement {
    let host = cx.__host();
    let mut field = props.field();
    let input_group = use_context::<super::input_group::InputGroupState>();
    let in_group = input_group.is_some();
    if let Some(group) = input_group {
        let own_disabled = field.disabled;
        field.disabled = Prop::bind(move || own_disabled.get() || group.disabled.get());
    }
    let effective_size = computed(move || {
        props
            .size
            .get()
            .or_else(|| input_group.map(|g| g.size.get()))
            .unwrap_or_default()
    });
    let form_error_behavior = field.form.map(|f| f.entry_errors);
    let effective_error_behavior = move || {
        props
            .entry_error_behavior
            .get_untracked()
            .or_else(|| form_error_behavior.and_then(|p| p.get_untracked()))
            .unwrap_or_default()
    };

    let internal_value = signal(props.default_value.get_untracked());
    let was_controlled = signal(props.value.get_untracked().is_controlled());
    let is_controlled_untracked = move || {
        props.value.get_untracked().is_controlled() || was_controlled.get_untracked()
    };
    let action = OptimisticAction::<Option<SharedString>>::new();
    let effective_value = move || {
        action.value(|| match props.value.get() {
            ControlledValue::Controlled(v) => v,
            ControlledValue::Uncontrolled => {
                if was_controlled.get() {
                    None
                } else {
                    internal_value.get()
                }
            }
        })
    };

    let draft = signal(Option::<SharedString>::None);
    let entry_error = signal(Option::<TimeInputEntryError>::None);
    let focused = signal(false);

    let busy = move || props.is_loading.get() || action.is_pending();
    let frozen = move || field.disabled.get() || busy();
    announce_busy(busy);

    let set_entry_error = move |next: Option<TimeInputEntryError>| {
        if entry_error.get_untracked() != next {
            entry_error.set(next.clone());
            cx.emit(TimeInputEvent::EntryErrorChange(next));
        }
    };

    let prop_sync_init = stored(false);
    effect(move || {
        let next = props.value.get();
        let is_first = !prop_sync_init.replace(true);
        match next {
            ControlledValue::Controlled(_) => {
                if !was_controlled.get_untracked() {
                    was_controlled.set(true);
                }
                if internal_value.get_untracked().is_some() {
                    internal_value.set(None);
                }
            }
            ControlledValue::Uncontrolled => {
                if was_controlled.get_untracked() && internal_value.get_untracked().is_some() {
                    internal_value.set(None);
                }
            }
        }
        if !is_first {
            draft.set(None);
            set_entry_error(None);
        }
    });

    effect(move || {
        if frozen() {
            draft.set(None);
            set_entry_error(None);
        }
    });

    let commit_value = move |next: Option<SharedString>| {
        if frozen() {
            return;
        }
        if !is_controlled_untracked() {
            internal_value.set(next.clone());
        }
        draft.set(None);
        set_entry_error(None);
        cx.emit(TimeInputEvent::Change(next.clone()));
        if let Some(cb) = props.change_action.get_untracked() {
            action.begin_action(next.clone());
            spawn(async move {
                let _ = cb.call(next).await;
                action.end_action();
            });
        }
    };

    let validate_and_commit_text = move |raw: &str, final_commit: bool| {
        if frozen() {
            return;
        }
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            if final_commit {
                commit_value(None);
            } else {
                set_entry_error(None);
            }
            return;
        }
        match parse_flexible_time(trimmed) {
            Some(time) => {
                let min_t = props
                    .min
                    .get_untracked()
                    .as_deref()
                    .and_then(parse_iso_time);
                let max_t = props
                    .max
                    .get_untracked()
                    .as_deref()
                    .and_then(parse_iso_time);
                let iso = format_iso_time(time, props.has_seconds.get_untracked());
                if !is_time_in_range(time, min_t, max_t) {
                    if final_commit
                        || (effective_error_behavior() == EntryErrorBehavior::Complete
                            && is_complete_time_text(
                                trimmed,
                                props.hour_format.get_untracked(),
                                props.has_seconds.get_untracked(),
                            ))
                    {
                        set_entry_error(Some(TimeInputEntryError {
                            kind: "outOfRange".into(),
                            text: trimmed.to_owned().into(),
                            value: Some(iso),
                        }));
                    }
                } else if final_commit {
                    commit_value(Some(iso));
                } else {
                    set_entry_error(None);
                }
            }
            None => {
                if final_commit {
                    set_entry_error(Some(TimeInputEntryError {
                        kind: "unreadable".into(),
                        text: trimmed.to_owned().into(),
                        value: None,
                    }));
                }
            }
        }
    };

    let step_time = move |direction: i32| {
        if frozen() {
            return;
        }
        let step = props.increment.get_untracked().max(1) as i32;
        let min_t = props
            .min
            .get_untracked()
            .as_deref()
            .and_then(parse_iso_time);
        let max_t = props
            .max
            .get_untracked()
            .as_deref()
            .and_then(parse_iso_time);
        let base = effective_value()
            .as_deref()
            .and_then(parse_iso_time)
            .or(min_t)
            .unwrap_or_else(|| NaiveTime::from_hms_opt(0, 0, 0).unwrap());
        let next = adjust_time(base, direction * step, min_t, max_t);
        if is_time_in_range(next, min_t, max_t) {
            commit_value(Some(format_iso_time(
                next,
                props.has_seconds.get_untracked(),
            )));
        }
    };

    effect(move || {
        if !focused.get() || frozen() {
            return;
        }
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
                    if focused.get_untracked() && !frozen() {
                        step_time(dir);
                    }
                },
            );
        }
    });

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
                message: Some(time_error_message(&err.kind)),
            });
        }
        status_prop.get()
    });

    let display_text = move || -> String {
        if let Some(d) = draft.get() {
            return d.to_string();
        }
        match effective_value().as_deref().and_then(parse_iso_time) {
            Some(t) => format_display_time(t, props.hour_format.get(), props.has_seconds.get())
                .to_string(),
            None => String::new(),
        }
    };

    let entry_ref = element_ref();
    let focus_entry = move || entry_ref.focus();

    let placeholder_text = move || {
        props
            .placeholder
            .get()
            .unwrap_or_else(|| local("Select a time", "选择时间").into())
            .to_string()
    };

    let disabled_tip = tip(move || {
        if field.disabled.get() {
            props.disabled_message.get().unwrap_or_default()
        } else {
            SharedString::default()
        }
    });

    let mut input_row = view()
        .app_class(move || {
            let extra = in_group.then(input_group_item_class);
            match (props.control_class_name.get(), extra) {
                (Some(c), Some(e)) => Some(format!("{c} {e}").into()),
                (Some(c), None) => Some(c),
                (None, Some(e)) => Some(e),
                (None, None) => None,
            }
        })
        .inline_style(props.control_style)
        .style_with(move |s| inline_row(s, effective_rtl()))
        .items_center()
        .gap(px(8.))
        .px(px(8.))
        .h(move || effective_size.get().height())
        .z_index(1)
        .rounded(theme::radius_element)
        .border(px(1.))
        .border_color(move || field.status_color())
        .bg(control_surface)
        .text_color(control_foreground)
        .project_data("disabled", field.disabled)
        .style_with(|s| theme::transition_surface(s, theme::MotionSpec::FAST))
        .hover(move |s| {
            s.inset_ring(move || {
                if focused.get() || !field.disabled.get() {
                    px(2.)
                } else {
                    px(0.)
                }
            })
            .inset_ring_color(move || {
                if focused.get() {
                    accent_muted()
                } else {
                    hover_inset_ring_color(field.status.get())
                }
            })
        })
        .focus_within(move |s| {
            s.z_index(2)
                .border_color(move || {
                    if field.status.get().is_some() {
                        field.status_color()
                    } else {
                        theme::accent()
                    }
                })
                .inset_ring(px(2.))
                .inset_ring_color(accent_muted)
        })
        .opacity(move || if field.disabled.get() { 0.5_f32 } else { 1. })
        .style_when(move || field.disabled.get(), |s| s.cursor(Cursor::Default))
        .tooltip(disabled_tip)
        .child(
            crate::icon("clock")
                .size(IconSize::Sm)
                .color(IconColor::Secondary),
        )
        .child(
            input()
                .element_ref(&entry_ref)
                .label(move || field.name())
                .accessibility_state(move || AccessibilityState {
                    invalid: field.invalid(),
                    busy: busy(),
                    ..Default::default()
                })
                .optional_accessibility_description(move || {
                    field.description(props.disabled_message.get(), false)
                })
                .focusable(true)
                .project_data("disabled", field.disabled)
                .style_when(move || field.disabled.get(), |s| s.cursor(Cursor::Default))
                .readonly(frozen)
                .submit_behavior(nsh_core::SubmitBehavior::Submit)
                .auto_focus(props.has_auto_focus)
                .min_w(px(0.))
                .flex_1()
                .h(move || px((effective_size.get().height().0 - 2.0).max(16.0)))
                .text_size(body_input_font_size)
                .style_with(|s| s.placeholder_color(theme::secondary_foreground))
                .text_color(move || {
                    if entry_error.get().is_some() {
                        theme::secondary_foreground()
                    } else {
                        control_foreground()
                    }
                })
                .value(display_text)
                .placeholder(placeholder_text)
                .on_focus(move || focused.set(true))
                .on_change(move |next: &str| {
                    if frozen() {
                        return;
                    }
                    draft.set(Some(next.to_owned().into()));
                    if next.trim().is_empty() {
                        set_entry_error(None);
                    } else if effective_error_behavior() == EntryErrorBehavior::Complete
                        || entry_error.get_untracked().is_some()
                    {
                        validate_and_commit_text(next, false);
                    }
                })
                .on_submit(move |val: &str| {
                    if !frozen() {
                        validate_and_commit_text(val, true);
                    }
                })
                .on_blur(move || {
                    focused.set(false);
                    if let Some(raw) = draft.get_untracked()
                        && !frozen()
                    {
                        validate_and_commit_text(&raw, true);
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
            move || {
                props.has_clear.get()
                    && (effective_value().is_some()
                        || draft.get().as_deref().is_some_and(|s| !s.is_empty()))
                    && !frozen()
            },
            move || {
                input_clear_button(
                    move || local("Clear time", "清除时间").to_owned(),
                    move || {
                        commit_value(None);
                        focus_entry();
                    },
                )
            },
        ))
        .child(when(busy, || crate::spinner().size(SpinnerSize::Sm)))
        .child(when(move || !busy(), move || field.indicator()));

    if in_group {
        input_row = input_row
            .min_w(px(0.))
            .w(move || field.width.get().map_or(Length::Auto, Length::from))
            .style_when(move || field.width.get().is_none(), |s| s.flex_1())
            .style_when(
                move || field.width.get().is_some(),
                |s| s.flex_shrink(1.0_f32),
            );
        input_row.into_element()
    } else {
        input_row = input_row.min_w(px(120.));
        field
            .wrap_sized(
                input_row,
                focus_entry,
                None,
                FieldLabelIds::default(),
                host,
                effective_size,
            )
            .into_element()
    }
}
