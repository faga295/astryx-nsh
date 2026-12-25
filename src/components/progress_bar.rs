use super::{
    field::{effective_rtl, tip},
    interaction::{self, FocusRingTone},
    theme_variant::theme_variant,
};
use crate::{SyncCallbackProp, theme};
use nsh_core::{
    AccessibilityValue, LineHeight,
    element::{Animation, Timing, reduce_motion},
    prelude::*,
};

theme_variant!(
    ProgressBarVariant,
    ProgressBarVariantMap,
    Accent,
    Accent = "accent",
    Neutral = "neutral",
    Success = "success",
    Warning = "warning",
    Error = "error"
);

impl ProgressBarVariant {
    fn fill(self) -> AdaptiveColor {
        match self {
            Self::Accent => theme::accent(),
            Self::Neutral => AdaptiveColor::rgb(0x474747, 0xb9b9b9),
            Self::Error => theme::adaptive("astryx-text-error", AdaptiveColor::rgb(0xc0262c, 0xffaea7)),
            Self::Success => theme::adaptive("astryx-text-success", AdaptiveColor::rgb(0x2f7d33, 0x90ca90)),
            Self::Warning => theme::adaptive("astryx-text-warning", AdaptiveColor::rgb(0x836700, 0xeec448)),
            Self::Custom(s) => theme::adaptive(&format!("astryx-{s}"), theme::accent()),
        }
    }
}

#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct ProgressBarMark {
    pub value: f32,
    pub label: SharedString,
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct ProgressBarProps {
    /// Accessible name, also shown unless isLabelHidden is set.
    pub label: Prop<SharedString>,
    #[prop(default)]
    pub value: Prop<f32>,
    #[prop(default = 100.)]
    pub max: Prop<f32>,
    #[prop(default)]
    pub is_label_hidden: Prop<bool>,
    #[prop(default)]
    pub has_value_label: Prop<bool>,
    pub format_value_label: Prop<Option<SyncCallbackProp<(f32, f32), SharedString>>>,
    #[prop(default)]
    pub variant: Prop<ProgressBarVariant>,
    #[prop(default)]
    pub is_indeterminate: Prop<bool>,
    #[prop(default)]
    pub is_disabled: Prop<bool>,
    #[prop(default)]
    pub marks: Prop<Vec<ProgressBarMark>>,
}

fn fraction(n: f32, max: f32) -> f32 {
    if n.is_finite() && max > 0. {
        (n / max).clamp(0., 1.)
    } else {
        0.
    }
}

/// A named progress indicator with optional, individually reachable milestones.
#[component]
pub fn ProgressBar(props: ProgressBarProps) -> impl IntoElement {
    let maximum = move || {
        let n = props.max.get();
        if n.is_finite() { n.max(0.) } else { 0. }
    };
    let scale = move || fraction(props.value.get(), maximum());
    let value = move || scale() * maximum();
    let formatted = signal(SharedString::default());
    let generation = stored(0u64);
    effect(move || {
        let key = generation.with(|v| {
            *v += 1;
            *v
        });
        let percent = (scale() * 100.).round();
        formatted.set(format!("{percent}%").into());
        if let Some(format) = props.format_value_label.get() {
            let result = format.call((value(), maximum()));
            spawn(async move {
                if let Ok(s) = result.await
                    && generation.get() == key
                {
                    formatted.set(s);
                }
            });
        }
    });
    let width = signal(0.);
    let moving = animated_value(0.);
    let opacity = animated_value(1.);
    effect(move || {
        let w = width.get();
        if !props.is_indeterminate.get() {
            return;
        }
        moving.set(0.);
        opacity.set(1.);
        let motion = if reduce_motion() {
            let [x1, y1, x2, y2] = theme::EASE_MOVE;
            let t = Timing::new(2000., Easing::Bezier(x1, y1, x2, y2));
            Animation::sequence([
                Animation::timing(&opacity, 0.84, t),
                Animation::timing(&opacity, 1., t),
            ])
            .looped(None)
        } else {
            let (start, end) = if effective_rtl() {
                (w, -0.4 * w)
            } else {
                (-0.4 * w, w)
            };
            Animation::sequence([
                Animation::timing(&moving, start, Timing::new(0., Easing::Linear)),
                Animation::timing(&moving, end, Timing::new(1500., Easing::EaseInOut)),
            ])
            .looped(None)
        };
        motion.start();
        cleanup(move || motion.stop());
    });
    let color = move || {
        if props.is_disabled.get() {
            AdaptiveColor::rgb(0x474747, 0xb9b9b9)
        } else {
            props.variant.get().fill()
        }
    };
    let rail = view()
        .role(AccessibilityRole::Progressbar)
        .label(props.label)
        .accessibility_value(move || {
            (!props.is_indeterminate.get()).then(|| AccessibilityValue {
                min: Some(0.),
                max: Some(maximum()),
                now: Some(value()),
                text: Some(formatted.get().as_ref().into()),
                ..Default::default()
            })
        })
        .h(px(8.))
        .w(relative(1.))
        .rounded_full()
        .overflow_hidden()
        .bg(|| {
            theme::adaptive(
                "astryx-border-emphasized",
                AdaptiveColor::rgb(0xd4d4d4, 0x525252),
            )
        })
        .style_when(props.is_disabled, |s| s.opacity(0.5))
        .child(dynamic(move || {
            let fill = view().h(relative(1.)).rounded_full().bg(color);
            if props.is_indeterminate.get() {
                let width_frac = if reduce_motion() { 1.0 } else { 0.4 };
                fill.w(relative(width_frac))
                    .bind_translate_x(&moving)
                    .bind_opacity(&opacity)
            } else {
                fill.w(relative(1.0)).style_with(move |s| {
                    let frac = scale();
                    let offset = if effective_rtl() {
                        1.0 - frac
                    } else {
                        frac - 1.0
                    };
                    theme::transition_transform(s, theme::MotionSpec::MEDIUM)
                        .translate_x(relative(offset))
                })
            }
        }));
    view()
        .w(relative(1.))
        .min_w(px(48.))
        .gap(px(4.))
        .text_color(theme::foreground)
        .child(when(
            move || {
                !props.is_label_hidden.get()
                    || (props.has_value_label.get() && !props.is_indeterminate.get())
            },
            move || {
                view()
                    .flex_row()
                    .justify_between()
                    .child(when(
                        move || !props.is_label_hidden.get(),
                        move || {
                            text(props.label)
                                .text_size(px(14.))
                                .line_height(LineHeight::Points(px(20.)))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(move || {
                                    if props.is_disabled.get() {
                                        theme::text_disabled()
                                    } else {
                                        theme::foreground()
                                    }
                                })
                        },
                    ))
                    .child(when(
                        move || props.has_value_label.get() && !props.is_indeterminate.get(),
                        move || {
                            text(formatted)
                                .text_size(px(14.))
                                .line_height(LineHeight::Points(px(20.)))
                                .text_color(move || {
                                    if props.is_disabled.get() {
                                        theme::text_disabled()
                                    } else {
                                        theme::secondary_foreground()
                                    }
                                })
                        },
                    ))
            },
        ))
        .child(
            view()
                .relative()
                .on_layout(move |b: &Bounds<Points>| width.set(b.size.width.0))
                .child(rail)
                .child(dynamic(move || {
                    view()
                        .absolute()
                        .inset_0()
                        .pointer_events(PointerEvents::BoxNone)
                        .children(
                            props
                                .marks
                                .get()
                                .into_iter()
                                .filter(|m| !props.is_indeterminate.get() && m.value.is_finite())
                                .map(|mark| {
                                    let label = mark.label;
                                    let hint = stored(label.clone());
                                    let position = move || fraction(mark.value, maximum());
                                    view()
                                        .absolute()
                                        .top(relative(0.5))
                                        .w(px(2.))
                                        .h(px(8.))
                                        .style_with(move |s| {
                                            let rtl = effective_rtl();
                                            let s = if rtl {
                                                s.right(relative(position()))
                                                    .translate_x(relative(0.5))
                                            } else {
                                                s.left(relative(position()))
                                                    .translate_x(relative(-0.5))
                                            };
                                            s.translate_y(relative(-0.5))
                                        })
                                        .bg(move || {
                                            if position() <= scale() && scale() > 0. {
                                                if !props.is_disabled.get()
                                                    && props.variant.get()
                                                        == ProgressBarVariant::Accent
                                                {
                                                    theme::on_accent()
                                                } else {
                                                    theme::surface()
                                                }
                                            } else if props.is_disabled.get() {
                                                theme::secondary_foreground()
                                            } else {
                                                theme::foreground()
                                            }
                                        })
                                        .label(label.clone())
                                        .role(AccessibilityRole::Image)
                                        .focusable(true)
                                        .focus_visible(|s| {
                                            interaction::focus_ring_style(s, FocusRingTone::Accent)
                                        })
                                        .tooltip(tip(move || hint.get()))
                                }),
                        )
                })),
        )
}
