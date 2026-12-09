//! Decorative state visuals for checkboxes, radios, and selection marks.
use super::chat::visible;
use crate::{IconColor, IconSize, NodeContent, theme};
use nsh_core::prelude::*;

/// Indicator size scale matching the owning control sizes.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum IndicatorSize {
    Sm,
    #[default]
    Md,
}

impl IndicatorSize {
    fn box_points(self) -> Points {
        px(match self {
            Self::Sm => 20.,
            Self::Md => 24.,
        })
    }

    fn checkmark_points(self) -> Points {
        px(match self {
            Self::Sm => 12.,
            Self::Md => 14.,
        })
    }

    fn dash_width(self) -> Points {
        px(match self {
            Self::Sm => 10.,
            Self::Md => 12.,
        })
    }

    fn dot_points(self) -> Points {
        px(match self {
            Self::Sm => 8.,
            Self::Md => 10.,
        })
    }
}

/// Which edge of its row an indicator sits on.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum IndicatorPosition {
    #[default]
    Start,
    End,
}

/// State vocabulary for single-selection indicators (radio, check).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SingleSelectionIndicatorState {
    #[default]
    Unchecked,
    Checked,
}

/// State vocabulary for multi-selection indicators (checkbox).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum MultiSelectionIndicatorState {
    #[default]
    Unchecked,
    Checked,
    Indeterminate,
}

fn muted_fill() -> AdaptiveColor {
    theme::adaptive(
        "astryx-background-muted",
        AdaptiveColor::rgb(0xf1f1f1, 0x1b1b1b),
    )
}

fn emphasized_border() -> AdaptiveColor {
    theme::adaptive(
        "astryx-border-emphasized",
        AdaptiveColor::rgb(0xd4d4d4, 0x525252),
    )
}

fn has_children(children: Prop<Option<NodeContent>>) -> bool {
    children.get().as_ref().is_some_and(visible)
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct CheckboxIndicatorProps {
    /// Visual state to draw: unchecked, checked, or indeterminate.
    pub state: Prop<MultiSelectionIndicatorState>,
    /// Box size: sm (20pt) or md (24pt, default).
    #[prop(default)]
    pub size: Prop<IndicatorSize>,
    /// Visual disabled styling; the owning control keeps disabled semantics.
    #[prop(default)]
    pub is_disabled: Prop<bool>,
    /// Optional content rendered inside the box instead of the default mark.
    pub children: Prop<Option<NodeContent>>,
}

/// Decorative checkbox visual: a rounded square with a checkmark or dash.
#[component]
pub fn CheckboxIndicator(props: CheckboxIndicatorProps, cx: Scope<NoEvent>) -> impl IntoElement {
    theme::enable_surface_foreground_inheritance();
    let host = cx.__host();
    let marked = move || props.state.get() != MultiSelectionIndicatorState::Unchecked;

    view()
        .size(move || props.size.get().box_points())
        .flex_shrink_0()
        .rounded(px(4.))
        .border_1()
        .items_center()
        .justify_center()
        .bg(move || {
            if marked() {
                theme::accent()
            } else if props.is_disabled.get() {
                muted_fill()
            } else {
                theme::surface()
            }
        })
        .border_color(move || {
            if props.is_disabled.get() {
                theme::border()
            } else if marked() {
                theme::accent()
            } else {
                emphasized_border()
            }
        })
        .text_color(move || {
            if marked() {
                theme::on_accent()
            } else {
                theme::accent()
            }
        })
        .opacity(move || if props.is_disabled.get() { 0.5_f32 } else { 1. })
        .focusable(false)
        .accessibility_elements_hidden(true)
        .child(dynamic(move || {
            if has_children(props.children) {
                return props
                    .children
                    .get()
                    .map(|content| content.render(host, "children"));
            }
            match props.state.get() {
                MultiSelectionIndicatorState::Checked => Some(
                    super::checkbox::checkmark(move || props.size.get().checkmark_points())
                        .into_element(),
                ),
                MultiSelectionIndicatorState::Indeterminate => Some(
                    view()
                        .w(move || props.size.get().dash_width())
                        .h(px(2.))
                        .rounded_full()
                        .bg(theme::on_accent)
                        .into_element(),
                ),
                MultiSelectionIndicatorState::Unchecked => None,
            }
        }))
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct RadioIndicatorProps {
    /// Visual state to draw: unchecked or checked.
    pub state: Prop<SingleSelectionIndicatorState>,
    /// Circle size: sm (20pt) or md (24pt, default).
    #[prop(default)]
    pub size: Prop<IndicatorSize>,
    /// Visual disabled styling; the owning control keeps disabled semantics.
    #[prop(default)]
    pub is_disabled: Prop<bool>,
    /// Optional content rendered inside the circle instead of the inner dot.
    pub children: Prop<Option<NodeContent>>,
}

/// Decorative radio visual: a circle with a centered inner dot when checked.
#[component]
pub fn RadioIndicator(props: RadioIndicatorProps, cx: Scope<NoEvent>) -> impl IntoElement {
    theme::enable_surface_foreground_inheritance();
    let host = cx.__host();
    let checked = move || props.state.get() == SingleSelectionIndicatorState::Checked;

    view()
        .size(move || props.size.get().box_points())
        .flex_shrink_0()
        .rounded_full()
        .border_1()
        .items_center()
        .justify_center()
        .bg(move || {
            if checked() {
                theme::accent()
            } else if props.is_disabled.get() {
                muted_fill()
            } else {
                theme::surface()
            }
        })
        .border_color(move || {
            if props.is_disabled.get() {
                theme::border()
            } else if checked() {
                theme::accent()
            } else {
                emphasized_border()
            }
        })
        .text_color(move || {
            if checked() {
                theme::on_accent()
            } else {
                theme::accent()
            }
        })
        .opacity(move || if props.is_disabled.get() { 0.5_f32 } else { 1. })
        .focusable(false)
        .accessibility_elements_hidden(true)
        .child(dynamic(move || {
            if has_children(props.children) {
                return props
                    .children
                    .get()
                    .map(|content| content.render(host, "children"));
            }
            if checked() {
                Some(
                    view()
                        .size(move || props.size.get().dot_points())
                        .rounded_full()
                        .bg(theme::on_accent)
                        .into_element(),
                )
            } else {
                None
            }
        }))
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct CheckIndicatorProps {
    /// Visual state to draw: unchecked (empty) or checked (check icon).
    pub state: Prop<SingleSelectionIndicatorState>,
    /// Control size hint. Defaults to md.
    #[prop(default)]
    pub size: Prop<IndicatorSize>,
    /// Visual disabled styling; the owning control keeps disabled semantics.
    #[prop(default)]
    pub is_disabled: Prop<bool>,
    /// Optional content rendered in the 16x16 slot instead of the check mark.
    pub children: Prop<Option<NodeContent>>,
}

/// Decorative single-selection mark: a check icon when checked, nothing when unchecked.
#[component]
pub fn CheckIndicator(props: CheckIndicatorProps, cx: Scope<NoEvent>) -> impl IntoElement {
    theme::enable_surface_foreground_inheritance();
    let host = cx.__host();
    dynamic(move || {
        if has_children(props.children) {
            return Some(
                view()
                    .size(px(16.))
                    .flex_shrink_0()
                    .items_center()
                    .justify_center()
                    .focusable(false)
                    .accessibility_elements_hidden(true)
                    .text_color(move || {
                        if props.is_disabled.get() {
                            theme::text_disabled()
                        } else {
                            theme::accent()
                        }
                    })
                    .child(dynamic(move || {
                        props
                            .children
                            .get()
                            .map(|content| content.render(host, "children"))
                    }))
                    .into_element(),
            );
        }

        if props.state.get() != SingleSelectionIndicatorState::Checked {
            return None;
        }

        Some(
            view()
                .size(px(16.))
                .flex_shrink_0()
                .items_center()
                .justify_center()
                .focusable(false)
                .accessibility_elements_hidden(true)
                .child(
                    crate::icon("check")
                        .size(IconSize::Sm)
                        .color(move || {
                            Some(if props.is_disabled.get() {
                                IconColor::Disabled
                            } else {
                                IconColor::Accent
                            })
                        }),
                )
                .into_element(),
        )
    })
}
