use super::field::local;
use crate::{ButtonSize, ButtonVariant, IconColor, IconSize, NodeContent, SyncCallbackProp, theme};
use nsh_core::{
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

    let ctx = StepperCtx {
        active_step: props.active_step,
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
                StepperOrientation::Horizontal => s.flex_row().items_start().gap(gap),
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
                            NodeContent::new(|| crate::icon("chevronLeft").size(IconSize::Sm)),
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
                            NodeContent::new(|| crate::icon("chevronRight").size(IconSize::Sm)),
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
    let ctx_has_click = ctx.as_ref().map(|c| c.has_click);
    let ctx_on_click = ctx.as_ref().map(|c| c.on_click.clone());

    let orientation =
        computed(move || ctx_orientation.map_or(StepperOrientation::Horizontal, |o| o.get()));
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
    let clickable = computed(move || {
        ctx_has_click.is_some_and(|c| c.get()) && !props.is_disabled.get() && !is_compact.get()
    });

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
                let (bg, fg) = if disabled {
                    (theme::neutral(), theme::text_disabled())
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
                {
                    let (icon_name, color) = match st {
                        StepStatus::Success => ("success", IconColor::Success),
                        StepStatus::Warning => ("warning", IconColor::Warning),
                        StepStatus::Error => ("error", IconColor::Error),
                        StepStatus::Accent => ("check", IconColor::Accent),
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

    let bar_filled = computed(move || {
        let on_track = ctx_indicator_pos.is_some_and(|p| p.get() == StepperIndicatorPosition::OnTrack);
        if on_track {
            progress.get() == ProgressState::Completed
        } else {
            progress.get() != ProgressState::NotStarted
        }
    });
    let pad_block = move || match density.get() {
        StepDensity::Compact => px(4.),
        StepDensity::Balanced => px(8.),
        StepDensity::Spacious => px(12.),
    };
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

    let host = cx.__host();
    let header_block = Rc::new(move || {
        let row = view()
            .flex_row()
            .items_center()
            .gap(px(8.))
            .min_w(px(0.))
            .child(dynamic(indicator_view))
            .child(
                text(move || props.label.get())
                    .text_size(px(14.))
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
                    }),
            )
            .child(when(
                move || props.is_optional.get(),
                move || {
                    text(local("· Optional", "· 可选"))
                        .text_size(px(13.))
                        .text_color(theme::secondary_foreground)
                },
            ))
            .child(when(
                move || props.end_content.get().is_some(),
                move || {
                    dynamic(move || {
                        props
                            .end_content
                            .get()
                            .map(|c| c.render(host, "endContent"))
                    })
                },
            ));

        let body = view().py(pad_block).gap(px(2.)).child(row).child(when(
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
                        .text_color(theme::secondary_foreground),
                )
            },
        ));

        if clickable.get() {
            let on_click = ctx_on_click.clone();
            body.focusable(true)
                .role(AccessibilityRole::Button)
                .label(accessible_name)
                .rounded(px(6.))
                .focus_visible(|s| s.outline(px(2.)).outline_color(theme::focus))
                .on_press(move |_: &PressEvent| {
                    if let Some(ref f) = on_click
                        && !props.is_disabled.get_untracked()
                    {
                        f(props.step.get_untracked());
                    }
                })
                .into_element()
        } else {
            body.into_element()
        }
    });

    let step_content = move || {
        when(
            move || props.children.get().is_some() && !is_compact.get(),
            move || {
                view().pt(px(8.)).ps(px(24.)).child(dynamic(move || {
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
        match orientation.get() {
            StepperOrientation::Horizontal => view()
                .flex_1()
                .min_w(px(0.))
                .role(AccessibilityRole::Group)
                .label(accessible_name)
                .child(
                    view()
                        .w_full()
                        .h(px(4.))
                        .rounded_full()
                        .mb(px(4.))
                        .bg(move || {
                            if bar_filled.get() {
                                theme::accent()
                            } else {
                                theme::border()
                            }
                        }),
                )
                .child(when(move || !is_compact.get(), move || header_for_branch()))
                .child(step_content())
                .into_element(),
            StepperOrientation::Vertical => view()
                .flex_row()
                .items_stretch()
                .gap(px(8.))
                .role(AccessibilityRole::Group)
                .label(accessible_name)
                .child(view().w(px(4.)).rounded_full().bg(move || {
                    if bar_filled.get() {
                        theme::accent()
                    } else {
                        theme::border()
                    }
                }))
                .child(
                    view()
                        .flex_1()
                        .min_w(px(0.))
                        .child(dynamic(move || header_for_branch()))
                        .child(step_content()),
                )
                .into_element(),
        }
    })
}
