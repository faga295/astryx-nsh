use super::{
    chat::slot,
    field::{effective_rtl, inline_row},
    interaction::{self, DisabledTabStop, FocusRingTone, InteractiveChromeOptions},
    interactive_card::activate,
    theme_variant::theme_variant,
};
use crate::{BadgeVariant, ButtonClickHandler, ButtonSize, NodeContent, theme};
use nsh_core::{AccessibilityState, LineHeight, prelude::*};

/// Internal reactive context letting `PowerSearch` and `Typeahead` supply full
/// accessible names, descriptions, focus refs, and popup ARIA on a single `Token`.
#[derive(Clone, Copy)]
pub(super) struct TokenNamingContext {
    pub action_name: Prop<SharedString>,
    pub remove_name: Prop<SharedString>,
    pub description: Prop<Option<SharedString>>,
    pub action_ref: Option<ElementRef>,
    pub has_popup: Prop<bool>,
    pub expanded: Prop<Option<bool>>,
}

#[derive(Clone, Debug, PartialEq, Props)]
struct ScopedOwnerProps {
    content: Prop<Option<NodeContent>>,
}

/// Evaluates a single `Token` inside its own `Owner` carrying reactive `TokenNamingContext`,
/// preventing sibling tokens in a list from overwriting each other's context.
#[component]
fn ScopedOwner(props: ScopedOwnerProps, cx: Scope<NoEvent>) -> impl IntoElement {
    let host = cx.__host();
    dynamic(move || props.content.get().map(|c| c.render(host, "content")))
}

pub(super) fn with_token_context(
    ctx: TokenNamingContext,
    render: impl Fn() -> AnyElement + 'static,
) -> impl IntoElement {
    scoped_owner().content(Some(NodeContent::new(move || {
        provide_context(ctx);
        render()
    })))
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
            Self::Default => return (theme::neutral(), theme::foreground()),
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
    /// Caller-supplied accessible label forwarded to the clickable token button.
    pub aria_label: Prop<Option<SharedString>>,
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
    let main_focused = signal(false);
    let space_pressed = signal(false);
    let label = move || {
        view()
            .style_with(move |s| inline_row(s, effective_rtl()))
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
    let action_name = move || {
        props
            .aria_label
            .get()
            .filter(|s| !s.is_empty())
            .or_else(|| {
                naming
                    .map(|n| n.action_name.get())
                    .filter(|s| !s.is_empty())
            })
            .unwrap_or_else(|| props.label.get())
    };
    let remove_name = move || {
        naming
            .map(|n| n.remove_name.get())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| props.label.get())
    };
    let effective_description = move || {
        naming
            .and_then(|n| n.description.get())
            .or_else(|| props.description.get())
    };
    let is_interactive = computed(interactive);
    dynamic(move || {
        let is_int = is_interactive.get();
        let pill = view()
            .app_class("w-fit")
            .style_with(move |s| inline_row(s, effective_rtl()))
            .items_center()
            .rounded(theme::radius_inner)
            .min_w(px(0.))
            .max_w(relative(1.))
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
                    if is_int && enabled_fn() {
                        theme::button_hover(bg_color())
                    } else {
                        bg_color()
                    }
                })
            })
            .active(move |s| {
                s.bg(move || {
                    if is_int && enabled_fn() {
                        theme::button_pressed(bg_color())
                    } else {
                        bg_color()
                    }
                })
            })
            .style_when(
                move || is_int && enabled_fn() && space_pressed.get(),
                move |s| s.bg(move || theme::button_pressed(bg_color())),
            )
            .style_when(
                move || is_int && main_focused.get(),
                |s| interaction::focus_ring_style(s, FocusRingTone::Accent),
            )
            .style_when(props.is_disabled, |s| {
                s.opacity(0.5).cursor(Cursor::Default)
            })
            .cursor(move || {
                if is_int && enabled_fn() {
                    Cursor::Pointer
                } else {
                    Cursor::Default
                }
            });
        let pill = if is_int {
            interaction::non_button_pointer_activate(pill, disabled_fn, move |p| {
                activate(
                    *p,
                    props.click_handler.get_untracked(),
                    href.get_untracked(),
                );
            })
        } else {
            pill
        };
        let main_node = {
            let base = label().optional_hint(effective_description);
            if !is_int {
                if props.is_label_hidden.get() {
                    base.label(action_name)
                } else {
                    base
                }
            } else {
                let mut btn = base
                    .label(action_name)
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
                    .optional_accessibility_description(move || {
                        let extra = effective_description();
                        if naming.and_then(|n| n.description.get()).is_some() {
                            extra
                        } else {
                            interaction::disabled_accessibility_description(
                                props.is_disabled.get(),
                                None,
                                extra,
                            )
                        }
                    })
                    .accessibility_state(move || AccessibilityState {
                        has_popup: naming.is_some_and(|n| n.has_popup.get()),
                        expanded: naming.and_then(|n| n.expanded.get()),
                        ..Default::default()
                    })
                    .focus_visible(|s| s.outline(px(0.)))
                    .on_focus(move || main_focused.set(true))
                    .on_blur(move || {
                        main_focused.set(false);
                        space_pressed.set(false);
                    })
                    .on_key_down(move |event: &KeyEvent| {
                        if !props.is_disabled.get_untracked()
                            && href.get_untracked().is_none()
                            && event.key == " "
                            && !event.repeat
                            && !event.modifiers.ctrl
                            && !event.modifiers.alt
                            && !event.modifiers.cmd
                        {
                            space_pressed.set(true);
                        }
                    })
                    .on_key_up(move |event: &KeyEvent| {
                        if event.key == " " {
                            space_pressed.set(false);
                        }
                    });
                if let Some(el_ref) = naming.and_then(|n| n.action_ref) {
                    btn = btn.element_ref(&el_ref);
                }
                interaction::guarded_press(
                    interaction::apply_disabled_contract(
                        btn,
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
            }
        };
        pill.child(main_node).child(when(
            move || props.remove_handler.get().is_some(),
            move || {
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
    })
}
