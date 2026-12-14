//! Decorative state visuals for checkboxes, radios, and selection marks.
use super::{
    chat::visible,
    interaction::{self, FocusRingTone},
};
use crate::{ContentRenderer, IconColor, IconSize, NodeContent, theme};
use nsh_core::{NodeId, prelude::*};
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

/// Props passed to a custom TSX checkbox indicator override.
#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct CheckboxIndicatorRequest {
    pub state: MultiSelectionIndicatorState,
    pub size: IndicatorSize,
    pub is_disabled: bool,
}

/// Props passed to a custom TSX radio indicator override.
#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct RadioIndicatorRequest {
    pub state: SingleSelectionIndicatorState,
    pub size: IndicatorSize,
    pub is_disabled: bool,
}

/// Rust-side theme/context overrides for selection indicators consumed by host controls
/// (`CheckboxInput`, `CheckboxListItem`, `RadioListItem`).
#[derive(Clone, Default)]
pub(crate) struct IndicatorOverrides {
    pub checkbox: Option<
        Rc<
            dyn Fn(
                NodeId,
                MultiSelectionIndicatorState,
                IndicatorSize,
                bool,
            ) -> Option<AnyElement>,
        >,
    >,
    pub radio: Option<
        Rc<
            dyn Fn(
                NodeId,
                SingleSelectionIndicatorState,
                IndicatorSize,
                bool,
            ) -> Option<AnyElement>,
        >,
    >,
}

pub(crate) fn provide_indicator_overrides(overrides: IndicatorOverrides) {
    provide_context(overrides);
}

#[derive(Clone, Debug, PartialEq, Props)]
#[doc(hidden)]
pub struct NativeIndicatorProviderProps {
    #[prop(default)]
    pub has_checkbox: Prop<bool>,
    pub render_checkbox: Prop<Option<ContentRenderer<CheckboxIndicatorRequest>>>,
    #[prop(default)]
    pub has_radio: Prop<bool>,
    pub render_radio: Prop<Option<ContentRenderer<RadioIndicatorRequest>>>,
    pub children: Prop<Children>,
}

/// Internal runtime bridge used by TSX `IndicatorProvider` to propagate custom checkbox and
/// radio indicators into native Rust host controls (`CheckboxInput`, `CheckboxList`, `RadioList`).
#[doc(hidden)]
#[component]
pub fn NativeIndicatorProvider(
    props: NativeIndicatorProviderProps,
    cx: Scope<NoEvent>,
) -> impl IntoElement {
    let provider_host = cx.__host();
    let parent = use_context::<IndicatorOverrides>();
    let parent_checkbox = parent.as_ref().and_then(|p| p.checkbox.clone());
    let parent_radio = parent.and_then(|p| p.radio);
    let checkbox_override = Rc::new(
        move |control_host: NodeId,
              state: MultiSelectionIndicatorState,
              size: IndicatorSize,
              is_disabled: bool| {
            if props.has_checkbox.get()
                && let Some(render) = props.render_checkbox.get()
            {
                return Some(render.render_snapshot(
                    provider_host,
                    format!("indicator-checkbox:{control_host}"),
                    CheckboxIndicatorRequest {
                        state,
                        size,
                        is_disabled,
                    },
                ));
            }
            parent_checkbox
                .as_ref()
                .and_then(|fallback| fallback(control_host, state, size, is_disabled))
        },
    );
    let radio_override = Rc::new(
        move |control_host: NodeId,
              state: SingleSelectionIndicatorState,
              size: IndicatorSize,
              is_disabled: bool| {
            if props.has_radio.get()
                && let Some(render) = props.render_radio.get()
            {
                return Some(render.render_snapshot(
                    provider_host,
                    format!("indicator-radio:{control_host}"),
                    RadioIndicatorRequest {
                        state,
                        size,
                        is_disabled,
                    },
                ));
            }
            parent_radio
                .as_ref()
                .and_then(|fallback| fallback(control_host, state, size, is_disabled))
        },
    );
    provide_indicator_overrides(IndicatorOverrides {
        checkbox: Some(checkbox_override),
        radio: Some(radio_override),
    });
    props.children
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
    control_host: NodeId,
    state: impl Fn() -> MultiSelectionIndicatorState + Copy + 'static,
    size: impl Fn() -> IndicatorSize + Copy + 'static,
    disabled: impl Fn() -> bool + Copy + 'static,
    busy: impl Fn() -> bool + Copy + 'static,
    hovered: impl Fn() -> bool + Copy + 'static,
    pressed: impl Fn() -> bool + Copy + 'static,
    focused: Signal<bool>,
    apply_disabled_opacity: bool,
) -> AnyElement {
    let default_box = move || {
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
            .opacity(move || {
                if apply_disabled_opacity && disabled() {
                    0.5_f32
                } else {
                    1.
                }
            })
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
    };
    if let Some(custom) = use_context::<IndicatorOverrides>().and_then(|ov| ov.checkbox) {
        return dynamic(move || {
            if let Some(el) = custom(control_host, state(), size(), disabled()) {
                view()
                    .flex_shrink_0()
                    .project_focused(focused)
                    .focus_visible(|s| interaction::focus_ring_style(s, FocusRingTone::Accent))
                    .accessibility_elements_hidden(true)
                    .child(el)
                    .into_element()
            } else {
                default_box().into_element()
            }
        });
    }
    default_box().into_element()
}

/// Shared radio indicator visual used by `RadioListItem` (solid accent circle with
/// on-accent inner dot, hover tint, pressed overlay, circle-bound focus ring, and
/// `IndicatorOverrides` lookup).
#[allow(clippy::too_many_arguments)]
pub(crate) fn radio_indicator_interactive(
    control_host: NodeId,
    state: impl Fn() -> SingleSelectionIndicatorState + Copy + 'static,
    size: impl Fn() -> IndicatorSize + Copy + 'static,
    disabled: impl Fn() -> bool + Copy + 'static,
    hovered: impl Fn() -> bool + Copy + 'static,
    pressed: impl Fn() -> bool + Copy + 'static,
    focused: Signal<bool>,
    apply_disabled_opacity: bool,
) -> AnyElement {
    let default_circle = move || {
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
            .opacity(move || {
                if apply_disabled_opacity && disabled() {
                    0.5_f32
                } else {
                    1.
                }
            })
            .project_focused(focused)
            .focus_visible(|s| interaction::focus_ring_style(s, FocusRingTone::Accent))
            .accessibility_elements_hidden(true)
            .child(when(checked, move || {
                view()
                    .size(move || size().dot_points())
                    .rounded_full()
                    .bg(theme::on_accent)
            }))
    };
    if let Some(custom) = use_context::<IndicatorOverrides>().and_then(|ov| ov.radio) {
        return dynamic(move || {
            if let Some(el) = custom(control_host, state(), size(), disabled()) {
                view()
                    .flex_shrink_0()
                    .rounded_full()
                    .project_focused(focused)
                    .focus_visible(|s| interaction::focus_ring_style(s, FocusRingTone::Accent))
                    .accessibility_elements_hidden(true)
                    .child(el)
                    .into_element()
            } else {
                default_circle().into_element()
            }
        });
    }
    default_circle().into_element()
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
