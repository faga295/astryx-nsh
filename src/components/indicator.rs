//! Decorative state visuals for checkboxes, radios, and selection marks.
use super::{
    chat::visible,
    interaction::{self, FocusRingTone},
};
use crate::{IconColor, IconSize, NodeContent, theme};
use nsh_core::prelude::*;
use std::rc::Rc;

/// Indicator size scale matching the owning control sizes.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum IndicatorSize {
    Sm,
    #[default]
    Md,
}

impl IndicatorSize {
    pub(crate) fn box_points(self) -> Points {
        px(match self {
            Self::Sm => 20.,
            Self::Md => 24.,
        })
    }

    pub(crate) fn checkmark_points(self) -> Points {
        px(match self {
            Self::Sm => 12.,
            Self::Md => 14.,
        })
    }

    pub(crate) fn dash_width(self) -> Points {
        px(match self {
            Self::Sm => 10.,
            Self::Md => 12.,
        })
    }

    pub(crate) fn dot_points(self) -> Points {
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

/// Rust-side theme/context overrides for selection indicators consumed by host controls
/// (`CheckboxInput`, `RadioListItem`) as well as standalone indicators.
#[derive(Clone, Default)]
pub(crate) struct IndicatorOverrides {
    pub checkbox: Option<Rc<dyn Fn(MultiSelectionIndicatorState, IndicatorSize, bool) -> AnyElement>>,
    pub radio: Option<Rc<dyn Fn(SingleSelectionIndicatorState, IndicatorSize, bool) -> AnyElement>>,
}

#[allow(dead_code)]
pub(crate) fn provide_indicator_overrides(overrides: IndicatorOverrides) {
    provide_context(overrides);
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

fn disabled_control_border() -> AdaptiveColor {
    theme::adaptive(
        "astryx-checkbox-disabled-border",
        AdaptiveColor::new(
            rgb(0).opacity(20. / 255.),
            rgb(0xffffff).opacity(26. / 255.),
        ),
    )
}

fn has_children(children: Prop<Option<NodeContent>>) -> bool {
    children.get().as_ref().is_some_and(visible)
}

/// Shared checkbox indicator visual used by `CheckboxInput` (with ancestor hover/press/focus
/// projection, optional busy spinner, and `IndicatorOverrides` lookup).
#[allow(clippy::too_many_arguments)]
pub(crate) fn checkbox_indicator_interactive(
    state: impl Fn() -> MultiSelectionIndicatorState + Copy + 'static,
    size: impl Fn() -> IndicatorSize + Copy + 'static,
    disabled: impl Fn() -> bool + Copy + 'static,
    busy: impl Fn() -> bool + Copy + 'static,
    hovered: impl Fn() -> bool + Copy + 'static,
    pressed: impl Fn() -> bool + Copy + 'static,
    focused: Signal<bool>,
) -> View {
    if let Some(custom) = use_context::<IndicatorOverrides>().and_then(|ov| ov.checkbox) {
        return view()
            .flex_shrink_0()
            .project_focused(focused)
            .focus_visible(|s| interaction::focus_ring_style(s, FocusRingTone::Accent))
            .accessibility_elements_hidden(true)
            .child(dynamic(move || custom(state(), size(), disabled())));
    }
    let marked = move || state() != MultiSelectionIndicatorState::Unchecked;
    let fill = move || {
        if marked() {
            theme::accent()
        } else if disabled() {
            muted_fill()
        } else {
            theme::surface()
        }
    };
    view()
        .relative()
        .size(move || size().box_points())
        .flex_shrink_0()
        .rounded(theme::radius_inner)
        .items_center()
        .justify_center()
        .border_1()
        .style_with(|s| theme::transition_colors(s, theme::MotionSpec::FAST))
        .bg(move || {
            let base = fill();
            if disabled() {
                base
            } else if pressed() {
                theme::button_pressed(base)
            } else if hovered() {
                theme::button_overlay(
                    base,
                    "astryx-checkbox-hover",
                    if marked() { 0.15 } else { 0.05 },
                )
            } else {
                base
            }
        })
        .border_color(move || {
            if disabled() {
                disabled_control_border()
            } else {
                let border = if marked() {
                    theme::accent()
                } else {
                    emphasized_border()
                };
                if hovered() {
                    theme::button_overlay(
                        border,
                        "astryx-checkbox-border-hover",
                        if marked() { 0.15 } else { 0.20 },
                    )
                } else {
                    border
                }
            }
        })
        .opacity(move || if disabled() { 0.5_f32 } else { 1. })
        .project_focused(focused)
        .focus_visible(|s| interaction::focus_ring_style(s, FocusRingTone::Accent))
        .accessibility_elements_hidden(true)
        .child(when(busy, move || {
            super::button::spinner_sized(px(10.), move || {
                if marked() {
                    theme::on_accent()
                } else {
                    theme::accent()
                }
            })
        }))
        .child(when(
            move || !busy() && state() == MultiSelectionIndicatorState::Indeterminate,
            move || {
                view()
                    .w(move || size().dash_width())
                    .h(px(2.))
                    .rounded_full()
                    .bg(theme::on_accent)
            },
        ))
        .child(when(
            move || !busy() && state() == MultiSelectionIndicatorState::Checked,
            move || super::checkbox::checkmark(move || size().checkmark_points()),
        ))
}

/// Shared radio indicator visual used by `RadioListItem` (solid accent circle with
/// on-accent inner dot, hover tint, pressed overlay, circle-bound focus ring, and
/// `IndicatorOverrides` lookup).
pub(crate) fn radio_indicator_interactive(
    state: impl Fn() -> SingleSelectionIndicatorState + Copy + 'static,
    size: impl Fn() -> IndicatorSize + Copy + 'static,
    disabled: impl Fn() -> bool + Copy + 'static,
    hovered: impl Fn() -> bool + Copy + 'static,
    pressed: impl Fn() -> bool + Copy + 'static,
    focused: Signal<bool>,
) -> View {
    if let Some(custom) = use_context::<IndicatorOverrides>().and_then(|ov| ov.radio) {
        return view()
            .flex_shrink_0()
            .rounded_full()
            .project_focused(focused)
            .focus_visible(|s| interaction::focus_ring_style(s, FocusRingTone::Accent))
            .accessibility_elements_hidden(true)
            .child(dynamic(move || custom(state(), size(), disabled())));
    }
    let checked = move || state() == SingleSelectionIndicatorState::Checked;
    let fill = move || {
        if checked() {
            theme::accent()
        } else if disabled() {
            muted_fill()
        } else {
            theme::surface()
        }
    };
    view()
        .relative()
        .size(move || size().box_points())
        .flex_shrink_0()
        .rounded_full()
        .border_1()
        .items_center()
        .justify_center()
        .style_with(|s| theme::transition_colors(s, theme::MotionSpec::FAST))
        .bg(move || {
            let base = fill();
            if disabled() {
                base
            } else if pressed() {
                theme::button_pressed(base)
            } else if hovered() {
                theme::button_overlay(
                    base,
                    "astryx-radio-hover",
                    if checked() { 0.15 } else { 0.05 },
                )
            } else {
                base
            }
        })
        .border_color(move || {
            if disabled() {
                theme::border()
            } else {
                let border = if checked() {
                    theme::accent()
                } else {
                    emphasized_border()
                };
                if hovered() {
                    theme::button_overlay(
                        border,
                        "astryx-radio-border-hover",
                        if checked() { 0.15 } else { 0.20 },
                    )
                } else {
                    border
                }
            }
        })
        .text_color(move || {
            if checked() {
                theme::on_accent()
            } else {
                theme::accent()
            }
        })
        .opacity(move || if disabled() { 0.5_f32 } else { 1. })
        .project_focused(focused)
        .focus_visible(|s| interaction::focus_ring_style(s, FocusRingTone::Accent))
        .accessibility_elements_hidden(true)
        .child(when(checked, move || {
            view()
                .size(move || size().dot_points())
                .rounded_full()
                .bg(theme::on_accent)
        }))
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
    theme::enable_icon_foreground_inheritance();
    let host = cx.__host();
    let marked = move || props.state.get() != MultiSelectionIndicatorState::Unchecked;

    view()
        .size(move || props.size.get().box_points())
        .flex_shrink_0()
        .rounded(theme::radius_inner)
        .border_1()
        .items_center()
        .justify_center()
        .style_with(|s| theme::transition_colors(s, theme::MotionSpec::FAST))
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
    theme::enable_icon_foreground_inheritance();
    let host = cx.__host();
    let checked = move || props.state.get() == SingleSelectionIndicatorState::Checked;

    view()
        .size(move || props.size.get().box_points())
        .flex_shrink_0()
        .rounded_full()
        .border_1()
        .items_center()
        .justify_center()
        .style_with(|s| theme::transition_colors(s, theme::MotionSpec::FAST))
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
    theme::enable_icon_foreground_inheritance();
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
