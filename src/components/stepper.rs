use super::{
    field::{effective_rtl, inline_row, local},
    interaction::{self, DisabledTabStop, FocusRingTone, InteractiveChromeOptions},
};
use crate::{ButtonSize, ButtonVariant, IconColor, IconSize, NodeContent, SyncCallbackProp, theme};
use nsh_core::{
    AccessibilityCurrent, AccessibilityState, KeyEvent, LineHeight,
    element::{JsHost, JsIn, JsOwned, PropError, TsTypes},
    prelude::*,
};
use std::{cell::RefCell, collections::BTreeMap, rc::Rc};

const DEFAULT_MIN_STEP_WIDTH: f32 = 112.;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum StepperOrientation {
    #[default]
    Horizontal,
    Vertical,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum StepperIndicatorPosition {
    #[default]
    Separated,
    #[prop(rename = "on-track")]
    OnTrack,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum StepDensity {
    Compact,
    #[default]
    Balanced,
    Spacious,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum StepperCollapsedVariant {
    #[default]
    #[prop(rename = "withLabelAndControls")]
    WithLabelAndControls,
    #[prop(rename = "withLabel")]
    WithLabel,
    #[prop(rename = "hiddenLabel")]
    HiddenLabel,
}

#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct StepperHorizontalOptions {
    pub minimum_step_width: Option<f32>,
    pub collapsed_variant: Option<StepperCollapsedVariant>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PropEnum)]
pub enum StepStatus {
    Accent,
    Success,
    Warning,
    Error,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub enum StepIndicator {
    #[default]
    Auto,
    Number,
    None,
    Custom(NodeContent),
}

impl JsValue for StepIndicator {
    fn ts_type(t: &mut TsTypes) -> String {
        let node = NodeContent::ts_type(t);
        t.declare("StepIndicator", move |_| {
            format!("export type StepIndicator = 'auto' | 'number' | 'none' | {node};")
        })
    }
    fn from_js(v: JsIn<'_>) -> Result<Self, PropError> {
        match v.as_string().as_deref() {
            Some("auto") => Ok(Self::Auto),
            Some("number") => Ok(Self::Number),
            Some("none") => Ok(Self::None),
            _ => NodeContent::from_js(v).map(Self::Custom),
        }
    }
    fn to_js<'a>(&self, h: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        match self {
            Self::Auto => SharedString::new_static("auto").to_js(h),
            Self::Number => SharedString::new_static("number").to_js(h),
            Self::None => SharedString::new_static("none").to_js(h),
            Self::Custom(node) => node.to_js(h),
        }
    }
}

#[derive(Clone)]
struct RegisteredStep {
    label: Prop<SharedString>,
    description: Prop<Option<SharedString>>,
    disabled: Prop<bool>,
}

#[derive(Clone)]
struct StepperCtx {
    active_step: Prop<i32>,
    /// Set to `Some(prev)` when `active_step` advances by exactly `+1` (`prev -> prev + 1`).
    forward_from: Signal<Option<i32>>,
    orientation: Prop<StepperOrientation>,
    density: Prop<StepDensity>,
    indicator_position: Prop<StepperIndicatorPosition>,
    has_click: Memo<bool>,
    is_compact: Memo<bool>,
    on_click: Rc<dyn Fn(i32)>,
    steps: Rc<RefCell<BTreeMap<i32, RegisteredStep>>>,
    revision: Signal<u64>,
}

impl StepperCtx {
    fn register(
        &self,
        step: i32,
        label: Prop<SharedString>,
        description: Prop<Option<SharedString>>,
        disabled: Prop<bool>,
    ) {
        self.steps.borrow_mut().insert(
            step,
            RegisteredStep {
                label,
                description,
                disabled,
            },
        );
        self.revision.update(|v| *v += 1);
    }

    fn unregister(&self, step: i32) {
        self.steps.borrow_mut().remove(&step);
        if let Some(v) = self.revision.try_get() {
            self.revision.try_set(v + 1);
        }
    }

    fn adjacent_enabled(&self, delta: i32) -> Option<i32> {
        let active = self.active_step.get_untracked();
        let steps = self.steps.borrow();
        let mut target = None;
        for (&idx, info) in steps.iter() {
            if info.disabled.get_untracked() {
                continue;
            }
            if delta < 0 {
                if idx < active && target.is_none_or(|t| idx > t) {
                    target = Some(idx);
                }
            } else if idx > active && target.is_none_or(|t| idx < t) {
                target = Some(idx);
            }
        }
        target
    }
}

#[derive(Clone, Debug, PartialEq, Props)]
pub struct StepperProps {
    /// Zero-based index of the active step.
    #[prop(default)]
    pub active_step: Prop<i32>,
    pub children: Prop<Children>,
    #[prop(default)]
    pub orientation: Prop<StepperOrientation>,
    pub on_step_click: Prop<Option<SyncCallbackProp<i32>>>,
    pub label: Prop<Option<SharedString>>,
    #[prop(default)]
    pub density: Prop<StepDensity>,
    #[prop(default)]
    pub indicator_position: Prop<StepperIndicatorPosition>,
    pub horizontal_options: Prop<Option<StepperHorizontalOptions>>,
}

/// Multi-step progress sequence with horizontal, vertical, on-track, and compact responsive layouts.
#[component]
pub fn Stepper(props: StepperProps) -> impl IntoElement {
    let steps = Rc::new(RefCell::new(BTreeMap::<i32, RegisteredStep>::new()));
    let revision = signal(0u64);
    let root_width = signal(0.0f32);
    let has_click = computed(move || props.on_step_click.get().is_some());

    let min_step_width = computed(move || {
        props
            .horizontal_options
            .get()
            .and_then(|o| o.minimum_step_width)
            .filter(|w| w.is_finite() && *w > 0.)
            .unwrap_or(DEFAULT_MIN_STEP_WIDTH)
    });
    let collapsed_variant = computed(move || {
        props
            .horizontal_options
            .get()
            .and_then(|o| o.collapsed_variant)
            .unwrap_or_default()
    });
    let steps_for_count = steps.clone();
    let step_count = computed(move || {
        revision.get();
        steps_for_count.borrow().len()
    });
    let is_compact = computed(move || {
        let count = step_count.get();
        let width = root_width.get();
        props.orientation.get() == StepperOrientation::Horizontal
            && width > 0.
            && count > 0
            && (width / (count as f32)) < min_step_width.get()
    });

    let forward_from = signal(None::<i32>);
    let last_active = stored(props.active_step.get_untracked());
    effect(move || {
        let next = props.active_step.get();
        let prev = last_active.replace(next);
        if next == prev + 1 {
            forward_from.set(Some(prev));
        } else if next != prev {
            forward_from.set(None);
        }
    });

    let ctx = StepperCtx {
        active_step: props.active_step,
        forward_from,
        orientation: props.orientation,
        density: props.density,
        indicator_position: props.indicator_position,
        has_click,
        is_compact,
        on_click: Rc::new(move |idx| {
            if let Some(cb) = props.on_step_click.get_untracked() {
                spawn(async move {
                    let _ = cb.call(idx).await;
                });
            }
        }),
        steps: steps.clone(),
        revision,
    };
    provide_context(ctx.clone());

    let stepper_label = move || -> SharedString {
        props
            .label
            .get()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| local("Progress", "进度").into())
    };

    let list = view()
        .w_full()
        .role(AccessibilityRole::List)
        .label(stepper_label)
        .on_layout(move |bounds: &Bounds<Points>| {
            let w = bounds.size.width.0;
            if (w - root_width.get_untracked()).abs() > 0.5 {
                root_width.set(w);
            }
        })
        .style_with(move |s| {
            let gap = if props.indicator_position.get() == StepperIndicatorPosition::OnTrack {
                px(0.)
            } else {
                px(4.)
            };
            match props.orientation.get() {
                StepperOrientation::Horizontal => inline_row(s, effective_rtl()).items_start().gap(gap),
                StepperOrientation::Vertical => s.flex_col().gap(gap),
            }
        })
        .child(props.children);

    let ctx_summary = ctx.clone();
    view().w_full().child(list).child(when(
        move || {
            is_compact.get() && collapsed_variant.get() != StepperCollapsedVariant::HiddenLabel
        },
        move || {
            let ctx_prev = ctx_summary.clone();
            let ctx_next = ctx_summary.clone();
            let ctx_label = ctx_summary.clone();
            let show_controls = computed(move || {
                collapsed_variant.get() == StepperCollapsedVariant::WithLabelAndControls
                    && has_click.get()
            });
            let active_info = computed(move || {
                ctx_label.revision.get();
                let active = props.active_step.get();
                ctx_label
                    .steps
                    .borrow()
                    .get(&active)
                    .map(|s| (s.label.get(), s.description.get()))
            });
            view()
                .flex_row()
                .items_center()
                .justify_between()
                .gap(px(8.))
                .pt(px(8.))
                .child(when(
                    move || show_controls.get(),
                    move || {
                        let ctx_prev = ctx_prev.clone();
                        let ctx_click = ctx_prev.clone();
                        let prev_disabled = computed(move || {
                            ctx_prev.revision.get();
                            let _ = props.active_step.get();
                            ctx_prev.adjacent_enabled(-1).is_none()
                        });
                        crate::icon_button(
                            local("Previous step", "上一步"),
                            NodeContent::new(|| {
                                view()
                                    .items_center()
                                    .justify_center()
                                    .style_when(effective_rtl, |s| s.scale_x(-1.0))
                                    .child(crate::icon("chevronLeft").size(IconSize::Sm))
                            }),
                        )
                        .variant(ButtonVariant::Ghost)
                        .size(ButtonSize::Sm)
                        .is_disabled(prev_disabled)
                        .on_click(move || {
                            if let Some(target) = ctx_click.adjacent_enabled(-1) {
                                (ctx_click.on_click)(target);
                            }
                        })
                    },
                ))
                .child(
                    view()
                        .flex_1()
                        .items_center()
                        .accessibility_elements_hidden(true)
                        .child(dynamic(move || {
                            if let Some((lbl, desc)) = active_info.get() {
                                let has_desc = desc.is_some();
                                let desc_text = desc.unwrap_or_default();
                                view()
                                    .items_center()
                                    .child(
                                        text(lbl)
                                            .text_size(px(14.))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(theme::foreground),
                                    )
                                    .child(when(
                                        move || has_desc,
                                        move || {
                                            text(desc_text.clone())
                                                .text_size(px(12.))
                                                .text_color(theme::secondary_foreground)
                                        },
                                    ))
                                    .into_element()
                            } else {
                                view().into_element()
                            }
                        })),
                )
                .child(when(
                    move || show_controls.get(),
                    move || {
                        let ctx_next = ctx_next.clone();
                        let ctx_click = ctx_next.clone();
                        let next_disabled = computed(move || {
                            ctx_next.revision.get();
                            let _ = props.active_step.get();
                            ctx_next.adjacent_enabled(1).is_none()
                        });
                        crate::icon_button(
                            local("Next step", "下一步"),
                            NodeContent::new(|| {
                                view()
                                    .items_center()
                                    .justify_center()
                                    .style_when(effective_rtl, |s| s.scale_x(-1.0))
                                    .child(crate::icon("chevronRight").size(IconSize::Sm))
                            }),
                        )
                        .variant(ButtonVariant::Ghost)
                        .size(ButtonSize::Sm)
                        .is_disabled(next_disabled)
                        .on_click(move || {
                            if let Some(target) = ctx_click.adjacent_enabled(1) {
                                (ctx_click.on_click)(target);
                            }
                        })
                    },
                ))
        },
    ))
}

#[derive(Clone, Debug, PartialEq, Props)]
pub struct StepProps {
    /// Zero-based index of this step.
    #[prop(default)]
    pub step: Prop<i32>,
    pub label: Prop<SharedString>,
    pub description: Prop<Option<SharedString>>,
    pub children: Prop<Option<NodeContent>>,
    pub status: Prop<Option<StepStatus>>,
    #[prop(default)]
    pub is_disabled: Prop<bool>,
    #[prop(default)]
    pub is_optional: Prop<bool>,
    pub end_content: Prop<Option<NodeContent>>,
    #[prop(default)]
    pub indicator: Prop<StepIndicator>,
    pub density: Prop<Option<StepDensity>>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ProgressState {
    Completed,
    InProgress,
    NotStarted,
}

/// Individual step item inside a Stepper.
#[component]
pub fn Step(props: StepProps, cx: Scope<NoEvent>) -> impl IntoElement {
    let ctx = use_context::<StepperCtx>();
    if let Some(ref c) = ctx {
        let c_reg = c.clone();
        effect(move || {
            let idx = props.step.get();
            let _ = props.is_disabled.get();
            c_reg.register(idx, props.label, props.description, props.is_disabled);
            let c_unreg = c_reg.clone();
            cleanup(move || c_unreg.unregister(idx));
        });
    }

    let ctx_orientation = ctx.as_ref().map(|c| c.orientation);
    let ctx_indicator_pos = ctx.as_ref().map(|c| c.indicator_position);
    let ctx_is_compact = ctx.as_ref().map(|c| c.is_compact);
    let ctx_density = ctx.as_ref().map(|c| c.density);
    let ctx_active = ctx.as_ref().map(|c| c.active_step);
    let ctx_forward_from = ctx.as_ref().map(|c| c.forward_from);
    let ctx_has_click = ctx.as_ref().map(|c| c.has_click);
    let ctx_on_click = ctx.as_ref().map(|c| c.on_click.clone());
    let ctx_steps = ctx.as_ref().map(|c| c.steps.clone());
    let ctx_revision = ctx.as_ref().map(|c| c.revision);

    let orientation =
        computed(move || ctx_orientation.map_or(StepperOrientation::Horizontal, |o| o.get()));
    let is_on_track = computed(move || {
        ctx_indicator_pos.is_some_and(|p| p.get() == StepperIndicatorPosition::OnTrack)
    });
    let is_compact = computed(move || ctx_is_compact.is_some_and(|c| c.get()));
    let density = computed(move || {
        props
            .density
            .get()
            .or_else(|| ctx_density.map(|d| d.get()))
            .unwrap_or_default()
    });
    let progress = computed(move || {
        let active = ctx_active.map_or(0, |a| a.get());
        let idx = props.step.get();
        if idx < active {
            ProgressState::Completed
        } else if idx == active {
            ProgressState::InProgress
        } else {
            ProgressState::NotStarted
        }
    });
    let is_first = {
        let steps = ctx_steps.clone();
        computed(move || {
            if let Some(rev) = ctx_revision {
                rev.get();
            }
            let idx = props.step.get();
            steps
                .as_ref()
                .and_then(|s| s.borrow().keys().next().copied())
                .map_or(idx == 0, |first| first == idx)
        })
    };
    let is_last = {
        let steps = ctx_steps.clone();
        computed(move || {
            if let Some(rev) = ctx_revision {
                rev.get();
            }
            let idx = props.step.get();
            steps
                .as_ref()
                .and_then(|s| s.borrow().keys().next_back().copied())
                .is_some_and(|last| last == idx)
        })
    };
    let interactive_step = computed(move || ctx_has_click.is_some_and(|c| c.get()) && !is_compact.get());

    let indicator_view = move || {
        let prog = progress.get();
        let status = props.status.get();
        let disabled = props.is_disabled.get();
        let ind = props.indicator.get();
        match ind {
            StepIndicator::None => view().into_element(),
            StepIndicator::Custom(content) => view()
                .size(px(16.))
                .items_center()
                .justify_center()
                .child(content.render(cx.__host(), "indicator"))
                .into_element(),
            StepIndicator::Number => {
                let reached = prog != ProgressState::NotStarted;
                let (bg, fg) = if disabled {
                    (theme::neutral(), theme::text_disabled())
                } else if !reached {
                    (theme::neutral(), theme::secondary_foreground())
                } else if let Some(st) = status {
                    match st {
                        StepStatus::Accent => (theme::accent(), theme::on_accent()),
                        StepStatus::Success => (theme::success(), theme::on_success()),
                        StepStatus::Warning => (theme::warning(), theme::on_warning()),
                        StepStatus::Error => (theme::danger(), theme::on_danger()),
                    }
                } else if prog == ProgressState::NotStarted {
                    (theme::neutral(), theme::secondary_foreground())
                } else {
                    (theme::accent(), theme::on_accent())
                };
                view()
                    .size(px(16.))
                    .rounded_full()
                    .bg(bg)
                    .items_center()
                    .justify_center()
                    .child(
                        text((props.step.get() + 1).to_string())
                            .text_size(px(10.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(fg),
                    )
                    .into_element()
            }
            StepIndicator::Auto => {
                if prog == ProgressState::InProgress {
                    view()
                        .size(px(16.))
                        .rounded_full()
                        .border(px(2.))
                        .border_color(if disabled {
                            theme::text_disabled()
                        } else {
                            theme::accent()
                        })
                        .items_center()
                        .justify_center()
                        .child(view().size(px(6.)).rounded_full().bg(if disabled {
                            theme::text_disabled()
                        } else {
                            theme::accent()
                        }))
                        .into_element()
                } else if let Some(st) = status
                    && !disabled
                    && st != StepStatus::Accent
                {
                    let (icon_name, color) = match st {
                        StepStatus::Success => ("success", IconColor::Success),
                        StepStatus::Warning => ("warning", IconColor::Warning),
                        StepStatus::Error => ("error", IconColor::Error),
                        StepStatus::Accent => unreachable!(),
                    };
                    view()
                        .size(px(16.))
                        .items_center()
                        .justify_center()
                        .child(crate::icon(icon_name).size(IconSize::Sm).color(color))
                        .into_element()
                } else if prog == ProgressState::Completed {
                    theme::provide_foreground_override(computed(theme::on_accent));
                    view()
                        .size(px(16.))
                        .rounded_full()
                        .bg(theme::accent)
                        .text_color(theme::on_accent)
                        .style_when(disabled, |s| s.opacity(0.5_f32))
                        .items_center()
                        .justify_center()
                        .child(crate::icon("check").size(IconSize::Xsm))
                        .into_element()
                } else {
                    view()
                        .size(px(16.))
                        .rounded_full()
                        .bg(theme::neutral())
                        .items_center()
                        .justify_center()
                        .child(
                            text((props.step.get() + 1).to_string())
                                .text_size(px(10.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(if disabled {
                                    theme::text_disabled()
                                } else {
                                    theme::secondary_foreground()
                                }),
                        )
                        .into_element()
                }
            }
        }
    };

    let bar_filled = computed(move || progress.get() != ProgressState::NotStarted);
    let trailing_filled = computed(move || progress.get() == ProgressState::Completed);
    let pad_block_px = move || match density.get() {
        StepDensity::Compact => 4.,
        StepDensity::Balanced => 8.,
        StepDensity::Spacious => 12.,
    };
    let pad_block = move || px(pad_block_px());
    let accessible_name = move || {
        let mut parts = vec![props.label.get().to_string()];
        if props.is_optional.get() {
            parts.push(local("Optional", "可选").to_string());
        }
        match progress.get() {
            ProgressState::Completed => parts.push(local("completed", "已完成").to_string()),
            ProgressState::InProgress => parts.push(local("current", "当前步骤").to_string()),
            ProgressState::NotStarted => {}
        }
        if let Some(st) = props.status.get() {
            match st {
                StepStatus::Warning => parts.push(local("warning", "警告").to_string()),
                StepStatus::Error => parts.push(local("error", "错误").to_string()),
                StepStatus::Success => parts.push(local("success", "成功").to_string()),
                StepStatus::Accent => {}
            }
        }
        SharedString::from(parts.join(", "))
    };
    let step_current = move || {
        (progress.get() == ProgressState::InProgress).then_some(AccessibilityCurrent::Step)
    };
    let step_description = move || {
        interaction::disabled_accessibility_description(props.is_disabled.get(), None, None)
    };

    // Connector bar with forward single-step linear scale sweep (0s under reduce_motion or jumps).
    fn make_connector(
        horizontal: bool,
        rounded: bool,
        filled: Memo<bool>,
        animate_when_from: impl Fn() -> bool + Copy + 'static,
        duration_ms: f32,
        delay_ms: f32,
        disabled: Option<Prop<bool>>,
    ) -> View {
        let fill_layer = view()
            .absolute()
            .inset_0()
            .when(rounded, |v| v.rounded_full())
            .bg(theme::accent)
            .style_with(move |s| {
                let s = if horizontal {
                    let s = if effective_rtl() {
                        s.origin_right()
                    } else {
                        s.origin_left()
                    };
                    s.scale_x(if filled.get() { 1.0 } else { 0.0 })
                } else {
                    s.origin_top()
                        .scale_y(if filled.get() { 1.0 } else { 0.0 })
                };
                if !reduce_motion() && animate_when_from() {
                    let s = s.transition_transform().duration(duration_ms).ease_linear();
                    if delay_ms > 0.0 {
                        s.delay(delay_ms)
                    } else {
                        s
                    }
                } else {
                    s.transition_none()
                }
            });
        let connector = view()
            .relative()
            .overflow_hidden()
            .when(rounded, |v| v.rounded_full())
            .bg(theme::border)
            .child(fill_layer);
        if let Some(disabled) = disabled {
            connector.project_data("disabled", move || disabled.get())
        } else {
            connector
        }
    }

    let wrap_step_button = {
        let on_click = ctx_on_click.clone();
        move |body: View| -> AnyElement {
            if interactive_step.get() {
                let on_click_press = on_click.clone();
                let on_click_key = on_click.clone();
                let hover_spec =
                    theme::MotionSpec::new(theme::DURATION_FAST_MIN, theme::EASE_STANDARD);
                let enabled = move || !props.is_disabled.get();
                let btn = interaction::apply_disabled_contract(
                    body.role(AccessibilityRole::Button)
                        .label(accessible_name)
                        .optional_accessibility_description(step_description)
                        .accessibility_state(move || AccessibilityState {
                            current: step_current(),
                            ..Default::default()
                        })
                        .w_full()
                        .rounded(theme::radius_element)
                        .style_with(move |s| theme::transition_colors(s, hover_spec)),
                    move || props.is_disabled.get(),
                    DisabledTabStop::Focusable,
                );
                let btn = interaction::interactive_chrome(
                    btn,
                    enabled,
                    interaction::transparent_fill,
                    InteractiveChromeOptions {
                        overlay: true,
                        press_scale: false,
                        focus_ring: FocusRingTone::Accent,
                    },
                );
                let btn = interaction::guarded_press(
                    btn,
                    move || props.is_disabled.get(),
                    move |_: &PressEvent| {
                        if let Some(ref f) = on_click_press {
                            f(props.step.get_untracked());
                        }
                    },
                );
                let btn = interaction::guarded_key_down(
                    btn,
                    move || props.is_disabled.get(),
                    move |ev: &KeyEvent| {
                        if interaction::is_activation_key(ev.key.as_ref())
                            && let Some(ref f) = on_click_key
                        {
                            f(props.step.get_untracked());
                        }
                    },
                );
                btn.into_element()
            } else {
                body.into_element()
            }
        }
    };

    let host = cx.__host();
    let label_text = move || {
        text(move || props.label.get())
            .min_w(px(0.))
            .truncate()
            .text_size(px(14.))
            .line_height(LineHeight::Points(px(20.)))
            .style_with(move |s| {
                let s = if progress.get() == ProgressState::InProgress {
                    s.font_weight(FontWeight::SEMIBOLD)
                } else {
                    s.font_weight(FontWeight::NORMAL)
                };
                if props.is_disabled.get() {
                    s.text_color(theme::text_disabled())
                } else if progress.get() == ProgressState::NotStarted {
                    s.text_color(theme::secondary_foreground())
                } else {
                    s.text_color(theme::foreground())
                }
            })
    };

    let optional_tag = move || {
        when(
            move || props.is_optional.get(),
            move || {
                text(local("· Optional", "· 可选"))
                    .flex_shrink_0()
                    .text_size(px(13.))
                    .text_color(theme::secondary_foreground)
            },
        )
    };

    let end_slot = move || {
        when(
            move || props.end_content.get().is_some(),
            move || {
                dynamic(move || {
                    props
                        .end_content
                        .get()
                        .map(|c| c.render(host, "endContent"))
                })
            },
        )
    };

    let header_block = Rc::new({
        let wrap_step_button = wrap_step_button.clone();
        move || {
            let row = view()
                .style_with(|s| inline_row(s, effective_rtl()))
                .items_center()
                .gap(px(8.))
                .min_w(px(0.))
                .w_full()
                .child(dynamic(indicator_view))
                .child(label_text())
                .child(optional_tag())
                .child(end_slot());

            let body = view()
                .w_full()
                .min_w(px(0.))
                .py(pad_block)
                .px(px(4.))
                .gap(px(2.))
                .child(row)
                .child(when(
                    move || props.description.get().is_some(),
                    move || {
                        let indent = if props.indicator.get() == StepIndicator::None {
                            px(0.)
                        } else {
                            px(24.)
                        };
                        view().ps(indent).child(
                            text(move || props.description.get().unwrap_or_default())
                                .text_size(px(12.))
                                .line_height(LineHeight::Points(px(16.)))
                                .text_color(theme::secondary_foreground),
                        )
                    },
                ));

            wrap_step_button(body)
        }
    });

    let step_content = move || {
        when(
            move || props.children.get().is_some(),
            move || {
                view()
                    .pt(px(8.))
                    .ps(px(24.))
                    .style_when(is_compact, |s| s.hidden())
                    .child(dynamic(move || {
                        props
                            .children
                            .get()
                            .map(|c| c.render(host, "children"))
                    }))
            },
        )
    };

    dynamic(move || {
        let header_for_branch = header_block.clone();
        let wrap_ot = wrap_step_button.clone();
        let on_track = is_on_track.get();
        let step_animate_leading = move || {
            ctx_forward_from.is_some_and(|sig| sig.get() == Some(props.step.get() - 1))
        };
        let step_animate_trailing =
            move || ctx_forward_from.is_some_and(|sig| sig.get() == Some(props.step.get()));
        match (orientation.get(), on_track) {
            (StepperOrientation::Horizontal, false) => view()
                .flex_1()
                .min_w(px(0.))
                .role(AccessibilityRole::Group)
                .label(accessible_name)
                .accessibility_state(move || AccessibilityState {
                    current: (!interactive_step.get())
                        .then(step_current)
                        .flatten(),
                    ..Default::default()
                })
                .child(
                    make_connector(
                        true,
                        true,
                        bar_filled,
                        step_animate_leading,
                        theme::DURATION_MEDIUM,
                        0.0,
                        Some(props.is_disabled),
                    )
                    .w_full()
                    .h(px(4.))
                    .mb(px(4.)),
                )
                .child(when(move || !is_compact.get(), move || header_for_branch()))
                .child(step_content())
                .into_element(),
            (StepperOrientation::Horizontal, true) => {
                let half_duration = theme::DURATION_MEDIUM * 0.5;
                let track_row = view()
                    .style_with(|s| inline_row(s, effective_rtl()))
                    .items_center()
                    .w_full()
                    .child(
                        make_connector(
                            true,
                            false,
                            bar_filled,
                            step_animate_leading,
                            half_duration,
                            half_duration,
                            None,
                        )
                        .flex_1()
                        .h(px(4.))
                        .min_w(px(8.))
                        .style_when(move || is_first.get(), |s| s.invisible()),
                    )
                    .child(view().mx(px(4.)).flex_shrink_0().child(dynamic(indicator_view)))
                    .child(
                        make_connector(
                            true,
                            false,
                            trailing_filled,
                            step_animate_trailing,
                            half_duration,
                            0.0,
                            None,
                        )
                        .flex_1()
                        .h(px(4.))
                        .min_w(px(8.))
                        .style_when(move || is_last.get(), |s| s.invisible()),
                    );
                let label_col = when(
                    move || !is_compact.get(),
                    move || {
                        view()
                            .w_full()
                            .min_w(px(0.))
                            .items_center()
                            .pt(px(4.))
                            .gap(px(2.))
                            .child(
                                view()
                                    .w_full()
                                    .min_w(px(0.))
                                    .style_with(|s| inline_row(s, effective_rtl()))
                                    .items_center()
                                    .justify_center()
                                    .gap(px(4.))
                                    .child(label_text())
                                    .child(optional_tag())
                                    .child(end_slot()),
                            )
                            .child(when(
                                move || props.description.get().is_some(),
                                move || {
                                    text(move || props.description.get().unwrap_or_default())
                                        .text_size(px(12.))
                                        .line_height(LineHeight::Points(px(16.)))
                                        .text_color(theme::secondary_foreground)
                                },
                            ))
                    },
                );
                let inner = view()
                    .w_full()
                    .min_w(px(0.))
                    .py(pad_block)
                    .child(track_row)
                    .child(label_col);
                view()
                    .flex_1()
                    .min_w(px(0.))
                    .role(AccessibilityRole::Group)
                    .label(accessible_name)
                    .accessibility_state(move || AccessibilityState {
                        current: (!interactive_step.get())
                            .then(step_current)
                            .flatten(),
                        ..Default::default()
                    })
                    .child(wrap_ot(inner))
                    .child(step_content())
                    .into_element()
            }
            (StepperOrientation::Vertical, false) => view()
                .style_with(|s| inline_row(s, effective_rtl()))
                .items_stretch()
                .gap(px(8.))
                .role(AccessibilityRole::Group)
                .label(accessible_name)
                .accessibility_state(move || AccessibilityState {
                    current: (!interactive_step.get())
                        .then(step_current)
                        .flatten(),
                    ..Default::default()
                })
                .child(
                    make_connector(
                        false,
                        true,
                        bar_filled,
                        step_animate_leading,
                        theme::DURATION_MEDIUM,
                        0.0,
                        Some(props.is_disabled),
                    )
                    .w(px(4.)),
                )
                .child(
                    view()
                        .flex_1()
                        .min_w(px(0.))
                        .child(dynamic(move || header_for_branch()))
                        .child(step_content()),
                )
                .into_element(),
            (StepperOrientation::Vertical, true) => {
                let half_duration = theme::DURATION_MEDIUM * 0.5;
                let lead_height = move || px(pad_block_px() + 2.);
                let rail_col = view()
                    .w(px(16.))
                    .flex_shrink_0()
                    .items_center()
                    .child(
                        make_connector(
                            false,
                            false,
                            bar_filled,
                            step_animate_leading,
                            half_duration,
                            half_duration,
                            None,
                        )
                        .w(px(4.))
                        .h(lead_height)
                        .style_when(move || is_first.get(), |s| s.invisible()),
                    )
                    .child(view().my(px(4.)).flex_shrink_0().child(dynamic(indicator_view)))
                    .child(
                        make_connector(
                            false,
                            false,
                            trailing_filled,
                            step_animate_trailing,
                            half_duration,
                            0.0,
                            None,
                        )
                        .w(px(4.))
                        .flex_1()
                        .min_h(px(8.))
                        .style_when(move || is_last.get(), |s| s.invisible()),
                    );
                let body_col = view()
                    .flex_1()
                    .min_w(px(0.))
                    .py(pad_block)
                    .gap(px(2.))
                    .child(
                        view()
                            .style_with(|s| inline_row(s, effective_rtl()))
                            .items_center()
                            .gap(px(8.))
                            .min_w(px(0.))
                            .child(label_text())
                            .child(optional_tag())
                            .child(end_slot()),
                    )
                    .child(when(
                        move || props.description.get().is_some(),
                        move || {
                            text(move || props.description.get().unwrap_or_default())
                                .text_size(px(12.))
                                .line_height(LineHeight::Points(px(16.)))
                                .text_color(theme::secondary_foreground)
                        },
                    ));
                let row = view()
                    .w_full()
                    .style_with(|s| inline_row(s, effective_rtl()))
                    .items_stretch()
                    .gap(px(8.))
                    .px(px(4.))
                    .child(rail_col)
                    .child(body_col);
                view()
                    .w_full()
                    .role(AccessibilityRole::Group)
                    .label(accessible_name)
                    .accessibility_state(move || AccessibilityState {
                        current: (!interactive_step.get())
                            .then(step_current)
                            .flatten(),
                        ..Default::default()
                    })
                    .child(wrap_ot(row))
                    .child(when(
                        move || props.children.get().is_some() && !is_compact.get(),
                        move || {
                            view()
                                .relative()
                                .child(when(
                                    move || !is_last.get(),
                                    move || {
                                        make_connector(
                                            false,
                                            false,
                                            trailing_filled,
                                            step_animate_trailing,
                                            half_duration,
                                            0.0,
                                            None,
                                        )
                                        .absolute()
                                        .top(px(0.))
                                        .bottom(px(0.))
                                        .style_with(|s| {
                                            if effective_rtl() {
                                                s.right(px(10.))
                                            } else {
                                                s.left(px(10.))
                                            }
                                        })
                                        .w(px(4.))
                                    },
                                ))
                                .child(step_content())
                        },
                    ))
                    .into_element()
            }
        }
    })
}
