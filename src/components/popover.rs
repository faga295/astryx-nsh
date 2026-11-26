use crate::theme;
use nsh_core::prelude::*;

/// Properties shared by the Rust and TSX Popover.
#[derive(Debug, Clone, PartialEq, Props)]
pub struct PopoverProps {
    /// The single button that toggles and anchors the panel.
    pub trigger: Prop<Option<Slot>>,
    /// Accessible dialog name. Omit when the content supplies its own popup role.
    pub label: Prop<Option<SharedString>>,
    /// Controlled visibility. Omit to let the component manage its own state.
    pub open: Prop<Option<bool>>,
    /// Initial visibility for an uncontrolled popover.
    #[prop(default)]
    pub default_open: Prop<bool>,
    /// Preferred side of the trigger. The host can flip it to fit.
    #[prop(default)]
    pub placement: Prop<Placement>,
    /// Alignment along the trigger. Defaults to start.
    #[prop(default = Align::Start)]
    pub align: Prop<Align>,
    /// Preferred panel width in points. The host fits it to the available space.
    #[prop(default = px(240.0))]
    pub width: Prop<Points>,
    /// Move focus to the named panel on open. Neutral content owns its focus.
    #[prop(default = true)]
    pub auto_focus: Prop<bool>,
    /// Allow Escape or the platform Back action to dismiss the panel.
    #[prop(default = true)]
    pub close_on_escape: Prop<bool>,
    /// Allow a press outside the trigger and panel to dismiss it.
    #[prop(default = true)]
    pub close_on_press_outside: Prop<bool>,
    /// Content created on each opening.
    #[prop(lazy)]
    pub children: Prop<Children>,
}

/// Visibility requests and lifecycle notifications for a Popover.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PopoverEvent {
    /// The trigger, an outside press, or a platform cancel requested a change.
    #[args(open, reason)]
    OpenChange(bool, PopoverReason),
    /// The panel is mounted and its content can receive focus.
    Open,
    /// The panel has been removed.
    Close,
}

/// The interaction that requested a visibility change.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PropEnum)]
pub enum PopoverReason {
    /// The anchor button was activated.
    TriggerPress,
    /// A press landed outside the trigger and panel.
    PressOutside,
    /// Escape or the platform Back action was used.
    Cancel,
}

/// An Astryx Neutral panel anchored to a button.
#[component]
pub fn Popover(props: PopoverProps, cx: Scope<PopoverEvent>) -> impl IntoElement {
    let own_open = signal(props.default_open.get_untracked());
    let open = move || props.open.get().unwrap_or_else(|| own_open.get());
    let shown = move || open() && props.trigger.get().is_some();
    let request = move |next, reason| {
        cx.emit(PopoverEvent::OpenChange(next, reason));
        if props.open.get_untracked().is_none() {
            own_open.set(next);
        }
    };
    let anchor = element_ref();
    let panel = element_ref();
    let focus_inside = stored(false);
    panel.on_focus_in(move || {
        focus_inside.replace(true);
    });
    panel.on_focus_out(move || {
        focus_inside.replace(false);
    });

    let was_shown = stored(false);
    let generation = stored(0_u64);
    effect(move || {
        let is_shown = shown();
        match (was_shown.replace(is_shown), is_shown) {
            (false, true) => {
                anchor.focus_back_origin();
                let opening = generation.get();
                after_answer(move || {
                    if generation.get() != opening {
                        return;
                    }
                    if props.auto_focus.get_untracked() && props.label.get_untracked().is_some() {
                        panel.focus();
                    }
                    cx.emit(PopoverEvent::Open);
                });
            }
            (true, false) => {
                generation.replace(generation.get().wrapping_add(1));
                if focus_inside.get() {
                    anchor.focus_back(panel);
                }
                after_answer(move || cx.emit(PopoverEvent::Close));
            }
            _ => {}
        }
    });

    let desktop = is_desktop();
    view()
        .child(props.trigger.place(move |trigger| {
            trigger
                .element_ref(&anchor)
                .accessibility_controls(Some(panel))
                .accessibility_state(move || AccessibilityState {
                    expanded: Some(open()),
                    ..AccessibilityState::default()
                })
                .on_press(move || request(!untracked(open), PopoverReason::TriggerPress))
        }))
        .child(when(shown, move || {
            (!desktop).then(|| {
                overlay()
                    .inset_0()
                    .focusable(false)
                    .pointer_events(move || {
                        if props.close_on_press_outside.get() {
                            PointerEvents::Auto
                        } else {
                            PointerEvents::None
                        }
                    })
                    .on_press(move || request(false, PopoverReason::PressOutside))
            })
        }))
        .child(when(shown, move || {
            overlay()
                .anchor_content(&anchor)
                .placement(props.placement)
                .align(props.align)
                .offset(px(6.0))
                .margin(px(8.0))
                .on_press_outside(move |_: &Point<Points>| {
                    if desktop && props.close_on_press_outside.get_untracked() {
                        request(false, PopoverReason::PressOutside);
                    }
                })
                .on_cancel(move || {
                    if props.close_on_escape.get_untracked() {
                        request(false, PopoverReason::Cancel);
                    }
                })
                .element_ref(&panel)
                .role(move || {
                    if props.label.get().is_some() {
                        AccessibilityRole::Dialog
                    } else {
                        AccessibilityRole::None
                    }
                })
                .optional_label(props.label)
                .focusable(move || props.label.get().is_some())
                .focus_visible(|style| style.outline(px(2.0)).outline_color(theme::focus))
                .w(move || props.width.get())
                .max_w(relative(1.0))
                .max_h(relative(1.0))
                .rounded(px(12.0))
                .border(px(1.0))
                .border_color(theme::border)
                .bg(theme::surface)
                .text_color(theme::foreground)
                .shadow_lg()
                .child(
                    scroll()
                        .min_h(px(0.0))
                        .flex_shrink(1.0_f32)
                        .child(view().p(px(12.0)).gap(px(8.0)).child(props.children)),
                )
        }))
}
