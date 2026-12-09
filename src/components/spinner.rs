use super::button::SpinnerOwner;
use crate::{NodeContent, theme};
use nsh_core::{
    element::{Animation, ImageSrc, Timing, announce_for_accessibility, locale, reduce_motion},
    prelude::*,
};

#[derive(Default, Clone, Copy, Debug, PartialEq, Eq, PropEnum)]
pub enum SpinnerSize {
    Sm,
    #[default]
    Md,
    Lg,
    Xl,
}

impl SpinnerSize {
    fn geometry(self) -> (f32, f32) {
        match self {
            Self::Sm => (10., 2.),
            Self::Md => (14., 3.),
            Self::Lg => (18., 3.),
            Self::Xl => (28., 4.),
        }
    }
}

#[derive(Default, Clone, Copy, Debug, PartialEq, Eq, PropEnum)]
pub enum SpinnerShade {
    #[default]
    Default,
    Subtle,
    #[prop(rename = "onMedia")]
    OnMedia,
    Inherit,
}

impl SpinnerShade {
    fn color(self, track: bool) -> Option<AdaptiveColor> {
        let token = if track {
            "astryx-spinner-track-color"
        } else {
            "astryx-spinner-color"
        };
        if let Some(color) = nsh_core::element::tokens().color(token) {
            return Some(color);
        }
        match (self, track) {
            (Self::Inherit, _) => None,
            (Self::OnMedia, _) => Some(theme::adaptive(
                "astryx-on-dark",
                AdaptiveColor::rgb(0xffffff, 0xffffff),
            )),
            (_, true) => Some(theme::adaptive("astryx-track", theme::neutral())),
            (Self::Default, false) => Some(theme::accent()),
            (Self::Subtle, false) => Some(theme::secondary_foreground()),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct SpinnerProps {
    /// Ring and stroke dimensions. Defaults to md.
    #[prop(default)]
    pub size: Prop<SpinnerSize>,
    /// Arc and track colors. Defaults to the accent and track tokens.
    #[prop(default)]
    pub shade: Prop<SpinnerShade>,
    /// Override the default progressbar role.
    pub role: Prop<Option<AccessibilityRole>>,
    /// Visible text or custom content below the ring.
    pub label: Prop<Option<NodeContent>>,
    /// Overrides the accessible name (including for a custom label).
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Hide the indicator from accessibility and silence its announcements.
    #[prop(default)]
    pub accessibility_elements_hidden: Prop<bool>,
}

fn has_visible_label(label: &Option<NodeContent>) -> bool {
    match label {
        None | Some(NodeContent::Empty) | Some(NodeContent::Bool(_)) => false,
        Some(NodeContent::Text(value)) => !value.is_empty(),
        Some(NodeContent::List(items)) => items
            .iter()
            .any(|item| has_visible_label(&Some(item.clone()))),
        Some(NodeContent::Number(_) | NodeContent::Script(_) | NodeContent::Native(_)) => true,
    }
}

/// An indeterminate loading ring with an optional visible label.
#[component]
pub fn Spinner(props: SpinnerProps, cx: Scope<NoEvent>) -> impl IntoElement {
    let fallback = || match locale().language() {
        "zh" => "加载中",
        _ => "Loading",
    };
    let name = computed(move || {
        props
            .accessibility_label
            .get()
            .unwrap_or_else(|| match props.label.get() {
                Some(NodeContent::Text(label)) if !label.is_empty() => label,
                _ => fallback().into(),
            })
    });
    let composed = use_context::<SpinnerOwner>().is_some();
    let role = move || props.role.get().unwrap_or(AccessibilityRole::Progressbar);
    let label_ref = element_ref();
    let previous = stored(None::<String>);
    let revision = stored(0_u64);
    let text_intrinsic_width = signal(0.0_f32);
    let rich_width = signal(None::<f32>);
    let rich_wrapped = signal(false);
    let rich_probe_text = signal(SharedString::default());
    let last_rich_text = stored(None::<String>);
    let last_label_bounds = stored((0.0_f32, 0.0_f32));
    let observe = move |text: String| {
        if previous.get().as_ref().is_some_and(|old| old != &text)
            && !props.accessibility_elements_hidden.get_untracked()
            && !composed
            && untracked(role) == AccessibilityRole::Progressbar
        {
            announce_for_accessibility(text.clone());
        }
        previous.replace(Some(text));
    };
    let refresh_rich = move || {
        let stamp = revision.get();
        spawn(async move {
            let text = label_ref.text_content().await;
            if revision.get() == stamp {
                let changed = last_rich_text
                    .get()
                    .as_ref()
                    .is_some_and(|old| old != &text);
                last_rich_text.replace(Some(text.clone()));
                if rich_probe_text.get_untracked().as_str() != text {
                    rich_probe_text.set(SharedString::from(text.clone()));
                }
                if changed {
                    let (lw, lh) = last_label_bounds.get();
                    if let Some(current_w) = rich_width.get_untracked() {
                        if lw > 0. && lw < current_w - 0.5 && lh <= 26. {
                            rich_width.set(Some(lw.ceil()));
                        } else {
                            rich_width.set(None);
                            after_answer(move || {
                                if rich_width.get_untracked().is_none() {
                                    let (w, _) = last_label_bounds.get();
                                    if w > 0. {
                                        rich_width.set(Some(w.ceil()));
                                    }
                                }
                            });
                        }
                    }
                }
                observe(if text.is_empty() {
                    name.get_untracked().to_string()
                } else {
                    text
                });
            }
        });
    };
    effect(move || {
        revision.replace(revision.get().wrapping_add(1));
        let fallback = name.get().to_string();
        match props.label.get() {
            Some(NodeContent::Script(_) | NodeContent::Native(_) | NodeContent::List(_)) => {
                after_answer(refresh_rich);
            }
            Some(label) => {
                let text = label.plain_text();
                observe(if text.is_empty() { fallback } else { text });
            }
            None => observe(fallback),
        }
    });

    let frame_size = move || {
        let (diameter, stroke) = props.size.get().geometry();
        let tokens = nsh_core::element::tokens();
        let diameter = tokens
            .number("astryx-spinner-diameter")
            .unwrap_or(diameter)
            .max(0.);
        let stroke = tokens
            .number("astryx-spinner-stroke-width")
            .unwrap_or(stroke)
            .max(0.);
        px(diameter + 2. * stroke)
    };
    let progress = move || {
        view()
            .role(role)
            .label(name)
            .size(frame_size)
            .flex_shrink_0()
            .child(dynamic(move || {
                let (diameter, stroke) = props.size.get().geometry();
                let tokens = nsh_core::element::tokens();
                let diameter = tokens
                    .number("astryx-spinner-diameter")
                    .unwrap_or(diameter)
                    .max(0.);
                let stroke = tokens
                    .number("astryx-spinner-stroke-width")
                    .unwrap_or(stroke)
                    .max(0.);
                let fraction = tokens
                    .number("astryx-spinner-arc-fraction")
                    .unwrap_or(0.375)
                    .clamp(0., 1.);
                ring(diameter, stroke, fraction, props.shade)
            }))
    };
    let labeled = computed(move || has_visible_label(&props.label.get()));
    dynamic(move || {
        if !labeled.get() {
            return progress()
                .accessibility_elements_hidden(props.accessibility_elements_hidden)
                .into_element();
        }
        view()
            .relative()
            .items_center()
            .gap(px(8.))
            .flex_shrink_0()
            .w(move || {
                if matches!(props.label.get(), Some(NodeContent::Text(_))) {
                    let pw = text_intrinsic_width.get();
                    if pw > 0. {
                        Length::from(px(pw.max(frame_size().0)))
                    } else {
                        Length::Auto
                    }
                } else {
                    match rich_width.get() {
                        Some(rw) => {
                            let w = if rich_wrapped.get() {
                                rw.max(text_intrinsic_width.get())
                            } else {
                                rw
                            };
                            Length::from(px(w.max(frame_size().0)))
                        }
                        None => Length::Auto,
                    }
                }
            })
            .max_w(relative(1.))
            .accessibility_elements_hidden(props.accessibility_elements_hidden)
            .child(progress())
            .child(dynamic(move || {
                let next_label = props.label.get();
                text_intrinsic_width.set(0.);
                rich_width.set(None);
                rich_wrapped.set(false);
                last_rich_text.replace(None);
                last_label_bounds.replace((0., 0.));
                next_label.map(|label| match label {
                    NodeContent::Text(value) => view()
                        .self_center()
                        .max_w(relative(1.))
                        .child(
                            crate::text(value.clone())
                                .weight(crate::TextWeight::Bold),
                        )
                        .child(
                            view()
                                .absolute()
                                .top(px(0.))
                                .left(px(0.))
                                .invisible()
                                .pointer_events(PointerEvents::None)
                                .accessibility_elements_hidden(true)
                                .on_layout(move |b: &Bounds<Points>| {
                                    let w = b.size.width.0.ceil();
                                    if (text_intrinsic_width.get_untracked() - w).abs() > 0.5 {
                                        text_intrinsic_width.set(w);
                                    }
                                })
                                .child(
                                    crate::text(value)
                                        .weight(crate::TextWeight::Bold)
                                        .text_wrap(crate::TextWrap::Nowrap),
                                ),
                        )
                        .into_element(),
                    _ => view()
                        .self_center()
                        .max_w(relative(1.))
                        .on_layout(move |b: &Bounds<Points>| {
                            let w = b.size.width.0;
                            let h = b.size.height.0;
                            last_label_bounds.replace((w, h));
                            let wrapped = h > 26.;
                            if rich_wrapped.get_untracked() != wrapped {
                                rich_wrapped.set(wrapped);
                            }
                            if rich_width.get_untracked().is_none() && w > 0. {
                                rich_width.set(Some(w.ceil()));
                            }
                            refresh_rich();
                        })
                        .child(
                            view()
                                .element_ref(&label_ref)
                                .child(label.render(cx.__host(), "label")),
                        )
                        .child(when(
                            move || rich_wrapped.get() && !rich_probe_text.get().is_empty(),
                            move || {
                                view()
                                    .absolute()
                                    .top(px(0.))
                                    .left(px(0.))
                                    .invisible()
                                    .pointer_events(PointerEvents::None)
                                    .accessibility_elements_hidden(true)
                                    .on_layout(move |b: &Bounds<Points>| {
                                        let w = b.size.width.0.ceil();
                                        if (text_intrinsic_width.get_untracked() - w).abs() > 0.5 {
                                            text_intrinsic_width.set(w);
                                        }
                                    })
                                    .child(
                                        crate::text(move || rich_probe_text.get())
                                            .weight(crate::TextWeight::Bold)
                                            .text_wrap(crate::TextWrap::Nowrap),
                                    )
                            },
                        ))
                        .into_element(),
                })
            }))
            .into_element()
    })
}

fn ring(diameter: f32, stroke: f32, fraction: f32, shade: Prop<SpinnerShade>) -> impl IntoElement {
    let frame = diameter + 2. * stroke;
    let center = frame / 2.;
    let radius = diameter / 2.;
    let length = std::f32::consts::PI * diameter;
    let circle = move |track: bool| {
        let dash = if track {
            String::new()
        } else {
            format!(
                r#"stroke-dasharray="{} {}" transform="rotate(-90 {center} {center})""#,
                length * fraction,
                length * (1. - fraction)
            )
        };
        let markup = format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="{frame}" height="{frame}" viewBox="0 0 {frame} {frame}"><circle cx="{center}" cy="{center}" r="{radius}" stroke-width="{stroke}" fill="none" stroke="currentColor" stroke-linecap="round" {dash}/></svg>"#
        );
        svg(ImageSrc::svg_markup(&markup))
            .absolute()
            .inset_0()
            .size(px(frame))
            .style_with(move |s| match shade.get().color(track) {
                Some(color) => s.text_color(color),
                None => s,
            })
    };
    let angle = animated_value(0.);
    effect(move || {
        let period = if reduce_motion() { 3000. } else { 730. };
        let phase = (nsh_core::time::unix_ms() % f64::from(period)) as f32 * 360. / period;
        angle.set(phase);
        let turn = Animation::timing(&angle, phase + 360., Timing::new(period, Easing::Linear))
            .looped(None);
        turn.start();
        cleanup(move || turn.stop());
    });
    view()
        .relative()
        .size(px(frame))
        .rounded_full()
        .overflow_hidden()
        .flex_shrink_0()
        .accessibility_elements_hidden(true)
        .child(circle(true).opacity(move || match shade.get() {
            SpinnerShade::OnMedia => 77. / 255_f32,
            SpinnerShade::Inherit => 0.3,
            _ => 1.,
        }))
        .child(circle(false).bind_rotate(&angle))
}
