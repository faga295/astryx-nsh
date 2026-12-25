use super::{field::tip, icon::render_icon, theme_variant::theme_variant};
use crate::{IconSize, NodeContent, theme};
use nsh_core::{
    element::{Animation, Timing, reduce_motion},
    prelude::*,
};

theme_variant!(
    StatusDotVariant,
    StatusDotVariantMap,
    Neutral,
    Success = "success",
    Warning = "warning",
    Error = "error",
    Accent = "accent",
    Neutral = "neutral"
);

impl StatusDotVariant {
    fn plate(&self) -> AdaptiveColor {
        let (key, light, dark) = match self {
            Self::Success => ("astryx-icon-success", 0x2f7d33, 0x90ca90),
            Self::Warning => ("astryx-icon-warning", 0x836700, 0xeec448),
            Self::Error => ("astryx-icon-error", 0xc0262c, 0xffaea7),
            Self::Accent => return theme::accent(),
            Self::Neutral => ("astryx-icon-secondary", 0x6a6a6a, 0x9e9e9e),
            Self::Custom(name) => {
                let neutral = theme::adaptive(
                    "astryx-icon-secondary",
                    AdaptiveColor::rgb(0x6a6a6a, 0x9e9e9e),
                );
                return theme::adaptive(&format!("astryx-status-dot-{name}"), neutral);
            }
        };
        theme::adaptive(key, AdaptiveColor::rgb(light, dark))
    }
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct StatusDotProps {
    #[prop(default)]
    pub variant: Prop<StatusDotVariant>,
    /// Spoken name of the status.
    pub label: Prop<SharedString>,
    #[prop(default)]
    pub is_pulsing: Prop<bool>,
    pub tooltip: Prop<Option<SharedString>>,
    pub icon: Prop<Option<NodeContent>>,
}

/// An eight-point status indicator with optional contrasting artwork.
#[component]
pub fn StatusDot(props: StatusDotProps, cx: Scope<NoEvent>) -> impl IntoElement {
    theme::enable_icon_foreground_inheritance();
    provide_context(super::icon::IconSlotSize(computed(|| IconSize::Xsm)));
    let opacity = animated_value(1.);
    effect(move || {
        opacity.set(1.);
        if props.is_pulsing.get() && !reduce_motion() {
            let timing = Timing::new(1000., Easing::EaseInOut);
            let pulse = Animation::sequence([
                Animation::timing(&opacity, 0.5, timing),
                Animation::timing(&opacity, 1., timing),
            ])
            .looped(None);
            pulse.start();
            cleanup(move || pulse.stop());
        }
    });
    let host = cx.__host();
    let inside_control = use_context::<super::button::InsideInteractiveControl>().is_some();
    let tooltip_text = move || {
        props
            .tooltip
            .get()
            .filter(|message| !message.trim().is_empty())
            .unwrap_or_default()
    };
    let is_focus_stop = move || !tooltip_text().is_empty() && !inside_control;
    view()
        .size(px(8.))
        .rounded_full()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .overflow_hidden()
        .role(AccessibilityRole::Image)
        .label(props.label)
        .focusable(is_focus_stop)
        .focus_visible(|s| {
            super::interaction::focus_ring_style(s, super::interaction::FocusRingTone::Accent)
        })
        .bg(move || props.variant.get().plate())
        .text_color(move || match props.variant.get() {
            StatusDotVariant::Accent => theme::on_accent(),
            _ => theme::surface(),
        })
        .bind_opacity(&opacity)
        .tooltip(tip(tooltip_text))
        .child(
            view()
                .size(px(8.))
                .items_center()
                .justify_center()
                .accessibility_elements_hidden(true)
                .child(dynamic(move || {
                    props.icon.get().map(|content| match &content {
                        NodeContent::Text(_) => render_icon(&content, host, "icon", px(8.)),
                        _ => view()
                            .size(px(12.))
                            .items_center()
                            .justify_center()
                            .scale(8.0 / 12.0)
                            .child(content.render(host, "icon"))
                            .into_element(),
                    })
                })),
        )
}
