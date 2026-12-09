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
    let locked_width = signal(None::<f32>);
    let outer_width = stored(None::<f32>);
    let label_bounds = stored(None::<(f32, f32)>);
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
    let try_lock_unconstrained = move || {
        if locked_width.get_untracked().is_some() {
            return;
        }
        let (Some(ow), Some((lw, _))) = (outer_width.get(), label_bounds.get()) else {
            return;
        };
        let target = lw.max(untracked(frame_size).0);
        if ow > target + 1.0 {
            locked_width.set(Some(lw.ceil()));
        }
    };
    dynamic(move || {
        if !labeled.get() {
            return progress()
                .accessibility_elements_hidden(props.accessibility_elements_hidden)
                .into_element();
        }
        view()
            .items_center()
            .gap(px(8.))
            .flex_shrink_0()
            .w(move || match locked_width.get() {
                Some(lw) => Length::from(px(lw.max(frame_size().0))),
                None => Length::Auto,
            })
            .max_w(relative(1.))
            .on_layout(move |b: &Bounds<Points>| {
                let ow = b.size.width.0;
                outer_width.replace(Some(ow));
                if let Some(lw) = locked_width.get_untracked() {
                    if ow < lw.max(untracked(frame_size).0) - 1.0 {
                        outer_width.replace(None);
                        label_bounds.replace(None);
                        locked_width.set(None);
                        return;
                    }
                }
                try_lock_unconstrained();
            })
            .accessibility_elements_hidden(props.accessibility_elements_hidden)
            .child(progress())
            .child(dynamic(move || {
                let next_label = props.label.get();
                outer_width.replace(None);
                label_bounds.replace(None);
                locked_width.set(None);
                next_label.map(|label| {
                    let is_rich = !matches!(label, NodeContent::Text(_));
                    view()
                        .self_center()
                        .max_w(relative(1.))
                        .on_layout(move |b: &Bounds<Points>| {
                            let w = b.size.width.0;
                            let h = b.size.height.0;
                            let prev = label_bounds.replace(Some((w, h)));
                            if let Some(lw) = locked_width.get_untracked() {
                                let cap = outer_width
                                    .get()
                                    .unwrap_or_else(|| lw.max(untracked(frame_size).0));
                                let grew_or_wrapped = prev.is_some_and(|(pw, ph)| {
                                    h > ph + 0.5 || (w > pw + 0.5 && w >= cap - 1.0)
                                });
                                if grew_or_wrapped {
                                    outer_width.replace(None);
                                    label_bounds.replace(None);
                                    locked_width.set(None);
                                } else if ((w - lw).abs() > 0.5 && w < cap - 1.0)
                                    || (w < lw - 0.5 && prev.is_none_or(|(_, ph)| h <= ph + 0.5))
                                {
                                    locked_width.set(Some(w.ceil()));
                                }
                            } else {
                                try_lock_unconstrained();
                            }
                            if is_rich {
                                refresh_rich();
                            }
                        })
                        .child(match label {
                            NodeContent::Text(value) => crate::text(value)
                                .weight(crate::TextWeight::Bold)
                                .into_element(),
                            _ => view()
                                .element_ref(&label_ref)
                                .child(label.render(cx.__host(), "label"))
                                .into_element(),
                        })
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
