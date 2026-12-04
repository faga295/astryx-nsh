use super::theme_variant::theme_variant;
use crate::{SyncCallbackProp, theme};
use nsh_core::{
    AccessibilityValue,
    element::{Animation, Timing, layout_rtl, reduce_motion},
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
            Self::Neutral => theme::foreground(),
            Self::Error => theme::danger(),
            Self::Success => {
                theme::adaptive("astryx-success", AdaptiveColor::rgb(0x198100, 0x64af4c))
            }
            Self::Warning => {
                theme::adaptive("astryx-warning", AdaptiveColor::rgb(0xffce2f, 0xffce2f))
            }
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
            let t = Timing::new(680., Easing::Linear);
            Animation::sequence([
                Animation::timing(&opacity, 0.45, t),
                Animation::timing(&opacity, 1., t),
            ])
            .looped(None)
        } else {
            let (start, end) = if layout_rtl() {
                (w, -0.4 * w)
            } else {
                (-0.4 * w, w)
            };
            Animation::sequence([
                Animation::timing(&moving, start, Timing::new(0., Easing::Linear)),
                Animation::timing(&moving, end, Timing::new(1400., Easing::Linear)),
            ])
            .looped(None)
        };
        motion.start();
        cleanup(move || motion.stop());
    });
    let color = move || {
        if props.is_disabled.get() {
            theme::secondary_foreground()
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
            })
        })
        .h(px(8.))
        .w(relative(1.))
        .rounded_full()
        .overflow_hidden()
        .bg(theme::neutral)
        .style_when(props.is_disabled, |s| s.opacity(0.5))
        .child(dynamic(move || {
            let fill = view().h(relative(1.)).rounded_full().bg(color);
            if props.is_indeterminate.get() {
                fill.w(relative(0.4))
                    .bind_translate_x(&moving)
                    .bind_opacity(&opacity)
            } else {
                fill.w(move || relative(scale()))
            }
        }));
    view()
        .w(relative(1.))
        .min_w(px(48.))
        .gap(px(4.))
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
                        move || text(props.label),
                    ))
                    .child(when(
                        move || props.has_value_label.get() && !props.is_indeterminate.get(),
                        move || text(formatted),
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
                                    let hint = label.clone();
                                    let position = move || fraction(mark.value, maximum());
                                    view()
                                        .absolute()
                                        .top(px(-2.))
                                        .w(px(2.))
                                        .h(px(12.))
                                        .rounded_full()
                                        .style_with(move |s| {
                                            if layout_rtl() {
                                                s.right(relative(position()))
                                            } else {
                                                s.left(relative(position()))
                                            }
                                        })
                                        .bg(move || {
                                            if position() <= scale() && scale() > 0. {
                                                theme::surface()
                                            } else {
                                                theme::foreground()
                                            }
                                        })
                                        .label(label.clone())
                                        .role(AccessibilityRole::Image)
                                        .focusable(true)
                                        .focus_visible(|s| {
                                            s.outline(px(2.)).outline_color(theme::focus)
                                        })
                                        .tooltip(nsh_base::tooltip().child(text(hint)))
                                }),
                        )
                })),
        )
}
