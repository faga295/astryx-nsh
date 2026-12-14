//! Single-date form field with typed entry validation and calendar popover.
use super::action_lifecycle::OptimisticAction;
use super::calendar::{CalendarMode, CalendarValue};
use super::date_time_core::{
    DateInputEntryError, DateInputFormat, DayOfWeek, date_error_message,
    format_date_display, format_iso_date, parse_flexible_date, parse_iso_date,
};
use super::field::{FieldLabelIds, announce_busy, field_props, local, tip};
use crate::{
    EntryErrorBehavior, FieldSize, IconSize, InputStatus, InputStatusType, LayerPlacement,
    NodeContent, SpinnerSize, SyncCallbackProp, theme,
};
use nsh_core::{element::{input, spawn}, prelude::*};

#[derive(Clone, Debug, Event)]
pub enum DateInputEvent {
    #[args(event)]
    Change(Option<SharedString>),
    #[args(event)]
    EntryErrorChange(Option<DateInputEntryError>),
}

field_props! {
    DateInputProps {
        pub value: Prop<Option<SharedString>>,
        pub default_value: Prop<Option<SharedString>>,
        pub min: Prop<Option<SharedString>>,
        pub max: Prop<Option<SharedString>>,
        pub placeholder: Prop<Option<SharedString>>,
        #[prop(default)]
        pub size: Prop<FieldSize>,
        #[prop(default)]
        pub format: Prop<DateInputFormat>,
        #[prop(default)]
        pub has_clear: Prop<bool>,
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
pub fn DateInput(props: DateInputProps, cx: Scope<DateInputEvent>) -> impl IntoElement {
    let host = cx.__host();
    let internal_value = signal(props.default_value.get_untracked());
    let action = OptimisticAction::<Option<SharedString>>::new();
    let effective_value = move || {
        action.value(|| props.value.get().or_else(|| internal_value.get()))
    };

    let open = signal(false);
    let draft = signal(Option::<SharedString>::None);
    let entry_error = signal(Option::<DateInputEntryError>::None);
    let focused = signal(false);

    let busy = move || props.is_loading.get() || action.is_pending();
    let frozen = move || props.is_disabled.get() || busy();
    announce_busy(busy);

    let set_entry_error = move |next: Option<DateInputEntryError>| {
        if entry_error.get_untracked() != next {
            entry_error.set(next.clone());
            cx.emit(DateInputEvent::EntryErrorChange(next));
        }
    };

    let commit_value = move |next: Option<SharedString>| {
        if props.value.get_untracked().is_none() {
            internal_value.set(next.clone());
        }
        draft.set(None);
        set_entry_error(None);
        cx.emit(DateInputEvent::Change(next.clone()));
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
        match parse_flexible_date(trimmed) {
            Some(date) => {
                let min_d = props.min.get_untracked().as_deref().and_then(parse_iso_date);
                let max_d = props.max.get_untracked().as_deref().and_then(parse_iso_date);
                let iso = format_iso_date(date);
                let out_of_range =
                    min_d.is_some_and(|lo| date < lo) || max_d.is_some_and(|hi| date > hi);
                if out_of_range {
                    if final_commit
                        || props.entry_error_behavior.get_untracked()
                            == EntryErrorBehavior::Complete
                    {
                        set_entry_error(Some(DateInputEntryError {
                            kind: "outOfRange".into(),
                            text: trimmed.to_owned().into(),
                            date: Some(iso),
                        }));
                    }
                } else {
                    commit_value(Some(iso));
                }
            }
            None => {
                if final_commit {
                    set_entry_error(Some(DateInputEntryError {
                        kind: "unreadable".into(),
                        text: trimmed.to_owned().into(),
                        date: None,
                    }));
                }
            }
        }
    };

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

    let display_text = move || -> String {
        if let Some(d) = draft.get() {
            return d.to_string();
        }
        match effective_value().as_deref().and_then(parse_iso_date) {
            Some(date) => format_date_display(date, props.format.get()).to_string(),
            None => String::new(),
        }
    };

    let entry_ref = element_ref();
    let focus_entry = move || entry_ref.focus();

    let placeholder_text = move || {
        props
            .placeholder
            .get()
            .unwrap_or_else(|| local("Select a date", "选择日期").into())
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
        .min_w(px(180.))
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
                    } else if props.entry_error_behavior.get_untracked()
                        == EntryErrorBehavior::Complete
                    {
                        if let Some(d) = parse_flexible_date(next) {
                            let min_d =
                                props.min.get_untracked().as_deref().and_then(parse_iso_date);
                            let max_d =
                                props.max.get_untracked().as_deref().and_then(parse_iso_date);
                            if min_d.is_some_and(|lo| d < lo) || max_d.is_some_and(|hi| d > hi) {
                                set_entry_error(Some(DateInputEntryError {
                                    kind: "outOfRange".into(),
                                    text: next.trim().to_owned().into(),
                                    date: Some(format_iso_date(d)),
                                }));
                            } else {
                                set_entry_error(None);
                            }
                        }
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
                    .label(local("Clear date", "清除日期"))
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
        .child(when(move || !busy(), move || field.indicator()))
        .child(
            view()
                .role(AccessibilityRole::Button)
                .focusable(move || !frozen())
                .label(local("Open calendar", "打开日历"))
                .accessibility_state(move || AccessibilityState {
                    expanded: Some(open.get()),
                    disabled: frozen(),
                    ..Default::default()
                })
                .w(px(24.))
                .h(px(24.))
                .rounded(px(4.))
                .items_center()
                .justify_center()
                .hover(move |h| if !frozen() { h.bg(theme::neutral) } else { h })
                .text_color(theme::foreground)
                .on_press(move || {
                    if !frozen() {
                        open.set(!open.get_untracked());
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
    let popover = crate::popover()
        .is_enabled(false)
        .is_open(move || Some(open.get()))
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
        .on_open_change(move |next: &bool| open.set(*next))
        .content(move || {
            NodeContent::element(
                crate::calendar()
                    .mode(CalendarMode::Single)
                    .value(move || effective_value().map(CalendarValue::Single))
                    .min(props.min)
                    .max(props.max)
                    .number_of_months(move || effective_months.get())
                    .week_starts_on(props.week_starts_on)
                    .has_outside_days(props.has_outside_days)
                    .has_week_numbers(props.has_week_numbers)
                    .on_change(move |val: &CalendarValue| {
                        if let CalendarValue::Single(iso) = val {
                            commit_value(Some(iso.clone()));
                            open.set(false);
                        }
                    }),
            )
        })
        .child(input_row);

    field.wrap(popover, focus_entry, None, FieldLabelIds::default(), host)
}
