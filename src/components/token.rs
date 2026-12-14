use super::{
    chat::slot,
    field::effective_rtl,
    interaction::{self, DisabledTabStop, FocusRingTone, InteractiveChromeOptions},
    interactive_card::activate,
    theme_variant::theme_variant,
};
use crate::{BadgeVariant, ButtonClickHandler, ButtonSize, NodeContent, theme};
use nsh_core::{LineHeight, prelude::*};

/// Internal context letting `PowerSearch` supply full accessible names when
/// `label` and `end_content` split a filter chip into prefix + bold value.
#[derive(Clone, Debug)]
pub(super) struct TokenNamingContext {
    pub action_name: SharedString,
    pub remove_name: SharedString,
}

#[derive(Clone, Debug, PartialEq, Props)]
pub(super) struct NamedTokenScopeProps {
    pub action_name: Prop<SharedString>,
    pub remove_name: Prop<SharedString>,
    pub content: Prop<Option<NodeContent>>,
}

/// Evaluates a single `Token` inside its own `Owner` carrying `TokenNamingContext`,
/// preventing sibling tokens in a list from overwriting each other's context.
#[component]
pub(super) fn NamedTokenScope(props: NamedTokenScopeProps) -> impl IntoElement {
    provide_context(TokenNamingContext {
        action_name: props.action_name.get_untracked(),
        remove_name: props.remove_name.get_untracked(),
    });
    match props.content.get_untracked() {
        Some(NodeContent::Native(render)) => render(),
        _ => view().into_element(),
    }
}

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
    theme::enable_icon_foreground_inheritance();
    let naming = use_context::<TokenNamingContext>();
    let href = computed(move || props.href.get().filter(|v| super::valid_destination(v)));
    let interactive = move || href.get().is_some() || props.click_handler.get().is_some();
    let colors = computed(move || props.color.get().colors());
    let bg_color = move || colors.get().0;
    let disabled_fn = move || props.is_disabled.get();
    let enabled_fn = move || !props.is_disabled.get();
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
    let action_name = {
        let naming = naming.clone();
        move || {
            naming
                .as_ref()
                .map(|n| n.action_name.clone())
                .unwrap_or_else(|| props.label.get())
        }
    };
    let remove_name = {
        let naming = naming.clone();
        move || {
            naming
                .as_ref()
                .map(|n| n.remove_name.clone())
                .unwrap_or_else(|| props.label.get())
        }
    };
    view()
        .flex_row()
        .items_center()
        .rounded(theme::radius_inner)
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
        .text_size(px(12.))
        .line_height(LineHeight::Points(px(20.)))
        .font_weight(FontWeight::MEDIUM)
        .bg(bg_color)
        .text_color(move || colors.get().1)
        .style_with(|s| theme::transition_colors(s, theme::MotionSpec::FAST))
        .hover(move |s| {
            s.bg(move || {
                if interactive() && enabled_fn() {
                    theme::button_hover(bg_color())
                } else {
                    bg_color()
                }
            })
        })
        .active(move |s| {
            s.bg(move || {
                if interactive() && enabled_fn() {
                    theme::button_pressed(bg_color())
                } else {
                    bg_color()
                }
            })
        })
        .style_when(props.is_disabled, |s| {
            s.opacity(0.5).cursor(Cursor::Default)
        })
        .child(dynamic(move || {
            let action_name = action_name.clone();
            let base = label()
                .label(action_name)
                .optional_hint(props.description);
            if !interactive() {
                return base;
            }
            interaction::guarded_press(
                interaction::apply_disabled_contract(
                    base.role(move || {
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
                    .optional_accessibility_description(move || {
                        interaction::disabled_accessibility_description(
                            props.is_disabled.get(),
                            None,
                            props.description.get(),
                        )
                    })
                    .focus_visible(|s| interaction::focus_ring_style(s, FocusRingTone::Accent)),
                    disabled_fn,
                    DisabledTabStop::Focusable,
                ),
                disabled_fn,
                move |p| {
                    activate(
                        *p,
                        props.click_handler.get_untracked(),
                        href.get_untracked(),
                    );
                },
            )
        }))
        .child(when(
            move || props.remove_handler.get().is_some(),
            move || {
                let remove_name = remove_name.clone();
                let btn = interaction::apply_disabled_contract(
                    view()
                        .flex_shrink_0()
                        .w(px(16.))
                        .h(px(16.))
                        .items_center()
                        .justify_center()
                        .rounded(theme::radius_full)
                        .style_with(|s| {
                            let s = theme::transition_colors(s, theme::MotionSpec::FAST);
                            if effective_rtl() {
                                s.ml(px(-4.))
                            } else {
                                s.mr(px(-4.))
                            }
                        })
                        .role(AccessibilityRole::Button)
                        .label(move || {
                            format!("{} {}", super::field::local("Remove", "移除"), remove_name())
                        })
                        .optional_accessibility_description(move || {
                            interaction::disabled_accessibility_description(
                                props.is_disabled.get(),
                                None,
                                None,
                            )
                        })
                        .child(crate::icon("close").size(crate::IconSize::Xsm)),
                    disabled_fn,
                    DisabledTabStop::Focusable,
                );
                let btn = interaction::interactive_chrome(
                    btn,
                    enabled_fn,
                    interaction::transparent_fill,
                    InteractiveChromeOptions::default(),
                );
                interaction::guarded_press(btn, disabled_fn, move |p| {
                    activate(*p, props.remove_handler.get_untracked(), None);
                })
            },
        ))
}
