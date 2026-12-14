//! Time input field with typed parsing, 12h/24h formatting, and arrow-key stepping.
use super::action_lifecycle::OptimisticAction;
use super::date_time_core::{
    TimeHourFormat, TimeInputEntryError, adjust_time, format_display_time,
    format_iso_time, is_time_in_range, parse_flexible_time, parse_iso_time, time_error_message,
};
use super::field::{FieldLabelIds, announce_busy, field_props, local, tip};
use crate::{
    EntryErrorBehavior, FieldSize, IconSize, InputStatus, InputStatusType, SpinnerSize,
    SyncCallbackProp, theme,
};
use chrono::NaiveTime;
use nsh_core::{element::{input, spawn}, prelude::*};

#[derive(Clone, Debug, Event)]
pub enum TimeInputEvent {
    #[args(event)]
    Change(Option<SharedString>),
    #[args(event)]
    EntryErrorChange(Option<TimeInputEntryError>),
}

field_props! {
    TimeInputProps {
        pub value: Prop<Option<SharedString>>,
        pub default_value: Prop<Option<SharedString>>,
        pub min: Prop<Option<SharedString>>,
        pub max: Prop<Option<SharedString>>,
        #[prop(default)]
        pub has_seconds: Prop<bool>,
        #[prop(default)]
        pub has_clear: Prop<bool>,
        #[prop(default)]
        pub hour_format: Prop<TimeHourFormat>,
        #[prop(default = 1u32)]
        pub increment: Prop<u32>,
        pub placeholder: Prop<Option<SharedString>>,
        #[prop(default)]
        pub size: Prop<FieldSize>,
        #[prop(default)]
        pub is_loading: Prop<bool>,
        pub disabled_message: Prop<Option<SharedString>>,
        #[prop(default)]
        pub entry_error_behavior: Prop<EntryErrorBehavior>,
        pub change_action: Prop<Option<SyncCallbackProp<Option<SharedString>>>>,
    }
}

#[component]
pub fn TimeInput(props: TimeInputProps, cx: Scope<TimeInputEvent>) -> impl IntoElement {
    let host = cx.__host();
    let internal_value = signal(props.default_value.get_untracked());
    let action = OptimisticAction::<Option<SharedString>>::new();
    let effective_value = move || {
        action.value(|| props.value.get().or_else(|| internal_value.get()))
    };

    let draft = signal(Option::<SharedString>::None);
    let entry_error = signal(Option::<TimeInputEntryError>::None);
    let focused = signal(false);

    let busy = move || props.is_loading.get() || action.is_pending();
    let frozen = move || props.is_disabled.get() || busy();
    announce_busy(busy);

    let set_entry_error = move |next: Option<TimeInputEntryError>| {
        if entry_error.get_untracked() != next {
            entry_error.set(next.clone());
            cx.emit(TimeInputEvent::EntryErrorChange(next));
        }
    };

    let commit_value = move |next: Option<SharedString>| {
        if props.value.get_untracked().is_none() {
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
                let min_t = props.min.get_untracked().as_deref().and_then(parse_iso_time);
                let max_t = props.max.get_untracked().as_deref().and_then(parse_iso_time);
                let iso = format_iso_time(time, props.has_seconds.get_untracked());
                if !is_time_in_range(time, min_t, max_t) {
                    if final_commit
                        || props.entry_error_behavior.get_untracked()
                            == EntryErrorBehavior::Complete
                    {
                        set_entry_error(Some(TimeInputEntryError {
                            kind: "outOfRange".into(),
                            text: trimmed.to_owned().into(),
                            value: Some(iso),
                        }));
                    }
                } else {
                    commit_value(Some(iso));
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
        let min_t = props.min.get_untracked().as_deref().and_then(parse_iso_time);
        let max_t = props.max.get_untracked().as_deref().and_then(parse_iso_time);
        let base = effective_value()
            .as_deref()
            .and_then(parse_iso_time)
            .or(min_t)
            .unwrap_or_else(|| NaiveTime::from_hms_opt(0, 0, 0).unwrap());
        let next = adjust_time(base, direction * step, min_t, max_t);
        commit_value(Some(format_iso_time(
            next,
            props.has_seconds.get_untracked(),
        )));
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
                if focused.get_untracked() {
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
        if props.is_disabled.get() {
            props.disabled_message.get().unwrap_or_default()
        } else {
            SharedString::default()
        }
    });

    let input_row = view()
        .flex_row()
        .items_center()
        .gap(px(6.))
        .px(px(10.))
        .min_w(px(140.))
        .h(move || props.size.get().height())
        .rounded(px(10.))
        .border_1()
        .border_color(move || {
            if focused.get() && !field.invalid() {
                theme::focus()
            } else {
                field.status_color()
            }
        })
        .bg(move || {
            if props.is_disabled.get() {
                theme::neutral()
            } else {
                theme::surface()
            }
        })
        .tooltip(disabled_tip)
        .child(crate::icon("clock").size(IconSize::Sm))
        .child(
            input()
                .element_ref(&entry_ref)
                .label(move || field.name())
                .accessibility_state(move || AccessibilityState {
                    invalid: field.invalid(),
                    disabled: props.is_disabled.get(),
                    busy: busy(),
                    ..Default::default()
                })
                .optional_accessibility_description(move || {
                    field.description(props.disabled_message.get(), false)
                })
                .disabled(props.is_disabled)
                .readonly(frozen)
                .min_w(px(0.))
                .flex_1()
                .text_color(theme::foreground)
                .text_size(px(14.))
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
                view()
                    .role(AccessibilityRole::Button)
                    .focusable(true)
                    .label(local("Clear time", "清除时间"))
                    .w(px(20.))
                    .h(px(20.))
                    .rounded(px(4.))
                    .items_center()
                    .justify_center()
                    .hover(|s| s.bg(theme::neutral))
                    .on_press(move || {
                        commit_value(None);
                        focus_entry();
                    })
                    .child(crate::icon("close").size(IconSize::Xsm))
            },
        ))
        .child(when(busy, || crate::spinner().size(SpinnerSize::Sm)))
        .child(when(move || !busy(), move || field.indicator()));

    field.wrap(input_row, focus_entry, None, FieldLabelIds::default(), host)
}
