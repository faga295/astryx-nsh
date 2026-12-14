//! Timed previews share a visibility owner and one cancellable delay per trigger.
use super::chat::slot;
use crate::{LayerPlacement, NodeContent, theme};
use nsh_core::{
    MouseEvent,
    element::{JsHost, JsIn, JsOwned, NodeRef, PropError, TsTypes, idiom, layout_rtl, set_timeout},
    overlay::OverlayAnchor,
    platform::Idiom,
    prelude::*,
};
use std::time::Duration;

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
    let focus_on_anchor = signal(false);
    let focus_on_panel = signal(false);
    let over_anchor = signal(false);
    let over_panel = signal(false);
    let own = signal(p.default_open.get_untracked());
    let shown = computed(move || p.enabled.get() && p.open.get().unwrap_or_else(|| own.get()));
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
    let touch = matches!(idiom(), Idiom::Phone | Idiom::Pad);
    let trigger = view()
        .element_ref(&anchor)
        .style_with(move |s| {
            if label.is_none() && !outer_surface && !outer_icon.is_some_and(|flag| flag.get()) {
                s.text_color(theme::ambient_foreground())
            } else {
                s
            }
        })
        .style_when(
            move || matches!(p.indication.get(), HoverIndication::Enabled(true)),
            |s| s.underline(),
        )
        .accessibility_described_by(move || shown.get().then_some(panel))
        .on_mouse_enter(move |_: &MouseEvent| {
            if !touch {
                over_anchor.set(true);
                request(true, p.show_delay.get_untracked());
            }
        })
        .on_mouse_leave(move |_: &MouseEvent| {
            over_anchor.set(false);
            request(false, p.hide_delay.get_untracked());
        })
        .child(slot(p.children, cx.__host(), "children"));
    let trigger = if touch {
        trigger.focusable(false).on_press(move || {
            if p.touch.get_untracked() != LayerTouchTrigger::None {
                cancel();
                change(!shown.get_untracked());
            }
        })
    } else {
        trigger
    };
    view()
        .app_class(Some("w-fit h-fit".into()))
        .max_w(relative(1.))
        .child(trigger)
        .child(when(
        move || shown.get(),
        move || {
            cleanup(move || {
                over_panel.try_set(false);
                focus_on_panel.try_set(false);
            });
            let layer = nsh_core::prelude::overlay()
                .anchor_to(move || {
                    external
                        .and_then(|a| a.get())
                        .map(|a| OverlayAnchor::Node(a.0))
                        .or_else(|| anchor.node().map(OverlayAnchor::Content))
                        .unwrap_or(OverlayAnchor::None)
                })
                .placement(move || p.placement.get().physical(layout_rtl()))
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
            let host = cx.__host();
            let make_content = move || {
                view()
                    .element_ref(&panel)
                    .rounded(px(8.))
                    .max_w(px(360.))
                    .on_mouse_enter(move |_: &MouseEvent| {
                        over_panel.set(true);
                        cancel();
                    })
                    .on_mouse_leave(move |_: &MouseEvent| {
                        over_panel.set(false);
                        request(false, p.hide_delay.get_untracked());
                    })
                    .child(dynamic(move || p.content.get().render(host, "content")))
            };
            let content = if let Some(name) = label {
                super::table::layer_content(move || {
                    make_content()
                        .role(AccessibilityRole::Dialog)
                        .optional_label(name)
                        .p(px(12.))
                        .bg(theme::surface)
                        .text_color(theme::ambient_foreground)
                        .border_1()
                        .border_color(theme::border)
                })
            } else {
                super::table::layer_content(move || {
                    theme::inverse_surface_scope(move || {
                        make_content()
                            .px(px(8.))
                            .py(px(4.))
                            .bg(theme::inverse_surface)
                            .text_color(theme::surface)
                    })
                })
            };
            layer.child(content)
        },
    ))
}
