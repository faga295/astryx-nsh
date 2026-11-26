use crate::theme;
use nsh_base::{OpenChangeReason, TooltipEvent, tooltip};
use nsh_core::{
    AccessibilityState, BoxShadow, Color, LineHeight,
    element::{
        Animation, StyleRefinement, Timing, announce_for_accessibility, dark, locale, measure_text,
        open_url, os, reduce_motion,
    },
    open_url::check_url,
    platform::Os,
    prelude::*,
};

/// The visual priority of a Button.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
pub enum ButtonVariant {
    #[default]
    Secondary,
    Primary,
    Ghost,
    Destructive,
}

/// The height of a Button and the default size of its icon slot.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
pub enum ButtonSize {
    Sm,
    #[default]
    Md,
    Lg,
}

impl ButtonSize {
    fn height(self) -> Points {
        px(match self {
            Self::Sm => 28.0,
            Self::Md => 32.0,
            Self::Lg => 36.0,
        })
    }

    fn icon_size(self) -> Points {
        px(match self {
            Self::Sm | Self::Md => 16.0,
            Self::Lg => 20.0,
        })
    }
}

/// The resting shadow of a standalone Button.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
pub enum ButtonElevation {
    #[default]
    None,
    Low,
    Med,
    High,
}

impl ButtonElevation {
    pub(super) fn style(self, style: StyleRefinement) -> StyleRefinement {
        let (near, far, inset) = match self {
            Self::None => return style,
            Self::Low => ((2.0, 4.0, 13, 64), (4.0, 8.0, 26, 102), 20),
            Self::Med => ((2.0, 4.0, 13, 89), (4.0, 12.0, 26, 128), 31),
            Self::High => ((4.0, 6.0, 26, 128), (12.0, 24.0, 38, 179), 38),
        };
        let dark = dark();
        let shadow = |(offset, blur, light_alpha, dark_alpha)| BoxShadow {
            offset_x: px(0.0),
            offset_y: px(offset),
            blur: px(blur),
            spread: px(0.0),
            color: Color::rgba(0, 0, 0, if dark { dark_alpha } else { light_alpha }),
            inset: false,
        };
        let edge = BoxShadow {
            offset_x: px(0.0),
            offset_y: px(0.0),
            blur: px(0.0),
            spread: px(1.0),
            color: Color::rgba(255, 255, 255, if dark { inset } else { 0 }),
            inset: true,
        };
        style.shadow([shadow(near), shadow(far), edge])
    }
}

/// Properties shared by Rust and TSX Button instances.
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ButtonProps {
    /// Accessible name and default visible label.
    pub label: Prop<SharedString>,
    /// Visual priority. Defaults to secondary.
    #[prop(default)]
    pub variant: Prop<ButtonVariant>,
    /// Control height. Defaults to md.
    #[prop(default)]
    pub size: Prop<ButtonSize>,
    /// Resting shadow. Defaults to none.
    #[prop(default)]
    pub elevation: Prop<ButtonElevation>,
    /// Dim the button, suppress activation and skip it during Tab traversal.
    #[prop(default)]
    pub is_disabled: Prop<bool>,
    /// Show a spinner and keep the current focus. Prevent repeat activation by default.
    #[prop(default)]
    pub is_loading: Prop<bool>,
    /// Allow another activation while loading. The caller owns the in-flight action.
    #[prop(default)]
    pub is_interruptible: Prop<bool>,
    /// Show just the icon in a square button. Falls back to the label when no icon is passed.
    #[prop(default)]
    pub is_icon_only: Prop<bool>,
    /// A decorative leading icon.
    pub icon: Prop<Option<Slot>>,
    /// Decorative content after the label.
    pub end_content: Prop<Option<Slot>>,
    /// Replaces the visible label while preserving the accessible name.
    pub children: Prop<Children>,
    /// Width in points or a percentage of the parent. Omit for content width.
    pub width: Prop<Option<DefiniteLength>>,
    /// A hint shown on hover or keyboard focus.
    pub tooltip: Prop<Option<SharedString>>,
    /// A link destination. Handle local routes in `onClick`.
    pub href: Prop<Option<SharedString>>,
}

/// Events emitted by a Button.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ButtonEvent {
    /// Activated by a pointer, touch or the keyboard.
    Click,
}

/// An Astryx Neutral action or link with a caller-controlled loading state.
#[component]
pub fn Button(props: ButtonProps, cx: Scope<ButtonEvent>) -> impl IntoElement {
    let icon_only = computed(move || props.is_icon_only.get() && props.icon.get().is_some());
    let enabled = move || {
        !props.is_disabled.get() && (!props.is_loading.get() || props.is_interruptible.get())
    };
    let fill = move || props.variant.get().fill();
    let foreground = move || props.variant.get().foreground();
    let destination = computed(move || props.href.get().filter(|href| valid_destination(href)));
    let is_link = move || !props.is_disabled.get() && destination.get().is_some();
    let has_href = computed(move || enabled() && destination.get().is_some());

    effect(move || {
        if props.is_loading.get() {
            let message = match untracked(locale).language() {
                "zh" => "正在加载",
                _ => "Loading",
            };
            announce_for_accessibility(message);
        }
    });

    let handle = element_ref();
    let focused = signal(false);
    // Web retags the anchor when href changes. Restore focus in the same
    // commit, yielding to an explicit focus move made by the caller.
    effect(move || {
        has_href.get();
        if os() == Os::Web && focused.get_untracked() && !props.is_disabled.get_untracked() {
            handle.focus_back(handle);
        }
    });

    let label_width = signal(None::<Points>);
    let cut_label = move || {
        !icon_only.get()
            && props.children.get().is_empty()
            && label_width.get().is_some_and(|width| {
                measure_text("500 14px system-ui", &props.label.get()).0 > width.0 + 0.5
            })
    };
    let tooltip_open = signal(false);
    let explicit_tooltip = move || {
        props
            .tooltip
            .get()
            .filter(|message| !message.trim().is_empty())
    };
    let tooltip_text = move || explicit_tooltip().unwrap_or_else(|| props.label.get());

    let content = view()
        .flex_row()
        .items_center()
        .min_w(px(0.0))
        .max_w(relative(1.0))
        .gap(px(8.0))
        .opacity(move || if props.is_loading.get() { 0.0_f32 } else { 1.0 })
        .pointer_events(PointerEvents::None)
        .accessibility_elements_hidden(true)
        .child(when(
            move || props.icon.get().is_some(),
            move || {
                view().slot(props.icon.get(), |slot| {
                    slot.size(move || props.size.get().icon_size())
                        .flex_shrink_0()
                        .items_center()
                        .justify_center()
                })
            },
        ))
        .child(when(
            move || !icon_only.get(),
            move || {
                view()
                    .flex_row()
                    .items_center()
                    .min_w(px(0.0))
                    .flex_shrink(1.0_f32)
                    .gap(px(8.0))
                    .child(when(
                        move || props.children.get().is_empty(),
                        move || {
                            text(props.label)
                                .min_w(px(0.0))
                                .flex_shrink(1.0_f32)
                                .truncate()
                                .on_layout(move |bounds: &Bounds<Points>| {
                                    label_width.set(Some(bounds.size.width));
                                })
                        },
                    ))
                    .child(when(
                        move || !props.children.get().is_empty(),
                        move || {
                            view()
                                .min_w(px(0.0))
                                .flex_shrink(1.0_f32)
                                .overflow_hidden()
                                .child(props.children)
                        },
                    ))
                    .child(when(
                        move || props.end_content.get().is_some(),
                        move || {
                            view().slot(props.end_content.get(), |slot| {
                                slot.flex_shrink_0().items_center().justify_center()
                            })
                        },
                    ))
            },
        ));

    view()
        .element_ref(&handle)
        .role(move || {
            if is_link() {
                AccessibilityRole::Link
            } else {
                AccessibilityRole::Button
            }
        })
        .label(props.label)
        .optional_hint(move || {
            explicit_tooltip().filter(|tip| tip.trim() != props.label.get().trim())
        })
        .accessibility_state(move || AccessibilityState {
            busy: props.is_loading.get(),
            ..AccessibilityState::default()
        })
        .__link_href(move || {
            if has_href.get() {
                destination.get()
            } else {
                None
            }
        })
        .focusable(true)
        .disabled(props.is_disabled)
        .relative()
        .self_start()
        .items_center()
        .justify_center()
        .min_h(move || props.size.get().height())
        .rounded(px(10.0))
        .bg(fill)
        .text_color(foreground)
        .text_size(px(14.0))
        .line_height(LineHeight::Points(px(20.0)))
        .font_weight(FontWeight::MEDIUM)
        .no_underline()
        .cursor(Cursor::Default)
        .style_with(move |s| {
            let s = if icon_only.get() {
                let side = props.size.get().height();
                s.size(side).min_w(side).flex_shrink_0()
            } else {
                s.w(props.width.get().map_or(Length::Auto, Length::from))
                    .min_w(px(0.0))
                    .max_w(relative(1.0))
                    .flex_shrink(1.0_f32)
                    .px(px(12.0))
            };
            props.elevation.get().style(s)
        })
        .style_when(enabled, |s| s.cursor_pointer())
        .hover(|s| {
            s.bg(move || {
                if enabled() {
                    theme::button_hover(fill())
                } else {
                    fill()
                }
            })
        })
        .active(|s| {
            s.bg(move || {
                if enabled() {
                    theme::button_pressed(fill())
                } else {
                    fill()
                }
            })
            .scale(move || {
                if enabled() && !reduce_motion() {
                    0.98_f32
                } else {
                    1.0
                }
            })
        })
        .focus_visible(|s| {
            s.outline(px(2.0))
                .outline_offset(px(3.0))
                .outline_color(move || match props.variant.get() {
                    ButtonVariant::Destructive => theme::danger(),
                    _ => theme::focus(),
                })
        })
        .disabled_style(|s| s.opacity(0.5))
        .on_focus(move || focused.set(true))
        .on_blur(move || focused.set(false))
        .on_press(move || {
            if enabled() {
                if let Some(href) = destination.get_untracked()
                    && check_url(&href).is_ok()
                {
                    drop(open_url(href.to_string()));
                }
                cx.emit(ButtonEvent::Click);
            }
        })
        .tooltip(
            tooltip()
                .open(move || {
                    Some(tooltip_open.get() && (explicit_tooltip().is_some() || cut_label()))
                })
                .on_open_change(move |event: &TooltipEvent| {
                    if let TooltipEvent::OpenChange(open, reason) = event {
                        tooltip_open.set(
                            *open
                                && (explicit_tooltip().is_some()
                                    || (*reason == OpenChangeReason::Focus && cut_label())),
                        );
                    }
                })
                .rounded(px(8.0))
                .bg(theme::foreground)
                .text_color(theme::surface)
                .text_size(px(12.0))
                .px(px(8.0))
                .py(px(4.0))
                .child(text(tooltip_text)),
        )
        .child(content)
        .child(when(props.is_loading, move || spinner(foreground)))
}

impl ButtonVariant {
    fn fill(self) -> AdaptiveColor {
        match self {
            Self::Secondary => theme::neutral(),
            Self::Primary => theme::accent(),
            Self::Ghost => AdaptiveColor::TRANSPARENT,
            Self::Destructive => theme::danger_muted(),
        }
    }

    fn foreground(self) -> AdaptiveColor {
        match self {
            Self::Primary => theme::on_accent(),
            Self::Destructive => theme::on_danger_muted(),
            Self::Secondary | Self::Ghost => theme::foreground(),
        }
    }
}

fn valid_destination(href: &str) -> bool {
    if href.is_empty() || href.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return false;
    }
    let first = href.split(['/', '?', '#']).next().unwrap_or_default();
    !first.contains(':') || check_url(href).is_ok()
}

fn spinner(foreground: impl Fn() -> AdaptiveColor + Copy + 'static) -> impl IntoElement {
    let angle = animated_value(0.0);
    effect(move || {
        if !reduce_motion() {
            let rotation =
                Animation::timing(&angle, 360.0, Timing::new(800.0, Easing::Linear)).looped(None);
            rotation.start();
            cleanup(move || rotation.stop());
        }
    });
    view()
        .absolute()
        .inset_0()
        .items_center()
        .justify_center()
        .pointer_events(PointerEvents::None)
        .accessibility_elements_hidden(true)
        .child(
            view()
                .size(px(14.0))
                .rounded_full()
                .border(px(2.0))
                .border_color(move || foreground().opacity(0.25))
                .border_t_color(foreground)
                .bind_rotate(&angle),
        )
}
