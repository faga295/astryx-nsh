//! Date range picker field with popover range calendar and quick-select presets.
use super::action_lifecycle::OptimisticAction;
use super::calendar::{CalendarMode, CalendarValue};
use super::date_time_core::{
    DateRange, DayOfWeek, format_range_display, is_range_valid, parse_iso_date, today_date,
};
use super::field::{FieldLabelIds, announce_busy, field_props, local, tip};
use crate::{
    FieldSize, IconSize, LayerPlacement, NodeContent, SpinnerSize, SyncCallbackProp, TextSize,
    theme,
};
use nsh_core::{
    element::{JsHost, JsIn, JsOwned, JsValue, PropError, TsTypes, spawn},
    prelude::*,
};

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
        pub value: Prop<Option<DateRange>>,
        pub default_value: Prop<Option<DateRange>>,
        pub min: Prop<Option<SharedString>>,
        pub max: Prop<Option<SharedString>>,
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
    }
}

#[component]
pub fn DateRangeInput(
    props: DateRangeInputProps,
    cx: Scope<DateRangeInputEvent>,
) -> impl IntoElement {
    let host = cx.__host();
    let field = props.field();

    let internal_value = signal(props.default_value.get_untracked());
    let action = OptimisticAction::<Option<DateRange>>::new();
    let effective_value = move || {
        action.value(|| props.value.get().or_else(|| internal_value.get()))
    };

    let open = signal(false);
    let trigger_ref = element_ref();

    let busy = move || props.is_loading.get() || action.is_pending();
    let frozen = move || props.is_disabled.get() || busy();
    announce_busy(busy);

    let commit_range = move |next: Option<DateRange>| {
        if props.value.get_untracked().is_none() {
            internal_value.set(next.clone());
        }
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
        match effective_value() {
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

    let trigger_row = view()
        .flex_row()
        .items_center()
        .gap(px(6.))
        .px(px(10.))
        .min_w(px(200.))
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
            view()
                .element_ref(&trigger_ref)
                .role(AccessibilityRole::Button)
                .focusable(move || !frozen())
                .label(move || field.name())
                .accessibility_state(move || AccessibilityState {
                    expanded: Some(open.get()),
                    disabled: frozen(),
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
                .flex_row()
                .items_center()
                .justify_between()
                .gap(px(8.))
                .focus(|s| s.border_2().border_color(theme::focus))
                .on_press(move || {
                    if !frozen() {
                        open.set(!open.get_untracked());
                    }
                })
                .child(
                    text(display_label)
                        .min_w(px(0.))
                        .flex_shrink(1.0_f32)
                        .whitespace_nowrap()
                        .truncate()
                        .text_size(px(14.))
                        .text_color(move || {
                            if effective_value().is_some() {
                                theme::foreground()
                            } else {
                                theme::secondary_foreground()
                            }
                        }),
                )
                .child(crate::icon("calendar").size(IconSize::Sm)),
        )
        .child(when(
            move || props.has_clear.get() && effective_value().is_some() && !frozen(),
            move || {
                view()
                    .role(AccessibilityRole::Button)
                    .focusable(true)
                    .label(local("Clear date range", "清除日期范围"))
                    .w(px(20.))
                    .h(px(20.))
                    .rounded(px(4.))
                    .items_center()
                    .justify_center()
                    .hover(|s| s.bg(theme::neutral))
                    .on_press(move || {
                        commit_range(None);
                        focus_trigger();
                    })
                    .child(crate::icon("close").size(IconSize::Xsm))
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

            let mut layout = if side_by_side {
                view().flex_row().gap(px(PRESET_GAP))
            } else {
                view().flex_col().gap(px(4.))
            }
            .bg(theme::surface)
            .rounded(px(8.));

            if !presets.is_empty() {
                let sidebar = if side_by_side {
                    view()
                        .w(px(PRESET_SIDEBAR_W))
                        .flex_shrink_0()
                        .gap(px(4.))
                        .p(px(10.))
                        .border_r(px(1.))
                        .border_color(theme::border)
                } else {
                    view()
                        .w_full()
                        .min_w(px(0.))
                        .flex_row()
                        .flex_wrap()
                        .gap(px(4.))
                        .p(px(8.))
                        .border_b(px(1.))
                        .border_color(theme::border)
                }
                .children(presets.into_iter().map(move |preset| {
                        let valid =
                            is_range_valid(&preset.range, min_d, max_d, min_span, max_span);
                        let preset_range = preset.range.clone();
                        let is_active = effective_value().as_ref() == Some(&preset.range);
                        view()
                            .role(AccessibilityRole::Button)
                            .focusable(valid)
                            .label(preset.label.clone())
                            .accessibility_state(AccessibilityState {
                                selected: is_active,
                                disabled: !valid,
                                ..Default::default()
                            })
                            .max_w(relative(1.))
                            .min_w(px(0.))
                            .px(px(10.))
                            .py(px(6.))
                            .rounded(px(6.))
                            .bg(if is_active {
                                theme::info_muted()
                            } else {
                                AdaptiveColor::TRANSPARENT
                            })
                            .hover(move |h| {
                                if valid && !is_active {
                                    h.bg(theme::neutral)
                                } else {
                                    h
                                }
                            })
                            .on_press(move || {
                                if valid {
                                    commit_range(Some(preset_range.clone()));
                                    open.set(false);
                                }
                            })
                            .child(
                                crate::text(preset.label)
                                    .size(TextSize::Small)
                                    .color(if !valid {
                                        crate::TextColor::Secondary
                                    } else {
                                        crate::TextColor::Primary
                                    }),
                            )
                    }));
                layout = layout.child(sidebar);
            }

            layout = layout.child(
                crate::calendar()
                    .mode(CalendarMode::Range)
                    .value(move || effective_value().map(CalendarValue::Range))
                    .min(props.min)
                    .max(props.max)
                    .min_range_span(props.min_range_span)
                    .max_range_span(props.max_range_span)
                    .number_of_months(move || effective_months.get())
                    .week_starts_on(props.week_starts_on)
                    .has_outside_days(props.has_outside_days)
                    .has_week_numbers(props.has_week_numbers)
                    .on_change(move |val: &CalendarValue| {
                        if let CalendarValue::Range(range) = val {
                            commit_range(Some(range.clone()));
                            open.set(false);
                        }
                    }),
            );

            NodeContent::element(layout)
        })
        .child(trigger_row);

    field.wrap(popover, focus_trigger, None, FieldLabelIds::default(), host)
}
