use super::field::local;
use crate::{ContentRenderer, NodeContent, theme};
use nsh_core::{
    element::{Arg, Class, Instance, JsHost, JsIn, JsOwned, PropError, Ret, TsTypes},
    prelude::*,
    time::{self, Instant},
};
use std::time::Duration;

#[derive(Clone, Copy, Debug, Default, PartialEq, PropEnum)]
pub enum ToastType {
    #[default]
    Info,
    Error,
}
#[derive(Clone, Copy, Debug, PartialEq, PropEnum)]
pub enum ToastDismissReason {
    Auto,
    Manual,
}
#[class(interface)]
pub struct ToastContent {
    pub body: NodeContent,
    pub end: Option<NodeContent>,
    pub kind: ToastType,
    pub auto: bool,
    pub duration: u32,
    pub close: tokio::sync::mpsc::UnboundedSender<()>,
}
#[class]
impl ToastContent {
    #[getter]
    pub fn body(&self) -> NodeContent {
        self.body.clone()
    }
    #[getter]
    pub fn end_content(&self) -> Option<NodeContent> {
        self.end.clone()
    }
    #[getter]
    pub fn r#type(&self) -> ToastType {
        self.kind
    }
    #[getter]
    pub fn is_auto_hide(&self) -> bool {
        self.auto
    }
    #[getter]
    pub fn auto_hide_duration(&self) -> u32 {
        self.duration
    }
    pub fn dismiss(&self) {
        let _ = self.close.send(());
    }
}
#[derive(Clone)]
pub struct ToastContentRenderProps(Instance<ToastContent>);
impl PartialEq for ToastContentRenderProps {
    fn eq(&self, other: &Self) -> bool {
        self.0.ptr_eq(&other.0)
    }
}
impl ToastContentRenderProps {
    pub fn body(&self) -> NodeContent {
        self.0.with(ToastContent::body)
    }
    pub fn dismiss(&self) {
        self.0.with(ToastContent::dismiss);
    }
}
impl JsValue for ToastContentRenderProps {
    fn ts_type(t: &mut TsTypes) -> String {
        t.class(ToastContent::DEF)
    }
    fn from_js(v: JsIn<'_>) -> Result<Self, PropError> {
        <Instance<ToastContent> as Arg>::from_js(v).map(Self)
    }
    fn to_js<'a>(&self, h: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        self.0.clone().into_js(h)
    }
}

#[derive(Clone, Debug, PartialEq, Props)]
pub struct ToastProps {
    #[prop(rename = "type")]
    pub kind: Prop<ToastType>,
    pub body: Prop<NodeContent>,
    pub end_content: Prop<Option<NodeContent>>,
    pub is_auto_hide: Prop<bool>,
    pub auto_hide_duration: Prop<u32>,
    #[prop(default)]
    pub is_exiting: Prop<bool>,
    pub render_content: Prop<Option<ContentRenderer<ToastContentRenderProps>>>,
    pub gesture_direction: Prop<i32>,
    pub timer_key: Prop<Option<SharedString>>,
    #[prop(default)]
    pub has_entry_started: Prop<bool>,
}
#[derive(Clone, Debug, PartialEq, Event)]
pub enum ToastEvent {
    #[args(event)]
    Dismiss(ToastDismissReason),
}
/// A transient notification whose owner removes it after a dismissal request.
#[component]
pub fn Toast(props: ToastProps, cx: Scope<ToastEvent>) -> impl IntoElement {
    let anchor = element_ref();
    let hover = signal(false);
    let focus = signal(false);
    let dragging = signal(false);
    let done = signal(false);
    let remaining = stored(Duration::ZERO);
    let running = stored(None::<Instant>);
    let generation = signal(0u64);
    let dismiss = move |reason| {
        if !done.get_untracked() && !props.is_exiting.get_untracked() {
            done.set(true);
            cx.emit(ToastEvent::Dismiss(reason));
        }
    };
    effect(move || {
        props.timer_key.get();
        remaining.replace(Duration::from_millis(u64::from(
            props.auto_hide_duration.get(),
        )));
        running.replace(None);
        done.set(false);
        generation.update(|v| *v += 1);
    });
    anchor.on_focus_in(move || focus.set(true));
    anchor.on_focus_out(move || focus.set(false));
    effect(move || {
        generation.get();
        let paused = hover.get() || focus.get() || dragging.get();
        if let Some(start) = running.replace(None) {
            let left = remaining
                .get()
                .saturating_sub(time::now().saturating_duration_since(start));
            remaining.replace(if paused {
                left.max(Duration::from_secs(1))
            } else {
                left
            });
        }
        if props.is_auto_hide.get() && !done.get() && !props.is_exiting.get() && !paused {
            running.replace(Some(time::now()));
            drop(nsh_core::element::set_timeout(remaining.get(), move || {
                dismiss(ToastDismissReason::Auto)
            }));
        }
    });
    let (send, mut receive) = tokio::sync::mpsc::unbounded_channel();
    spawn(async move {
        while receive.recv().await.is_some() {
            dismiss(ToastDismissReason::Manual);
        }
    });
    let height = signal(0_f32);
    let fg_memo = computed(move || {
        if props.kind.get() == ToastType::Error {
            theme::on_danger()
        } else {
            theme::surface()
        }
    });
    let bg_color = move || {
        if props.kind.get() == ToastType::Error {
            theme::danger()
        } else {
            theme::adaptive("astryx-text", AdaptiveColor::rgb(0x000000, 0xffffff))
        }
    };
    provide_context(theme::ForegroundOverride(Some(fg_memo)));
    let mounted = signal(0u64);
    let generation = std::rc::Rc::new(std::cell::Cell::new(0u64));
    let root = view()
        .element_ref(&anchor)
        .self_start()
        .min_w(px(240.))
        .max_w(move || px((window().width.0 - 32.).clamp(200., 360.)))
        .flex_row()
        .items_center()
        .gap(px(10.))
        .p(px(12.))
        .rounded(px(10.))
        .shadow_lg()
        .bg(bg_color)
        .text_color(move || {
            let color = fg_memo.get();
            if mounted.get() > 0 {
                color
            } else {
                AdaptiveColor::new(color.light.opacity(0.996), color.dark.opacity(0.996))
            }
        })
        .accessibility_live_region(move || {
            if props.kind.get() == ToastType::Error {
                nsh_core::LiveRegion::Assertive
            } else {
                nsh_core::LiveRegion::Polite
            }
        })
        .on_mouse_enter(move |_: &MouseEvent| hover.set(true))
        .on_mouse_leave(move |_: &MouseEvent| hover.set(false))
        .on_layout(move |b: &Bounds<Points>| height.set(b.size.height.0))
        .on_pan_start(move |_: &nsh_core::element::PanEvent| dragging.set(true))
        .on_pan_end(move |p: &nsh_core::element::PanEvent| {
            dragging.set(false);
            let direction = if props.gesture_direction.get() < 0 {
                -1.
            } else {
                1.
            };
            let dy = p.translation.y.0 * direction;
            if !p.cancelled
                && dy > 8.
                && dy > p.translation.x.0.abs()
                && (dy >= (0.4 * height.get()).max(48.) || p.velocity_y * direction > 1200.)
            {
                dismiss(ToastDismissReason::Manual);
            }
        });
    root.child(dynamic(move || {
        let body = props.body.get();
        let end = props.end_content.get();
        theme::bind_node_foreground_override(&body, fg_memo);
        if let Some(ref end_node) = end {
            theme::bind_node_foreground_override(end_node, fg_memo);
        }
        let current = generation.get().wrapping_add(1);
        generation.set(current);
        if mounted.get_untracked() != 0 {
            mounted.set(0);
        }
        if let Some(render) = props.render_content.get() {
            let value = ToastContentRenderProps(Instance::new(ToastContent {
                body,
                end,
                kind: props.kind.get(),
                auto: props.is_auto_hide.get(),
                duration: props.auto_hide_duration.get(),
                close: send.clone(),
            }));
            return view()
                .flex_1()
                .on_layout(move |_: &Bounds<Points>| {
                    if mounted.get_untracked() != current {
                        mounted.set(current);
                    }
                })
                .child(render.render_value(cx.__host(), "renderContent".into(), value))
                .into_element();
        }
        view()
            .flex_row()
            .items_center()
            .gap(px(8.))
            .flex_1()
            .on_layout(move |_: &Bounds<Points>| {
                if mounted.get_untracked() != current {
                    mounted.set(current);
                }
            })
            .child(view().flex_1().child(body.render(cx.__host(), "body")))
            .child(end.map(|node| node.render(cx.__host(), "endContent")))
            .child(
                view()
                    .role(AccessibilityRole::Button)
                    .focusable(true)
                    .label(move || local("Dismiss", "关闭"))
                    .on_press(move || dismiss(ToastDismissReason::Manual))
                    .child(crate::icon("close").size(crate::IconSize::Sm)),
            )
            .into_element()
    }))
}
