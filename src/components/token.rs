use super::{chat::slot, interactive_card::activate, theme_variant::theme_variant};
use crate::{BadgeVariant, ButtonClickHandler, ButtonSize, NodeContent, theme};
use nsh_core::prelude::*;

theme_variant!(
    TokenColor,
    TokenColorMap,
    Default,
    Default = "default",
    Red = "red",
    Orange = "orange",
    Yellow = "yellow",
    Green = "green",
    Teal = "teal",
    Cyan = "cyan",
    Blue = "blue",
    Purple = "purple",
    Pink = "pink",
    Gray = "gray"
);

impl TokenColor {
    fn colors(self) -> (AdaptiveColor, AdaptiveColor) {
        match self {
            Self::Default => BadgeVariant::Neutral,
            Self::Red => BadgeVariant::Red,
            Self::Orange => BadgeVariant::Orange,
            Self::Yellow => BadgeVariant::Yellow,
            Self::Green => BadgeVariant::Green,
            Self::Teal => BadgeVariant::Teal,
            Self::Cyan => BadgeVariant::Cyan,
            Self::Blue => BadgeVariant::Blue,
            Self::Purple => BadgeVariant::Purple,
            Self::Pink => BadgeVariant::Pink,
            Self::Gray => {
                return (
                    theme::adaptive(
                        "astryx-background-gray",
                        AdaptiveColor::rgb(0xe2e2e2, 0x303030),
                    ),
                    theme::adaptive("astryx-text-gray", theme::foreground()),
                );
            }
            Self::Custom(s) => BadgeVariant::Custom(s),
        }
        .colors()
    }
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct TokenProps {
    pub label: Prop<SharedString>,
    #[prop(default)]
    pub size: Prop<ButtonSize>,
    #[prop(default)]
    pub color: Prop<TokenColor>,
    pub icon: Prop<Option<NodeContent>>,
    #[prop(default)]
    pub is_disabled: Prop<bool>,
    #[prop(rename = "onRemove")]
    pub remove_handler: Prop<Option<ButtonClickHandler>>,
    #[prop(rename = "onClick")]
    pub click_handler: Prop<Option<ButtonClickHandler>>,
    pub href: Prop<Option<SharedString>>,
    pub description: Prop<Option<SharedString>>,
    pub end_content: Prop<Option<NodeContent>>,
    #[prop(default)]
    pub is_label_hidden: Prop<bool>,
}

#[component]
pub fn Token(props: TokenProps, cx: Scope<NoEvent>) -> impl IntoElement {
    theme::enable_surface_foreground_inheritance();
    let href = computed(move || props.href.get().filter(|v| super::valid_destination(v)));
    let interactive = move || href.get().is_some() || props.click_handler.get().is_some();
    let colors = computed(move || props.color.get().colors());
    let label = move || {
        view()
            .flex_row()
            .items_center()
            .gap(px(4.))
            .min_w(px(0.))
            .flex_shrink(1.0_f32)
            .overflow_hidden()
            .child(slot(props.icon, cx.__host(), "icon"))
            .child(when(
                move || !props.is_label_hidden.get(),
                move || {
                    text(props.label)
                        .min_w(px(0.))
                        .flex_shrink(1.0_f32)
                        .truncate()
                },
            ))
            .child(slot(props.end_content, cx.__host(), "endContent"))
    };
    view()
        .flex_row()
        .self_start()
        .items_center()
        .rounded_full()
        .min_w(px(0.))
        .max_w(relative(1.))
        .overflow_hidden()
        .gap(px(4.))
        .px(px(8.))
        .h(move || {
            px(match props.size.get() {
                ButtonSize::Sm => 20.,
                ButtonSize::Md => 24.,
                ButtonSize::Lg => 28.,
            })
        })
        .text_size(move || {
            px(if props.size.get() == ButtonSize::Sm {
                12.
            } else {
                14.
            })
        })
        .bg(move || colors.get().0)
        .text_color(move || colors.get().1)
        .style_when(props.is_disabled, |s| s.opacity(0.5))
        .child(dynamic(move || {
            let label = label().label(props.label).optional_hint(props.description);
            if !interactive() {
                return label;
            }
            label
                .focusable(true)
                .disabled(props.is_disabled)
                .role(move || {
                    if href.get().is_some() {
                        AccessibilityRole::Link
                    } else {
                        AccessibilityRole::Button
                    }
                })
                .__link_href(move || {
                    if props.is_disabled.get() {
                        None
                    } else {
                        href.get()
                    }
                })
                .focus_visible(|s| s.outline(px(2.)).outline_color(theme::focus))
                .on_press(move |p: &PressEvent| {
                    if !props.is_disabled.get_untracked() {
                        activate(
                            *p,
                            props.click_handler.get_untracked(),
                            href.get_untracked(),
                        );
                    }
                })
        }))
        .child(when(
            move || props.remove_handler.get().is_some(),
            move || {
                view()
                    .flex_shrink_0()
                    .focusable(true)
                    .disabled(props.is_disabled)
                    .role(AccessibilityRole::Button)
                    .label(move || {
                        format!(
                            "{} {}",
                            super::field::local("Remove", "移除"),
                            props.label.get()
                        )
                    })
                    .focus_visible(|s| s.outline(px(2.)).outline_color(theme::focus))
                    .on_press(move |p: &PressEvent| {
                        if !props.is_disabled.get_untracked() {
                            activate(*p, props.remove_handler.get_untracked(), None);
                        }
                    })
                    .child(crate::icon("close").size(crate::IconSize::Xsm))
            },
        ))
}
