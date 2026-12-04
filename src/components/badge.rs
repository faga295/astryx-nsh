use super::{chat::slot, field::tip, theme_variant::theme_variant};
use crate::{NodeContent, theme};
use nsh_core::prelude::*;

theme_variant!(
    BadgeVariant,
    BadgeVariantMap,
    Neutral,
    Neutral = "neutral",
    Info = "info",
    Success = "success",
    Warning = "warning",
    Error = "error",
    Blue = "blue",
    Cyan = "cyan",
    Green = "green",
    Orange = "orange",
    Pink = "pink",
    Purple = "purple",
    Red = "red",
    Teal = "teal",
    Yellow = "yellow"
);

impl BadgeVariant {
    pub(super) fn colors(self) -> (AdaptiveColor, AdaptiveColor) {
        match self {
            Self::Neutral => (theme::neutral(), theme::foreground()),
            Self::Info => (
                theme::adaptive("astryx-info", AdaptiveColor::rgb(0x0074e2, 0x6d9cfe)),
                theme::adaptive("astryx-on-info", theme::on_accent()),
            ),
            Self::Success => (
                theme::adaptive("astryx-success", AdaptiveColor::rgb(0x198100, 0x64af4c)),
                theme::adaptive("astryx-on-success", theme::on_accent()),
            ),
            Self::Warning => (
                theme::adaptive("astryx-warning", AdaptiveColor::rgb(0xffce2f, 0xffce2f)),
                theme::adaptive("astryx-on-warning", AdaptiveColor::rgb(0x111111, 0x111111)),
            ),
            Self::Error => (theme::danger(), theme::on_danger()),
            Self::Blue => (
                theme::adaptive(
                    "astryx-background-blue",
                    AdaptiveColor::rgb(0xb9d7ff, 0x253c5a),
                ),
                theme::adaptive("astryx-text-blue", AdaptiveColor::rgb(0x003978, 0xa1caff)),
            ),
            Self::Cyan => (
                theme::adaptive(
                    "astryx-background-cyan",
                    AdaptiveColor::rgb(0x9ae2f4, 0x274046),
                ),
                theme::adaptive("astryx-text-cyan", AdaptiveColor::rgb(0x004351, 0x85d5e9)),
            ),
            Self::Green => (
                theme::adaptive(
                    "astryx-background-green",
                    AdaptiveColor::rgb(0xbce0bb, 0x2b422b),
                ),
                theme::adaptive("astryx-text-green", AdaptiveColor::rgb(0x00490b, 0x90ca90)),
            ),
            Self::Orange => (
                theme::adaptive(
                    "astryx-background-orange",
                    AdaptiveColor::rgb(0xffc7a1, 0x503424),
                ),
                theme::adaptive("astryx-text-orange", AdaptiveColor::rgb(0x622700, 0xffb37e)),
            ),
            Self::Pink => (
                theme::adaptive(
                    "astryx-background-pink",
                    AdaptiveColor::rgb(0xffc0d7, 0x572b3d),
                ),
                theme::adaptive("astryx-text-pink", AdaptiveColor::rgb(0x70003f, 0xffa9ca)),
            ),
            Self::Purple => (
                theme::adaptive(
                    "astryx-background-purple",
                    AdaptiveColor::rgb(0xf7d5ff, 0x4a2f51),
                ),
                theme::adaptive("astryx-text-purple", AdaptiveColor::rgb(0x5c0e6c, 0xeaacf8)),
            ),
            Self::Red => (
                theme::adaptive(
                    "astryx-background-red",
                    AdaptiveColor::rgb(0xffc4be, 0x5b2b28),
                ),
                theme::adaptive("astryx-text-red", AdaptiveColor::rgb(0x76000c, 0xffaea7)),
            ),
            Self::Teal => (
                theme::adaptive(
                    "astryx-background-teal",
                    AdaptiveColor::rgb(0xa9e2d6, 0x28413c),
                ),
                theme::adaptive("astryx-text-teal", AdaptiveColor::rgb(0x00463d, 0x90d7c8)),
            ),
            Self::Yellow => (
                theme::adaptive(
                    "astryx-background-yellow",
                    AdaptiveColor::rgb(0xfae19e, 0x453a1c),
                ),
                theme::adaptive("astryx-text-yellow", AdaptiveColor::rgb(0x4b3900, 0xeec448)),
            ),

            Self::Custom(name) => (
                theme::adaptive(&format!("astryx-background-{name}"), theme::neutral()),
                theme::adaptive(&format!("astryx-text-{name}"), theme::foreground()),
            ),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Props)]
pub struct BadgeProps {
    #[prop(default)]
    pub variant: Prop<BadgeVariant>,
    /// Visible text, count or custom content.
    pub label: Prop<NodeContent>,
    pub icon: Prop<Option<NodeContent>>,
}

#[component]
pub fn Badge(props: BadgeProps, cx: Scope<NoEvent>) -> impl IntoElement {
    let colors = computed(move || props.variant.get().colors());
    view()
        .self_start()
        .flex_row()
        .justify_center()
        .items_center()
        .gap(px(4.))
        .px(px(8.))
        .min_h(px(20.))
        .min_w(px(0.))
        .max_w(relative(1.))
        .rounded_full()
        .overflow_hidden()
        .text_size(px(12.))
        .font_weight(FontWeight::MEDIUM)
        .bg(move || colors.get().0)
        .text_color(move || colors.get().1)
        .tooltip(tip(move || {
            super::text::scalar_text(&props.label.get())
                .unwrap_or_default()
                .into()
        }))
        .child(slot(props.icon, cx.__host(), "icon"))
        .child(dynamic(move || {
            let label = props.label.get();
            match super::text::scalar_text(&label) {
                Some(value) => text(value).min_w(px(0.)).truncate().into_element(),
                None => label.render(cx.__host(), "label"),
            }
        }))
}
