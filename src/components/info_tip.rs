use super::{
    field::{effective_rtl, local},
    interaction::{self, FocusRingTone},
};
use crate::{IconSize, NodeContent, icon, theme};
use nsh_core::{
    AccessibilityState, LineHeight, MouseEvent,
    element::{idiom, set_timeout},
    overlay::OverlayAnchor,
    platform::Idiom,
    prelude::*,
};
use std::time::Duration;

const HOVER_SHOW_DELAY_MS: u64 = 200;
const HOVER_BRIDGE_DELAY_MS: u64 = 100;

#[derive(Debug, Clone, PartialEq, Props)]
pub struct InfoTipProps {
    /// Short, noninteractive help shown on hover, focus or activation.
    pub content: Prop<NodeContent>,
    /// Accessible name of the info button.
    pub label: Prop<Option<SharedString>>,
    #[prop(default = IconSize::Sm)]
    pub size: Prop<IconSize>,
}

#[component]
pub fn InfoTip(props: InfoTipProps, cx: Scope<NoEvent>) -> impl IntoElement {
    let outer_surface = theme::inherits_surface_foreground();
    let outer_icon = theme::icon_foreground_inheritance();
    theme::enable_surface_foreground_inheritance();
    let trigger_ref = element_ref();
    let tip = element_ref();
    let hidden_desc = element_ref();
    let shown = signal(false);
    let presence = theme::LayerPresence::new(
        move || shown.get(),
        theme::DURATION_EXIT,
        false,
    );
    let pinned = signal(false);
    let over_trigger = signal(false);
    let over_tip = signal(false);
    let focused = signal(false);
    let timer = stored(None::<Spawned<()>>);
    let cancel_timer = move || {
        if let Some(t) = timer.replace(None) {
            t.cancel();
        }
    };
    let schedule_hide = move || {
        cancel_timer();
        if pinned.get_untracked() {
            return;
        }
        timer.replace(Some(set_timeout(
            Duration::from_millis(HOVER_BRIDGE_DELAY_MS),
            move || {
                if !pinned.get_untracked()
                    && !over_trigger.get_untracked()
                    && !over_tip.get_untracked()
                    && !focused.get_untracked()
                {
                    shown.set(false);
                }
            },
        )));
    };
    let hide_all = move || {
        cancel_timer();
        shown.set(false);
        pinned.set(false);
    };
    let touch = matches!(idiom(), Idiom::Phone | Idiom::Pad);
    let host = cx.__host();

    view()
        .element_ref(&trigger_ref)
        .role(AccessibilityRole::Button)
        .focusable(true)
        .label(move || {
            props
                .label
                .get()
                .unwrap_or_else(|| local("More information", "更多信息").into())
        })
        .accessibility_state(move || AccessibilityState {
            expanded: Some(pinned.get()),
            ..Default::default()
        })
        .accessibility_controls(move || shown.get().then_some(tip))
        .accessibility_described_by(move || {
            if presence.rendered.get() {
                Some(tip)
            } else {
                Some(hidden_desc)
            }
        })
        .accessibility_description(move || {
            super::text::scalar_text(&props.content.get()).unwrap_or_default()
        })
        .items_center()
        .justify_center()
        .flex_shrink_0()
        .app_class("w-fit")
        .p(px(2.))
        .rounded_full()
        .cursor_pointer()
        .style_with(move |s| {
            let s = theme::transition_colors(s, theme::MotionSpec::FAST);
            if outer_surface || outer_icon.is_some_and(|flag| flag.get()) {
                s
            } else {
                s.text_color(theme::icon_secondary())
            }
        })
        .hover(move |s| {
            if outer_surface || outer_icon.is_some_and(|flag| flag.get()) {
                s
            } else {
                s.text_color(theme::ambient_foreground())
            }
        })
        .focus_visible(|s| interaction::focus_ring_style(s, FocusRingTone::Accent))
        .on_mouse_enter(move |_: &MouseEvent| {
            if !touch {
                over_trigger.set(true);
                cancel_timer();
                if !shown.get_untracked() {
                    timer.replace(Some(set_timeout(
                        Duration::from_millis(HOVER_SHOW_DELAY_MS),
                        move || {
                            if over_trigger.get_untracked() {
                                shown.set(true);
                            }
                        },
                    )));
                }
            }
        })
        .on_mouse_leave(move |_: &MouseEvent| {
            over_trigger.set(false);
            schedule_hide();
        })
        .on_focus(move || {
            focused.set(true);
            cancel_timer();
            shown.set(true);
        })
        .on_blur(move || {
            focused.set(false);
            cancel_timer();
            if !over_trigger.get_untracked() && !over_tip.get_untracked() {
                shown.set(false);
                pinned.set(false);
            }
        })
        .on_press(move || {
            cancel_timer();
            let next = !pinned.get_untracked();
            pinned.set(next);
            shown.set(next);
        })
        .child(icon("info").size(move || Some(props.size.get())))
        .child(when(
            move || !presence.rendered.get(),
            move || {
                view()
                    .element_ref(&hidden_desc)
                    .hidden()
                    .accessibility_elements_hidden(true)
                    .child(dynamic(move || props.content.get().render(host, "hidden-description")))
            },
        ))
        .child(when(
            move || presence.rendered.get(),
            move || {
                cleanup(move || {
                    over_tip.try_set(false);
                });
                // Uses the shared overlay dismissal stack (on_cancel / on_press_outside)
                // instead of a raw global Escape key listener, so pressing Escape closes
                // only this topmost InfoTip without dismissing an enclosing Dialog or Drawer.
                nsh_core::prelude::overlay()
                    .closing(move || presence.rendered.get() && !shown.get())
                    .anchor_to(move || {
                        trigger_ref
                            .node()
                            .map(OverlayAnchor::Content)
                            .unwrap_or(OverlayAnchor::None)
                    })
                    .placement(Placement::Top)
                    .align(Align::Center)
                    .offset(px(6.))
                    .on_press_outside(move |_: &Point<Points>| hide_all())
                    .on_cancel(hide_all)
                    .child(super::table::layer_content(move || {
                        theme::inverse_surface_scope(move || {
                            view()
                                .element_ref(&tip)
                                .pointer_events(move || {
                                    if shown.get() {
                                        PointerEvents::Auto
                                    } else {
                                        PointerEvents::None
                                    }
                                })
                                .rounded(theme::radius_container)
                                .max_w(px(300.))
                                .px(px(8.))
                                .py(px(4.))
                                .text_size(px(14.))
                                .line_height(LineHeight::Points(px(20.)))
                                .bg(theme::inverse_surface)
                                .text_color(theme::surface)
                                .style_with(move |s| {
                                    if reduce_motion() {
                                        if is_desktop() {
                                            s.transition_none().opacity(1.0)
                                        } else {
                                            theme::transition_opacity(
                                                s,
                                                theme::MotionSpec::REDUCED_FADE,
                                            )
                                            .opacity(if presence.entered.get() { 1.0 } else { 0.0 })
                                        }
                                    } else {
                                        theme::layer_enter_style(
                                            s,
                                            presence.entered.get(),
                                            theme::LayerMotionPlacement::Above,
                                            effective_rtl(),
                                        )
                                    }
                                })
                                .on_mouse_enter(move |_: &MouseEvent| {
                                    over_tip.set(true);
                                    cancel_timer();
                                })
                                .on_mouse_leave(move |_: &MouseEvent| {
                                    over_tip.set(false);
                                    schedule_hide();
                                })
                                .child(dynamic(move || props.content.get().render(host, "content")))
                        })
                    }))
            },
        ))
}
