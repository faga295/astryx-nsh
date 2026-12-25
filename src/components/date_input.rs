//! Single-date form field with typed entry validation and calendar popover.
use super::action_lifecycle::OptimisticAction;
use super::calendar::{CalendarMode, CalendarValue};
use super::date_time_core::{
    ControlledState, ControlledValue, DateConstraint, DateInputEntryError, DateInputFormat,
    DayOfWeek, date_error_message, date_passes_constraints, format_date_display, format_iso_date,
    is_complete_date_text, parse_flexible_date, parse_iso_date,
};
use super::field::{
    FieldLabelIds, accent_muted, announce_busy, body_input_font_size, control_foreground,
    control_surface, effective_rtl, field_props, hover_inset_ring_color, inline_row,
    input_clear_button, input_group_item_class, local, tip,
};
use super::interaction::{self, InteractiveChromeOptions};
use crate::{
    EntryErrorBehavior, FieldSize, IconColor, IconSize, InputStatus, InputStatusType,
    SpinnerSize, SyncCallbackProp, theme,
};
use nsh_core::{
    element::{input, overlay, spawn},
    prelude::*,
};

#[derive(Clone, Debug, Event)]
pub enum DateInputEvent {
    #[args(event)]
    Change(Option<SharedString>),
    #[args(event)]
    EntryErrorChange(Option<DateInputEntryError>),
}

field_props! {
    DateInputProps {
        #[prop(default)]
        pub value: Prop<ControlledValue<SharedString>>,
        pub default_value: Prop<Option<SharedString>>,
        pub min: Prop<Option<SharedString>>,
        pub max: Prop<Option<SharedString>>,
        /// Custom date constraint functions. A date is disabled if any predicate returns `false`.
        #[prop(default)]
        pub date_constraints: Prop<Vec<DateConstraint>>,
        pub placeholder: Prop<Option<SharedString>>,
        pub size: Prop<Option<FieldSize>>,
        #[prop(default)]
        pub format: Prop<DateInputFormat>,
        #[prop(default)]
        pub has_clear: Prop<bool>,
        #[prop(default)]
        pub has_auto_focus: Prop<bool>,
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
        /// NSH utility classes applied to the control surface.
        pub control_class_name: Prop<Option<SharedString>>,
        /// Native style applied to the control surface.
        #[prop(default)]
        pub control_style: Prop<nsh_core::element::Style>,
    }
}

#[component]
pub fn DateInput(props: DateInputProps, cx: Scope<DateInputEvent>) -> impl IntoElement {
    let host = cx.__host();
    let owner = Owner::current();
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

    let open = signal(false);
    let cal_auto_focus = signal(false);
    let draft = signal(Option::<SharedString>::None);
    let entry_error = signal(Option::<DateInputEntryError>::None);
    let focused = signal(false);
    let validation_gen = stored(0u64);
    let anchor_ref = element_ref();
    let cal_panel_ref = element_ref();

    let set_entry_error = move |next: Option<DateInputEntryError>| {
        if entry_error.get_untracked() != next {
            entry_error.set(next.clone());
            cx.emit(DateInputEvent::EntryErrorChange(next));
        }
    };

    let controlled = ControlledState::new(props.value, props.default_value, move || {
        validation_gen.with(|g| *g += 1);
        draft.set(None);
        set_entry_error(None);
    });
    let action = OptimisticAction::<Option<SharedString>>::new();
    let effective_value = move || action.value(|| controlled.get());
    let valid_value = move || effective_value().filter(|s| parse_iso_date(s).is_some());

    let busy = move || props.is_loading.get() || action.is_pending();
    let frozen = move || field.disabled.get() || busy();
    announce_busy(busy);

    effect(move || {
        if frozen() {
            validation_gen.with(|g| *g += 1);
            if open.get_untracked() {
                open.set(false);
            }
            draft.set(None);
            set_entry_error(None);
        }
    });

    effect(move || {
        if !focused.get() || frozen() {
            return;
        }
        if !open.get() {
            on_key_with(
                "down",
                KeyOptions {
                    when: nsh_core::keymap::When::Always,
                    for_focus: true,
                    ..Default::default()
                },
                move |_| {
                    if focused.get_untracked() && !frozen() {
                        cal_auto_focus.set(false);
                        open.set(true);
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
                    open.set(false);
                },
            );
        }
    });

    let commit_value = move |next: Option<SharedString>| {
        if frozen() {
            return;
        }
        validation_gen.with(|g| *g += 1);
        controlled.commit_internal(next.clone());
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
                commit_value(None);
            } else {
                set_entry_error(None);
            }
            return;
        }
        if !final_commit && !is_complete_date_text(trimmed) {
            return;
        }
        match parse_flexible_date(trimmed) {
            Some(date) => {
                let min_d = props
                    .min
                    .get_untracked()
                    .as_deref()
                    .and_then(parse_iso_date);
                let max_d = props
                    .max
                    .get_untracked()
                    .as_deref()
                    .and_then(parse_iso_date);
                let iso = format_iso_date(date);
                let out_of_range =
                    min_d.is_some_and(|lo| date < lo) || max_d.is_some_and(|hi| date > hi);
                if out_of_range {
                    if final_commit || effective_error_behavior() == EntryErrorBehavior::Complete {
                        set_entry_error(Some(DateInputEntryError {
                            kind: "outOfRange".into(),
                            text: trimmed.to_owned().into(),
                            date: Some(iso),
                        }));
                    }
                    return;
                }
                let constraints = props.date_constraints.get_untracked();
                if constraints.is_empty() {
                    if final_commit {
                        commit_value(Some(iso));
                    } else {
                        set_entry_error(None);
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
                            set_entry_error(Some(DateInputEntryError {
                                kind: "unavailable".into(),
                                text: trimmed_owned,
                                date: Some(iso),
                            }));
                        }
                    } else if final_commit {
                        commit_value(Some(iso));
                    } else {
                        set_entry_error(None);
                    }
                });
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

    if let Some(group) = use_context::<super::input_group::InputGroupRejections>() {
        let id = group.register(move || {
            if frozen() {
                return None;
            }
            let err = entry_error.get()?;
            if let Some(s) = props.status.get()
                && s.r#type == InputStatusType::Error
                && s.message.as_ref().is_some_and(|m| !m.is_empty())
            {
                return None;
            }
            Some(date_error_message(&err.kind).into())
        });
        cleanup(move || group.release(id));
    }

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
        if field.disabled.get() {
            props.disabled_message.get().unwrap_or_default()
        } else {
            SharedString::default()
        }
    });

    let calendar_toggle_btn = interaction::interactive_chrome(
        view()
            .role(AccessibilityRole::Button)
            .disabled(frozen)
            .focusable(move || !frozen())
            .label(move || {
                if open.get() {
                    local("Close calendar", "关闭日历")
                } else {
                    local("Open calendar", "打开日历")
                }
            })
            .accessibility_state(move || AccessibilityState {
                expanded: Some(open.get()),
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
                    let next = !open.get_untracked();
                    cal_auto_focus.set(next);
                    open.set(next);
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

    let mut input_row = view()
        .element_ref(&anchor_ref)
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
        .z_index(move || if focused.get() { 2 } else { 1 })
        .rounded(theme::radius_element)
        .border(px(1.))
        .border_color(move || {
            if field.status.get().is_some() || !focused.get() {
                field.status_color()
            } else {
                theme::accent()
            }
        })
        .inset_ring(move || if focused.get() { px(2.) } else { px(0.) })
        .inset_ring_color(accent_muted)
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
        .opacity(move || if field.disabled.get() { 0.5_f32 } else { 1. })
        .style_when(move || field.disabled.get(), |s| s.cursor(Cursor::Default))
        .tooltip(disabled_tip)
        .child(calendar_toggle_btn)
        .child(
            input()
                .element_ref(&entry_ref)
                .role(AccessibilityRole::Combobox)
                .label(move || field.name())
                .accessibility_state(move || AccessibilityState {
                    invalid: field.invalid(),
                    busy: busy(),
                    expanded: Some(open.get()),
                    has_popup: true,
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
                }),
        )
        .child(when(
            move || {
                props.has_clear.get()
                    && (valid_value().is_some()
                        || draft.get().as_deref().is_some_and(|s| !s.is_empty()))
                    && !frozen()
            },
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
    } else {
        input_row = input_row.min_w(px(180.));
    }

    let effective_months = computed(move || {
        super::calendar::responsive_months(
            props.number_of_months.get(),
            props.has_week_numbers.get(),
        )
    });
    let calendar_presence =
        theme::LayerPresence::new(move || open.get(), theme::DURATION_EXIT, false);
    let calendar_overlay = when(
        move || calendar_presence.rendered.get(),
        move || {
            overlay()
                .closing(move || calendar_presence.rendered.get() && !open.get())
                .element_ref(&cal_panel_ref)
                .anchor(&anchor_ref)
                .placement(Placement::Bottom)
                .align(Align::Start)
                .offset(px(6.))
                .margin(px(8.))
                .role(AccessibilityRole::Dialog)
                .label(local("Choose date", "选择日期"))
                .focusable(move || open.get() && cal_auto_focus.get())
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
                        calendar_presence.entered.get(),
                        theme::LayerMotionPlacement::Below,
                        effective_rtl(),
                    )
                })
                .pointer_events(move || {
                    if open.get() {
                        PointerEvents::Auto
                    } else {
                        PointerEvents::None
                    }
                })
                .accessibility_elements_hidden(move || !open.get())
                .on_press_outside(move |_: &Point<Points>| {
                    open.set(false);
                })
                .on_cancel(move || {
                    open.set(false);
                    owner.run(move || after_answer(move || entry_ref.focus()));
                })
                .child(super::table::layer_content(move || {
                    view().p(px(12.)).child(
                        crate::calendar()
                            .mode(CalendarMode::Single)
                            .value(move || valid_value().map(CalendarValue::Single))
                            .min(props.min)
                            .max(props.max)
                            .date_constraints(props.date_constraints)
                            .number_of_months(move || effective_months.get())
                            .week_starts_on(props.week_starts_on)
                            .has_outside_days(props.has_outside_days)
                            .has_week_numbers(props.has_week_numbers)
                            .on_change(move |val: &CalendarValue| {
                                if frozen() {
                                    return;
                                }
                                if let CalendarValue::Single(iso) = val {
                                    commit_value(Some(iso.clone()));
                                    open.set(false);
                                    owner.run(move || after_answer(move || entry_ref.focus()));
                                }
                            }),
                    )
                }))
        },
    );

    let control = interaction::non_button_pointer_activate(input_row, frozen, move |_| {
        if !open.get_untracked() {
            cal_auto_focus.set(false);
            open.set(true);
            if !focused.get_untracked() {
                entry_ref.focus();
            }
        }
    })
    .child(calendar_overlay);

    if in_group {
        control.into_element()
    } else {
        field
            .wrap_sized(
                control,
                focus_entry,
                None,
                FieldLabelIds::default(),
                host,
                effective_size,
            )
            .into_element()
    }
}
