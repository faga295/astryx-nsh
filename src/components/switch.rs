use super::checkbox::render_binary_input;
use crate::{
    CheckboxChangeAction, CheckboxChangeHandler, CheckboxFocusHandler, CheckboxInputProps,
    CheckboxInputSize, CheckboxValue, InputStatus, NodeContent, theme,
};
use nsh_core::prelude::*;

#[derive(Debug, Clone, Copy, Default, PartialEq, PropEnum)]
pub enum SwitchLabelPosition {
    Start,
    #[default]
    End,
}
#[derive(Debug, Clone, Copy, Default, PartialEq, PropEnum)]
pub enum SwitchLabelSpacing {
    #[default]
    Hug,
    Spread,
}

#[derive(Clone, Debug, PartialEq, Props)]
pub struct SwitchProps {
    pub label: Prop<SharedString>,
    pub value: Prop<bool>,
    #[prop(default)]
    pub is_label_hidden: Prop<bool>,
    pub description: Prop<Option<SharedString>>,
    pub on_change: Prop<Option<CheckboxChangeHandler>>,
    pub change_action: Prop<Option<CheckboxChangeAction>>,
    #[prop(default)]
    pub is_loading: Prop<bool>,
    #[prop(default)]
    pub is_disabled: Prop<bool>,
    pub html_name: Prop<Option<SharedString>>,
    pub disabled_message: Prop<Option<SharedString>>,
    #[prop(default)]
    pub is_optional: Prop<bool>,
    #[prop(default)]
    pub is_required: Prop<bool>,
    pub on_focus: Prop<Option<CheckboxFocusHandler>>,
    pub on_blur: Prop<Option<CheckboxFocusHandler>>,
    pub label_icon: Prop<Option<NodeContent>>,
    pub width: Prop<Option<DefiniteLength>>,
    pub label_tooltip: Prop<Option<SharedString>>,
    #[prop(default)]
    pub label_position: Prop<SwitchLabelPosition>,
    #[prop(default)]
    pub label_spacing: Prop<SwitchLabelSpacing>,
    pub status: Prop<Option<InputStatus>>,
    #[prop(default)]
    pub size: Prop<CheckboxInputSize>,
    /// Caller-supplied accessible label forwarded directly to the switch control.
    pub aria_label: Prop<Option<SharedString>>,
    /// Caller-supplied accessible description forwarded directly to the switch control.
    pub aria_describedby: Prop<Option<SharedString>>,
    /// Caller-supplied accessible labelling element id(s) for the switch control.
    pub aria_labelledby: Prop<Option<SharedString>>,
}

#[derive(Clone, Copy)]
pub(super) struct SwitchLayout {
    pub position: Prop<SwitchLabelPosition>,
    pub spacing: Prop<SwitchLabelSpacing>,
    pub tooltip: Prop<Option<SharedString>>,
    pub aria_label: Prop<Option<SharedString>>,
    #[allow(dead_code)]
    pub aria_describedby: Prop<Option<SharedString>>,
    #[allow(dead_code)]
    pub aria_labelledby: Prop<Option<SharedString>>,
}

pub struct SwitchApi {
    input: ElementRef,
    checked: Memo<CheckboxValue>,
}
#[methods]
impl SwitchApi {
    pub fn focus(&self) {
        self.input.focus();
    }
    pub fn blur(&self) {
        self.input.blur();
    }
    pub fn get_value(&self) -> bool {
        self.checked.get_untracked() == CheckboxValue::Checked
    }
}

/// A controlled on/off field. Its change callbacks share the checkbox input event contract.
#[component(methods = SwitchApi)]
pub fn Switch(props: SwitchProps, cx: Scope<NoEvent>) -> impl IntoElement {
    super::typeahead_menu::warn_if_outside_custom_listbox();
    let layout = SwitchLayout {
        position: props.label_position,
        spacing: props.label_spacing,
        tooltip: props.label_tooltip,
        aria_label: props.aria_label,
        aria_describedby: props.aria_describedby,
        aria_labelledby: props.aria_labelledby,
    };
    let field = CheckboxInputProps {
        label: props.label,
        value: Prop::bind(move || props.value.get().into()),
        is_label_hidden: props.is_label_hidden,
        description: props.description,
        on_change: props.on_change,
        change_action: props.change_action,
        is_loading: props.is_loading,
        is_disabled: props.is_disabled,
        html_name: props.html_name,
        disabled_message: props.disabled_message,
        is_read_only: Prop::default(),
        is_optional: props.is_optional,
        is_required: props.is_required,
        width: props.width,
        size: props.size,
        on_focus: props.on_focus,
        on_blur: props.on_blur,
        label_icon: props.label_icon,
        status: props.status,
    };
    render_binary_input(field, cx, Some(layout), None, move |input, checked| {
        cx.methods(SwitchApi { input, checked })
    })
}

#[derive(Clone, Copy, PartialEq)]
struct Drag {
    origin: f32,
    pointer: u32,
    started_on: bool,
    visual_on: bool,
    armed: bool,
    flipped: bool,
    translation: f32,
}

impl Drag {
    fn step(&mut self, travel: f32, threshold: f32) {
        self.translation = travel;
        let toward = if self.started_on { -travel } else { travel };
        if self.visual_on != self.started_on {
            if toward < 0. {
                self.visual_on = self.started_on;
                self.armed = false;
            }
        } else if toward >= threshold && self.armed {
            self.visual_on = !self.started_on;
            self.flipped = true;
            self.armed = false;
        } else {
            self.armed = toward >= threshold;
        }
    }
}
pub(super) fn track(
    size: Prop<CheckboxInputSize>,
    disabled: Prop<bool>,
    checked: impl Fn() -> bool + Copy + 'static,
    busy: impl Fn() -> bool + Copy + 'static,
    hovered: impl Fn() -> bool + Copy + 'static,
    pressed: impl Fn() -> bool + Copy + 'static,
    focused: Signal<bool>,
    commit: impl Fn() + Copy + 'static,
) -> View {
    let small = move || size.get() == CheckboxInputSize::Sm;
    use super::interaction::{self, FocusRingTone};
    use nsh_core::{
        PanActivation, TouchEvent, TouchPhase,
        element::{PanEvent, layout_rtl},
    };
    let gesture = signal(None::<Drag>);
    let panning = signal(false);
    let enabled = move || !disabled.get() && !busy();
    let origin_on = move || {
        if panning.get() {
            gesture.get().map_or_else(checked, |g| g.started_on)
        } else {
            checked()
        }
    };
    let shown_on = move || {
        if panning.get() {
            gesture.get().map_or_else(checked, |g| g.visual_on)
        } else {
            checked()
        }
    };
    let direction = || if layout_rtl() { -1. } else { 1. };
    let geometry = move |on| match (small(), on) {
        (true, false) => (32., 14., 3.),
        (true, true) => (32., 16., 2.),
        (false, false) => (40., 16., 4.),
        (false, true) => (40., 20., 2.),
    };
    view()
        .pan_activation(
            PanActivation::default()
                .active_offset_x(px(10.))
                .fail_offset_y(px(10.)),
        )
        .pan_enabled(enabled)
        .on_touch(move |event: &TouchEvent| match event.phase {
            TouchPhase::Start if !panning.get_untracked() && enabled() => {
                if let Some(point) = event.points.iter().find(|p| p.changed) {
                    let on = checked();
                    gesture.set(Some(Drag {
                        origin: point.page.x.0,
                        pointer: point.id,
                        started_on: on,
                        visual_on: on,
                        armed: false,
                        flipped: false,
                        translation: 0.,
                    }));
                }
            }
            TouchPhase::Move => {
                if let Some(mut drag) = gesture.get_untracked()
                    && let Some(point) = event
                        .points
                        .iter()
                        .find(|p| p.changed && p.id == drag.pointer)
                {
                    let (width, thumb, _) = geometry(drag.started_on);
                    drag.step((point.page.x.0 - drag.origin) * direction(), width - thumb);
                    gesture.set(Some(drag));
                }
            }
            TouchPhase::Cancel => {
                gesture.set(None);
                panning.set(false);
            }
            _ => {}
        })
        .on_pan_start(move |_: &PanEvent| panning.set(true))
        .on_pan_end(move |event: &PanEvent| {
            let current = gesture.get_untracked();
            gesture.set(None);
            panning.set(false);
            if event.cancelled || !enabled() {
                return;
            }
            if let Some(drag) = current {
                let desired = if drag.flipped {
                    drag.visual_on
                } else {
                    !checked()
                };
                if desired != checked() {
                    commit();
                }
            }
        })
        .flex_row()
        .items_center()
        .justify_start()
        .flex_shrink_0()
        .rounded_full()
        .w(move || px(if small() { 32. } else { 40. }))
        .h(move || px(if small() { 20. } else { 24. }))
        .style_with(|s| theme::transition_colors(s, theme::MotionSpec::FAST))
        .bg(move || {
            let base = if shown_on() {
                theme::accent()
            } else {
                theme::border()
            };
            if disabled.get() {
                base
            } else if pressed() {
                theme::button_pressed(base)
            } else if hovered() {
                theme::button_overlay(
                    base,
                    "astryx-switch-hover",
                    if shown_on() { 0.15 } else { 0.05 },
                )
            } else {
                base
            }
        })
        .opacity(move || if disabled.get() { 0.5_f32 } else { 1. })
        .project_focused(focused)
        .focus_visible(|s| interaction::focus_ring_style(s, FocusRingTone::Accent))
        .accessibility_elements_hidden(true)
        .child(
            view()
                .items_center()
                .justify_center()
                .flex_shrink_0()
                .rounded_full()
                .style_with(move |s| {
                    if panning.get() {
                        s.transition_none()
                    } else {
                        theme::transition_surface(s, theme::MotionSpec::FAST)
                    }
                })
                .bg(move || {
                    let base = theme::surface();
                    if !disabled.get() && pressed() {
                        theme::button_pressed(base)
                    } else {
                        base
                    }
                })
                .translate_x(move || {
                    let on = origin_on();
                    let (width, thumb, inset) = geometry(on);
                    let rest = if on { width - thumb - inset } else { inset };
                    let drag_offset = gesture.get().filter(|_| panning.get()).map_or(0., |g| {
                        let (gw, gt, gi) = geometry(g.started_on);
                        let travel = gw - gt - 2. * gi;
                        if g.started_on {
                            g.translation.clamp(-travel, 0.)
                        } else {
                            g.translation.clamp(0., travel)
                        }
                    });
                    DefiniteLength::from(px(direction() * (rest + drag_offset)))
                })
                .size(move || {
                    px(match (small(), origin_on()) {
                        (true, false) => 14.,
                        (true, true) | (false, false) => 16.,
                        (false, true) => 20.,
                    })
                })
                .child(when(busy, || {
                    super::button::spinner_sized(px(10.), theme::foreground)
                })),
        )
}
