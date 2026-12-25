//! Date range picker field with popover range calendar and quick-select presets.
use super::action_lifecycle::OptimisticAction;
use super::calendar::{CalendarMode, CalendarValue};
use super::date_time_core::{
    ControlledState, ControlledValue, DateConstraint, DateRange, DayOfWeek,
    date_passes_constraints, format_range_display, is_range_valid, parse_iso_date,
    parse_iso_range, today_date,
};
use super::field::{
    FieldLabelIds, accent_muted, announce_busy, body_input_font_size, control_foreground,
    control_surface, effective_rtl, field_props, hover_inset_ring_color, inline_row,
    input_clear_button, local, tip,
};
use super::interaction::{self, DisabledTabStop, FocusRingTone};
use crate::{
    FieldSize, IconColor, IconSize, LayerPlacement, NodeContent, SpinnerSize, SyncCallbackProp,
    theme,
};
use nsh_core::{
    AccessibilityCurrent,
    element::{JsHost, JsIn, JsOwned, JsValue, PropError, TsTypes, spawn},
    prelude::*,
};
use std::collections::HashSet;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DateRangePreset {
    pub label: SharedString,
    pub range: DateRange,
}

impl DateRangePreset {
    pub fn new(
        label: impl Into<SharedString>,
        start: impl Into<SharedString>,
        end: impl Into<SharedString>,
    ) -> Self {
        Self {
            label: label.into(),
            range: DateRange {
                start: start.into(),
                end: end.into(),
            },
        }
    }
}

impl JsValue for DateRangePreset {
    fn ts_type(types: &mut TsTypes) -> String {
        DateRange::ts_type(types);
        types.declare("DateRangePreset", |_| {
            "export interface DateRangePreset { label: string; range?: DateRange; start?: string; end?: string; }".into()
        })
    }

    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        let label_owned = value.field("label")?;
        let label = SharedString::from_js(label_owned.get())?;
        let range_owned = value.field("range")?;
        let range_field = range_owned.get();
        let range = if !range_field.is_nullish() {
            DateRange::from_js(range_field)?
        } else {
            let start_owned = value.field("start")?;
            let end_owned = value.field("end")?;
            DateRange {
                start: SharedString::from_js(start_owned.get())?,
                end: SharedString::from_js(end_owned.get())?,
            }
        };
        Ok(Self { label, range })
    }

    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        let obj = JsOwned::new(host, host.new_object()?);
        host.set_field(obj.get().raw(), "label", self.label.to_js(host)?.into_raw())?;
        host.set_field(obj.get().raw(), "range", self.range.to_js(host)?.into_raw())?;
        host.set_field(
            obj.get().raw(),
            "start",
            self.range.start.to_js(host)?.into_raw(),
        )?;
        host.set_field(
            obj.get().raw(),
            "end",
            self.range.end.to_js(host)?.into_raw(),
        )?;
        Ok(obj)
    }
}

#[derive(Clone, Debug, Event)]
pub enum DateRangeInputEvent {
    #[args(event)]
    Change(Option<DateRange>),
}

field_props! {
    DateRangeInputProps {
        #[prop(default)]
        pub value: Prop<ControlledValue<DateRange>>,
        pub default_value: Prop<Option<DateRange>>,
        pub min: Prop<Option<SharedString>>,
        pub max: Prop<Option<SharedString>>,
        /// Custom date constraint functions. A date is disabled if any predicate returns `false`.
        #[prop(default)]
        pub date_constraints: Prop<Vec<DateConstraint>>,
        pub min_range_span: Prop<Option<u32>>,
        pub max_range_span: Prop<Option<u32>>,
        #[prop(default)]
        pub presets: Prop<Vec<DateRangePreset>>,
        #[prop(default = true)]
        pub has_clear: Prop<bool>,
        pub placeholder: Prop<Option<SharedString>>,
        #[prop(default)]
        pub size: Prop<FieldSize>,
        #[prop(default = 2u32)]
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
        pub change_action: Prop<Option<SyncCallbackProp<Option<DateRange>>>>,
        /// NSH utility classes applied to the control surface.
        pub control_class_name: Prop<Option<SharedString>>,
        /// Native style applied to the control surface.
        #[prop(default)]
        pub control_style: Prop<nsh_core::element::Style>,
    }
}

#[component]
pub fn DateRangeInput(
    props: DateRangeInputProps,
    cx: Scope<DateRangeInputEvent>,
) -> impl IntoElement {
    let host = cx.__host();
    let owner = Owner::current();
    let field = props.field();
    let effective_size = computed(move || props.size.get());

    let controlled = ControlledState::new(props.value, props.default_value, || {});
    let action = OptimisticAction::<Option<DateRange>>::new();
    let effective_value = move || action.value(|| controlled.get());
    let valid_value = move || effective_value().filter(|r| parse_iso_range(r).is_some());

    let open = signal(false);
    let focused = signal(false);
    let trigger_ref = element_ref();
    let constrained_presets = signal(HashSet::<usize>::new());
    let preset_constraint_gen = stored(0u64);

    let busy = move || props.is_loading.get() || action.is_pending();
    let frozen = move || props.is_disabled.get() || busy();
    announce_busy(busy);

    effect(move || {
        if frozen() && open.get_untracked() {
            open.set(false);
        }
    });

    // Evaluate `dateConstraints` for preset start/end dates.
    effect(move || {
        let constraints = props.date_constraints.get();
        let presets = props.presets.get();
        let next_gen = preset_constraint_gen.with(|g| {
            *g += 1;
            *g
        });
        if constraints.is_empty() || presets.is_empty() {
            if !constrained_presets.get_untracked().is_empty() {
                constrained_presets.set(HashSet::new());
            }
            return;
        }
        spawn(async move {
            let mut blocked = HashSet::new();
            for (idx, preset) in presets.iter().enumerate() {
                let Some(start) = parse_iso_date(&preset.range.start) else {
                    blocked.insert(idx);
                    continue;
                };
                let Some(end) = parse_iso_date(&preset.range.end) else {
                    blocked.insert(idx);
                    continue;
                };
                if !date_passes_constraints(&constraints, start).await
                    || !date_passes_constraints(&constraints, end).await
                {
                    blocked.insert(idx);
                }
            }
            if preset_constraint_gen.get() == next_gen {
                constrained_presets.set(blocked);
            }
        });
    });

    let commit_range = move |next: Option<DateRange>| {
        if frozen() {
            return;
        }
        controlled.commit_internal(next.clone());
        cx.emit(DateRangeInputEvent::Change(next.clone()));
        if let Some(cb) = props.change_action.get_untracked() {
            action.begin_action(next.clone());
            spawn(async move {
                let _ = cb.call(next).await;
                action.end_action();
            });
        }
    };

    let focus_trigger = move || trigger_ref.focus();

    let today = today_date();
    let display_label = move || -> SharedString {
        match valid_value() {
            Some(range) => format_range_display(&range, today),
            None => props
                .placeholder
                .get()
                .unwrap_or_else(|| local("Select date range", "选择日期范围").into()),
        }
    };

    let disabled_tip = tip(move || {
        if props.is_disabled.get() {
            props.disabled_message.get().unwrap_or_default()
        } else {
            SharedString::default()
        }
    });

    let trigger_button = interaction::guarded_press(
        interaction::apply_disabled_contract(
            view()
                .element_ref(&trigger_ref)
                .role(AccessibilityRole::Button)
                .label(move || {
                    let label = props.label.get();
                    let value = display_label();
                    super::i18n::translate_key_with(
                        "@astryx.dateRangeInput.triggerLabel",
                        "{label}: {value}",
                        "{label}：{value}",
                        &[("label", label.as_str()), ("value", value.as_str())],
                    )
                })
                .accessibility_state(move || AccessibilityState {
                    expanded: Some(open.get()),
                    has_popup: true,
                    invalid: field.invalid(),
                    busy: busy(),
                    ..Default::default()
                })
                .optional_accessibility_description(move || {
                    field.description(props.disabled_message.get(), false)
                })
                .flex_1()
                .min_w(px(0.))
                .h_full()
                .style_with(move |s| inline_row(s, effective_rtl()))
                .items_center()
                .gap(px(8.))
                .on_focus(move || focused.set(true))
                .on_blur(move || focused.set(false))
                .child(
                    crate::icon("calendar")
                        .size(IconSize::Sm)
                        .color(IconColor::Secondary),
                )
                .child(
                    text(display_label)
                        .min_w(px(0.))
                        .flex_1()
                        .whitespace_nowrap()
                        .truncate()
                        .text_size(body_input_font_size)
                        .text_color(move || {
                            if valid_value().is_some() {
                                control_foreground()
                            } else {
                                theme::secondary_foreground()
                            }
                        }),
                ),
            frozen,
            DisabledTabStop::Focusable,
        ),
        frozen,
        move |_| open.set(!open.get_untracked()),
    );

    let trigger_row = view()
        .app_class(props.control_class_name)
        .inline_style(props.control_style)
        .style_with(move |s| inline_row(s, effective_rtl()))
        .items_center()
        .gap(px(8.))
        .px(px(8.))
        .min_w(px(180.))
        .h(move || props.size.get().height())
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
        .text_color(control_foreground)
        .bg(control_surface)
        .project_data("disabled", props.is_disabled)
        .style_with(|s| theme::transition_surface(s, theme::MotionSpec::FAST))
        .hover(move |s| {
            s.inset_ring(move || {
                if focused.get() || !props.is_disabled.get() {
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
        .opacity(move || if props.is_disabled.get() { 0.5_f32 } else { 1. })
        .style_when(move || props.is_disabled.get(), |s| s.cursor(Cursor::Default))
        .tooltip(disabled_tip)
        .child(trigger_button)
        .child(when(
            move || props.has_clear.get() && valid_value().is_some() && !frozen(),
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
                        commit_range(None);
                        focus_trigger();
                    },
                )
            },
        ))
        .child(when(busy, || crate::spinner().size(SpinnerSize::Sm)))
        .child(when(move || !busy(), move || field.indicator()));

    const PRESET_SIDEBAR_W: f32 = 152.;
    const PRESET_GAP: f32 = 8.;
    let effective_months = computed(move || {
        super::calendar::responsive_months(
            props.number_of_months.get(),
            props.has_week_numbers.get(),
        )
    });
    let presets_side_by_side = computed(move || {
        let has_presets = !props.presets.get().is_empty();
        if !has_presets {
            return false;
        }
        let cal_w = super::calendar::intrinsic_width(
            effective_months.get(),
            props.has_week_numbers.get(),
        )
        .0;
        cal_w + PRESET_SIDEBAR_W + PRESET_GAP + 16. <= window().width.0
    });

    let popover = crate::popover()
        .is_enabled(false)
        .is_open(move || Some(open.get()))
        .label(local("Choose date range", "选择日期范围"))
        .padding(Some(crate::SpacingStep::from(0.)))
        .width(move || {
            let cal_w = super::calendar::intrinsic_width(
                effective_months.get(),
                props.has_week_numbers.get(),
            )
            .0;
            let extra = if presets_side_by_side.get() {
                PRESET_SIDEBAR_W + PRESET_GAP
            } else {
                0.
            };
            Some(px(cal_w + extra).into())
        })
        .placement(LayerPlacement::Below)
        .on_open_change(move |next: &bool| open.set(*next))
        .content(move || {
            let presets = props.presets.get();
            let min_d = props.min.get().as_deref().and_then(parse_iso_date);
            let max_d = props.max.get().as_deref().and_then(parse_iso_date);
            let min_span = props.min_range_span.get();
            let max_span = props.max_range_span.get();
            let side_by_side = presets_side_by_side.get();
            let blocked_by_constraints = constrained_presets.get();

            let mut layout = if side_by_side {
                view()
                    .style_with(move |s| inline_row(s, effective_rtl()))
                    .gap(px(PRESET_GAP))
            } else {
                view().flex_col().gap(px(4.))
            }
            .bg(theme::surface)
            .rounded(theme::radius_container);

            if !presets.is_empty() {
                let sidebar = if side_by_side {
                    view()
                        .role(AccessibilityRole::Group)
                        .label(local("Preset date ranges", "预设日期范围"))
                        .w(px(PRESET_SIDEBAR_W))
                        .flex_shrink_0()
                        .gap(px(4.))
                        .p(px(12.))
                        .style_with(move |s| {
                            if effective_rtl() {
                                s.border_l(px(1.))
                            } else {
                                s.border_r(px(1.))
                            }
                        })
                        .border_color(theme::border)
                } else {
                    view()
                        .role(AccessibilityRole::Group)
                        .label(local("Preset date ranges", "预设日期范围"))
                        .w_full()
                        .min_w(px(0.))
                        .flex_row()
                        .flex_wrap()
                        .gap(px(4.))
                        .p(px(8.))
                        .border_b(px(1.))
                        .border_color(theme::border)
                }
                .children(presets.into_iter().enumerate().map(move |(idx, preset)| {
                    let valid = !frozen()
                        && !blocked_by_constraints.contains(&idx)
                        && is_range_valid(&preset.range, min_d, max_d, min_span, max_span);
                    let preset_range = preset.range.clone();
                    let is_active = valid_value().as_ref() == Some(&preset.range);
                    let preset_hovered = signal(false);
                    interaction::interactive_cursor(
                        view()
                            .role(AccessibilityRole::Button)
                            .disabled(!valid)
                            .focusable(valid)
                            .label(preset.label.clone())
                            .accessibility_state(AccessibilityState {
                                current: is_active.then_some(AccessibilityCurrent::True),
                                ..Default::default()
                            })
                            .style_with(move |s| inline_row(s, effective_rtl()))
                            .max_w(relative(1.))
                            .min_w(px(0.))
                            .px(px(8.))
                            .py(px(4.))
                            .rounded(theme::radius_element)
                            .style_with(|s| theme::transition_colors(s, theme::MotionSpec::FAST))
                            .bg(if is_active {
                                accent_muted()
                            } else {
                                AdaptiveColor::TRANSPARENT
                            })
                            .hover(move |h| {
                                if valid && !is_active {
                                    h.bg(move || theme::button_hover(AdaptiveColor::TRANSPARENT))
                                } else {
                                    h
                                }
                            })
                            .focus_visible(|s| {
                                interaction::focus_ring_style(s, FocusRingTone::Accent)
                            })
                            .on_mouse_enter(move |_: &nsh_core::MouseEvent| {
                                if valid {
                                    preset_hovered.set(true);
                                }
                            })
                            .on_mouse_leave(move |_: &nsh_core::MouseEvent| {
                                preset_hovered.set(false);
                            })
                            .on_press(move || {
                                if valid && !frozen() {
                                    commit_range(Some(preset_range.clone()));
                                    open.set(false);
                                    owner.run(move || after_answer(move || trigger_ref.focus()));
                                }
                            })
                            .child(
                                text(preset.label)
                                    .text_size(px(13.))
                                    .style_with(move |s| {
                                        s.font_weight(
                                            if valid && (is_active || preset_hovered.get()) {
                                                FontWeight::SEMIBOLD
                                            } else {
                                                FontWeight::NORMAL
                                            },
                                        )
                                    })
                                    .text_color(move || {
                                        if !valid {
                                            theme::text_disabled()
                                        } else if preset_hovered.get() && !is_active {
                                            theme::foreground()
                                        } else if is_active {
                                            theme::text_accent()
                                        } else {
                                            theme::foreground()
                                        }
                                    }),
                            ),
                        move || valid,
                    )
                }));
                layout = layout.child(sidebar);
            }

            layout = layout.child(
                view().p(px(12.)).child(
                    crate::calendar()
                        .mode(CalendarMode::Range)
                        .value(move || valid_value().map(CalendarValue::Range))
                        .min(props.min)
                        .max(props.max)
                        .date_constraints(props.date_constraints)
                        .min_range_span(props.min_range_span)
                        .max_range_span(props.max_range_span)
                        .number_of_months(move || effective_months.get())
                        .week_starts_on(props.week_starts_on)
                        .has_outside_days(props.has_outside_days)
                        .has_week_numbers(props.has_week_numbers)
                        .on_change(move |val: &CalendarValue| {
                            if frozen() {
                                return;
                            }
                            if let CalendarValue::Range(range) = val {
                                commit_range(Some(range.clone()));
                                open.set(false);
                                owner.run(move || after_answer(move || trigger_ref.focus()));
                            }
                        }),
                ),
            );

            NodeContent::element(layout)
        })
        .child(trigger_row);

    field.wrap_sized(
        popover,
        focus_trigger,
        None,
        FieldLabelIds::default(),
        host,
        effective_size,
    )
}
