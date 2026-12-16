//! Timed previews share a visibility owner and one cancellable delay per trigger.
use super::{
    button::ButtonElevation,
    chat::slot,
    field::effective_rtl,
    interaction::{self, FocusRingTone},
};
use crate::{LayerPlacement, NodeContent, theme};
use nsh_core::{
    LineHeight, MouseEvent,
    element::{JsHost, JsIn, JsOwned, NodeRef, PropError, TsTypes, idiom, set_timeout},
    overlay::OverlayAnchor,
    platform::Idiom,
    prelude::*,
};
use std::time::Duration;

/// Grace period (ms) before hiding a tooltip on pointer leave when default
/// `hideDelay` is 0, so the pointer can cross the gap onto the tooltip surface
/// (WCAG 1.4.13 hoverable).
const HOVER_BRIDGE_DELAY_MS: f64 = 100.0;

#[derive(Clone, Copy, Default, Debug, PartialEq, PropEnum)]
pub enum LayerFocusTrigger {
    #[default]
    Auto,
    Always,
    Never,
}
#[derive(Clone, Copy, Default, Debug, PartialEq, PropEnum)]
pub enum LayerTouchTrigger {
    #[default]
    Auto,
    Tap,
    None,
}
#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub enum HoverIndication {
    #[default]
    Auto,
    Enabled(bool),
}
impl JsValue for HoverIndication {
    fn ts_type(_: &mut TsTypes) -> String {
        "'auto' | boolean".into()
    }
    fn from_js(v: JsIn<'_>) -> Result<Self, PropError> {
        if v.as_string().as_deref() == Some("auto") {
            Ok(Self::Auto)
        } else {
            bool::from_js(v).map(Self::Enabled)
        }
    }
    fn to_js<'a>(&self, h: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        match self {
            Self::Auto => SharedString::new_static("auto").to_js(h),
            Self::Enabled(v) => v.to_js(h),
        }
    }
}

macro_rules! layer_props {
    ($name:ident, $delay:literal, $hide:literal, $($extra:tt)*) => {
        #[derive(Debug,Clone,PartialEq,Props)]
        pub struct $name {
            pub children: Prop<Option<NodeContent>>,
            pub content: Prop<NodeContent>,
            #[prop(default = LayerPlacement::Above)] pub placement: Prop<LayerPlacement>,
            #[prop(default = Align::Center)] pub alignment: Prop<Align>,
            #[prop(default = $delay)] pub delay: Prop<f64>,
            #[prop(default = $hide)] pub hide_delay: Prop<f64>,
            #[prop(default)] pub focus_trigger: Prop<LayerFocusTrigger>,
            #[prop(default)] pub touch_trigger: Prop<LayerTouchTrigger>,
            #[prop(default = true)] pub is_enabled: Prop<bool>,
            pub is_open: Prop<Option<bool>>,
            #[prop(default)] pub is_default_open: Prop<bool>,
            #[prop(default)] pub has_hover_indication: Prop<HoverIndication>,
            $($extra)*
        }
        impl $name {
            fn preview(&self)->Preview { Preview {
                children:self.children,content:self.content,placement:self.placement,align:self.alignment,
                show_delay:self.delay,hide_delay:self.hide_delay,focus:self.focus_trigger,touch:self.touch_trigger,
                enabled:self.is_enabled,open:self.is_open,default_open:self.is_default_open, indication:self.has_hover_indication,
            } }
        }
    };
}
layer_props!(TooltipProps, 200., 0., pub anchor_ref: Prop<Option<NodeRef>>,);
layer_props!(HoverCardProps, 300., 200., pub label: Prop<Option<SharedString>>,);

#[derive(Debug, Clone, PartialEq, Event)]
pub enum PreviewEvent {
    #[args(event)]
    OpenChange(bool),
}
#[derive(Clone, Copy)]
struct Preview {
    children: Prop<Option<NodeContent>>,
    content: Prop<NodeContent>,
    placement: Prop<LayerPlacement>,
    align: Prop<Align>,
    show_delay: Prop<f64>,
    hide_delay: Prop<f64>,
    focus: Prop<LayerFocusTrigger>,
    touch: Prop<LayerTouchTrigger>,
    enabled: Prop<bool>,
    open: Prop<Option<bool>>,
    default_open: Prop<bool>,
    indication: Prop<HoverIndication>,
}

#[component]
pub fn Tooltip(props: TooltipProps, cx: Scope<PreviewEvent>) -> impl IntoElement {
    render_preview(props.preview(), Some(props.anchor_ref), None, cx)
}
#[component]
pub fn HoverCard(props: HoverCardProps, cx: Scope<PreviewEvent>) -> impl IntoElement {
    render_preview(props.preview(), None, Some(props.label), cx)
}

fn render_preview(
    p: Preview,
    external: Option<Prop<Option<NodeRef>>>,
    label: Option<Prop<Option<SharedString>>>,
    cx: Scope<PreviewEvent>,
) -> impl IntoElement {
    let anchor = element_ref();
    let panel = element_ref();
    let hidden_desc = element_ref();
    let focus_on_anchor = signal(false);
    let focus_on_panel = signal(false);
    let over_anchor = signal(false);
    let over_panel = signal(false);
    let own = signal(p.default_open.get_untracked());
    let shown = computed(move || p.enabled.get() && p.open.get().unwrap_or_else(|| own.get()));
    let presence = theme::LayerPresence::new(
        move || shown.get(),
        theme::DURATION_EXIT,
        false,
    );
    let change = move |value| {
        if shown.get_untracked() == value || !p.enabled.get_untracked() {
            return;
        }
        if p.open.get_untracked().is_none() {
            own.set(value);
        }
        cx.emit(PreviewEvent::OpenChange(value));
    };
    let task = stored(None::<Spawned<()>>);
    let cancel = move || {
        if let Some(timer) = task.replace(None) {
            timer.cancel();
        }
    };
    effect(move || {
        if !p.enabled.get() {
            cancel();
            over_anchor.set(false);
            over_panel.set(false);
            focus_on_anchor.set(false);
            focus_on_panel.set(false);
            if p.open.get_untracked().is_none() && own.get_untracked() {
                own.set(false);
                cx.emit(PreviewEvent::OpenChange(false));
            }
        }
    });
    let request = move |value: bool, delay: f64| {
        cancel();
        if !delay.is_finite() || !p.enabled.get_untracked() {
            return;
        }
        let apply = move || {
            if value
                || !(over_anchor.get_untracked()
                    || over_panel.get_untracked()
                    || focus_on_anchor.get_untracked()
                    || focus_on_panel.get_untracked())
            {
                change(value);
            }
        };
        if delay <= 0. {
            apply();
        } else {
            task.replace(Some(set_timeout(
                Duration::from_secs_f64(delay.min(f64::from(i32::MAX)) / 1000.),
                apply,
            )));
        }
    };
    anchor.on_focus_in(move || {
        if p.focus.get_untracked() != LayerFocusTrigger::Never {
            focus_on_anchor.set(true);
            request(true, 0.);
        }
    });
    anchor.on_focus_out(move || {
        focus_on_anchor.set(false);
        request(false, p.hide_delay.get_untracked());
    });
    panel.on_focus_in(move || {
        focus_on_panel.set(true);
        cancel();
    });
    panel.on_focus_out(move || {
        focus_on_panel.set(false);
        request(false, p.hide_delay.get_untracked());
    });
    let outer_surface = theme::inherits_surface_foreground();
    let outer_icon = theme::icon_foreground_inheritance();
    if label.is_none() {
        theme::enable_surface_foreground_inheritance();
    }
    let is_tooltip = label.is_none();
    let is_text_only = computed(move || {
        p.children
            .get()
            .is_some_and(|c| super::text::scalar_text(&c).is_some())
    });
    let show_hover_indication = move || match p.indication.get() {
        HoverIndication::Enabled(enabled) => enabled,
        HoverIndication::Auto => is_text_only.get(),
    };
    let pointer_leave_delay = move || {
        let configured = p.hide_delay.get_untracked();
        if is_tooltip && configured <= 0.0 {
            HOVER_BRIDGE_DELAY_MS
        } else {
            configured
        }
    };
    let touch = matches!(idiom(), Idiom::Phone | Idiom::Pad);
    let is_named_dialog = computed(move || {
        label
            .and_then(|l| l.get())
            .is_some_and(|s| !s.trim().is_empty())
    });
    let host = cx.__host();
    let trigger = view()
        .element_ref(&anchor)
        .pointer_events(move || {
            if is_text_only.get() {
                PointerEvents::Auto
            } else {
                PointerEvents::BoxNone
            }
        })
        .focusable(move || is_text_only.get())
        .focus_visible(|s| interaction::focus_ring_style(s, FocusRingTone::Accent))
        .style_with(move |s| {
            let s = if label.is_none()
                && !outer_surface
                && !outer_icon.is_some_and(|flag| flag.get())
            {
                s.text_color(theme::ambient_foreground())
            } else {
                s
            };
            if show_hover_indication() {
                s.underline()
                    .text_decoration_dashed()
                    .text_decoration_color(theme::adaptive(
                        "astryx-border-emphasized",
                        AdaptiveColor::rgb(0xd4d4d4, 0x525252),
                    ))
                    .underline_offset(px(2.))
            } else {
                s
            }
        })
        .accessibility_controls(move || (shown.get() && is_named_dialog.get()).then_some(panel))
        .accessibility_described_by(move || {
            if is_named_dialog.get() {
                None
            } else if presence.rendered.get() {
                Some(panel)
            } else {
                Some(hidden_desc)
            }
        })
        .on_mouse_enter(move |_: &MouseEvent| {
            if !touch {
                over_anchor.set(true);
                request(true, p.show_delay.get_untracked());
            }
        })
        .on_mouse_leave(move |_: &MouseEvent| {
            over_anchor.set(false);
            request(false, pointer_leave_delay());
        })
        .child(slot(p.children, cx.__host(), "children"));
    let trigger = if touch {
        interaction::non_button_pointer_activate(trigger, || false, move |_: &PressEvent| {
            if p.touch.get_untracked() != LayerTouchTrigger::None {
                cancel();
                change(!shown.get_untracked());
            }
        })
    } else {
        trigger
    };
    trigger.child(when(
        move || !presence.rendered.get() && !is_named_dialog.get(),
        move || {
            view()
                .element_ref(&hidden_desc)
                .hidden()
                .accessibility_elements_hidden(true)
                .child(dynamic(move || {
                    p.content.get().render(host, "hidden-description")
                }))
        },
    ))
    .child(when(
        move || presence.rendered.get(),
        move || {
            cleanup(move || {
                over_panel.try_set(false);
                focus_on_panel.try_set(false);
            });
            let closing = move || presence.rendered.get() && !shown.get();
            let layer = nsh_core::prelude::overlay()
                .closing(closing)
                .anchor_to(move || {
                    external
                        .and_then(|a| a.get())
                        .map(|a| OverlayAnchor::Node(a.0))
                        .or_else(|| anchor.node().map(OverlayAnchor::Content))
                        .unwrap_or(OverlayAnchor::None)
                })
                .placement(move || p.placement.get().physical(effective_rtl()))
                .align(p.align)
                .offset(px(6.))
                .on_press_outside(move |_: &Point<Points>| {
                    cancel();
                    change(false);
                })
                .on_cancel(move || {
                    cancel();
                    change(false);
                });
            let make_content = move || {
                view()
                    .element_ref(&panel)
                    .pointer_events(move || {
                        if shown.get() {
                            PointerEvents::Auto
                        } else {
                            PointerEvents::None
                        }
                    })
                    .rounded(theme::radius_container)
                    .style_with(move |s| {
                        let rtl = effective_rtl();
                        if reduce_motion() {
                            if is_desktop() {
                                s.transition_none().opacity(1.0)
                            } else {
                                theme::transition_opacity(s, theme::MotionSpec::REDUCED_FADE)
                                    .opacity(if presence.entered.get() { 1.0 } else { 0.0 })
                            }
                        } else {
                            theme::layer_enter_style(
                                s,
                                presence.entered.get(),
                                p.placement.get().motion(rtl),
                                rtl,
                            )
                        }
                    })
                    .on_mouse_enter(move |_: &MouseEvent| {
                        over_panel.set(true);
                        cancel();
                    })
                    .on_mouse_leave(move |_: &MouseEvent| {
                        over_panel.set(false);
                        request(false, pointer_leave_delay());
                    })
                    .child(dynamic(move || p.content.get().render(host, "content")))
            };
            let content = if let Some(name) = label {
                super::table::layer_content(move || {
                    make_content()
                        .role(move || {
                            if name.get().is_some_and(|s| !s.trim().is_empty()) {
                                AccessibilityRole::Dialog
                            } else {
                                AccessibilityRole::Group
                            }
                        })
                        .optional_label(name)
                        .p(px(12.))
                        .bg(theme::surface)
                        .text_color(theme::portal_foreground)
                        .style_with(|s| ButtonElevation::Med.style(s))
                })
            } else {
                super::table::layer_content(move || {
                    theme::inverse_surface_scope(move || {
                        make_content()
                            .max_w(px(300.))
                            .px(px(8.))
                            .py(px(4.))
                            .text_size(px(14.))
                            .line_height(LineHeight::Points(px(20.)))
                            .bg(theme::inverse_surface)
                            .text_color(theme::surface)
                    })
                })
            };
            layer.child(content)
        },
    ))
}
