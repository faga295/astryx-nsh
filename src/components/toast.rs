use super::{
    field::local,
    i18n::{I18nContext, TextDirection},
    layer::{LayerContextScope, LayerToastInset, LayerToastPosition},
};
use crate::{ContentRenderer, NodeContent, theme};
use nsh_core::{
    NodeId,
    element::{Arg, Class, Instance, JsHost, JsIn, JsOwned, PropError, Ret, TsTypes, layout_rtl},
    overlay::OverlayAnchor,
    prelude::*,
    time::{self, Instant},
};
use std::{rc::Rc, time::Duration};

pub type ToastPosition = LayerToastPosition;
pub type ToastInset = LayerToastInset;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
pub enum ToastCollisionBehavior {
    #[default]
    Overwrite,
    Ignore,
}

/// Imperative handle that manually dismisses a shown toast.
pub type ToastDismissFn = Rc<dyn Fn()>;

/// Configuration passed to [`ShowToast::show`].
#[derive(Clone)]
pub struct ToastOptions {
    pub body: NodeContent,
    pub kind: ToastType,
    pub is_auto_hide: Option<bool>,
    pub auto_hide_duration: u32,
    pub end_content: Option<NodeContent>,
    pub render_content: Option<ContentRenderer<ToastContentRenderProps>>,
    pub unique_id: Option<SharedString>,
    pub collision_behavior: ToastCollisionBehavior,
    pub on_hide: Option<Rc<dyn Fn(ToastDismissReason)>>,
}

impl ToastOptions {
    pub fn new(body: impl Into<NodeContent>) -> Self {
        Self {
            body: body.into(),
            kind: ToastType::Info,
            is_auto_hide: None,
            auto_hide_duration: 5000,
            end_content: None,
            render_content: None,
            unique_id: None,
            collision_behavior: ToastCollisionBehavior::Overwrite,
            on_hide: None,
        }
    }

    pub fn kind(mut self, kind: ToastType) -> Self {
        self.kind = kind;
        self
    }

    pub fn is_auto_hide(mut self, is_auto_hide: bool) -> Self {
        self.is_auto_hide = Some(is_auto_hide);
        self
    }

    pub fn auto_hide_duration(mut self, duration_ms: u32) -> Self {
        self.auto_hide_duration = duration_ms;
        self
    }

    pub fn end_content(mut self, end_content: impl Into<NodeContent>) -> Self {
        self.end_content = Some(end_content.into());
        self
    }

    pub fn render_content(mut self, renderer: ContentRenderer<ToastContentRenderProps>) -> Self {
        self.render_content = Some(renderer);
        self
    }

    pub fn unique_id(mut self, unique_id: impl Into<SharedString>) -> Self {
        self.unique_id = Some(unique_id.into());
        self
    }

    pub fn collision_behavior(mut self, behavior: ToastCollisionBehavior) -> Self {
        self.collision_behavior = behavior;
        self
    }

    pub fn on_hide(mut self, on_hide: impl Fn(ToastDismissReason) + 'static) -> Self {
        self.on_hide = Some(Rc::new(on_hide));
        self
    }

    pub fn resolved_auto_hide(&self) -> bool {
        self.is_auto_hide.unwrap_or(self.kind != ToastType::Error)
    }
}

#[derive(Clone)]
struct ToastEntry {
    id: u64,
    row_key: u64,
    revision: u64,
    options: ToastOptions,
}

impl PartialEq for ToastEntry {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id && self.row_key == other.row_key && self.revision == other.revision
    }
}

/// Imperative toast controller obtained from [`use_toast`] inside a [`ToastViewport`].
#[derive(Clone, Copy)]
pub struct ShowToast {
    entries: Signal<Vec<ToastEntry>>,
    next_id: Stored<u64>,
}

#[derive(Clone, Copy)]
struct InsideToastViewport {
    render_host: NodeId,
}

impl ShowToast {
    pub fn show(&self, options: ToastOptions) -> ToastDismissFn {
        if let Some(unique_id) = options.unique_id.as_ref()
            && options.collision_behavior == ToastCollisionBehavior::Ignore
            && self.entries.with_untracked(|entries| {
                entries
                    .iter()
                    .any(|entry| entry.options.unique_id.as_ref() == Some(unique_id))
            })
        {
            return Rc::new(|| {});
        }
        let id = self.next_id.get().wrapping_add(1);
        self.next_id.replace(id);
        self.entries.update(|entries| {
            if let Some(unique_id) = options.unique_id.as_ref()
                && let Some(existing) = entries
                    .iter_mut()
                    .find(|entry| entry.options.unique_id.as_ref() == Some(unique_id))
            {
                existing.id = id;
                existing.revision = existing.revision.wrapping_add(1);
                existing.options = options;
                return;
            }
            entries.push(ToastEntry {
                id,
                row_key: id,
                revision: 0,
                options,
            });
        });
        let controller = *self;
        Rc::new(move || controller.dismiss(id, ToastDismissReason::Manual))
    }

    fn dismiss(&self, id: u64, reason: ToastDismissReason) {
        let mut removed = None;
        self.entries.update(|entries| {
            if let Some(index) = entries.iter().position(|entry| entry.id == id) {
                removed = Some(entries.remove(index));
            }
        });
        if let Some(entry) = removed
            && let Some(on_hide) = entry.options.on_hide
        {
            on_hide(reason);
        }
    }

    pub fn dismiss_all(&self) {
        let mut removed = Vec::new();
        self.entries.update(|entries| {
            std::mem::swap(entries, &mut removed);
        });
        for entry in removed {
            if let Some(on_hide) = entry.options.on_hide {
                on_hide(ToastDismissReason::Manual);
            }
        }
    }
}

/// Returns the imperative toast controller from the enclosing [`ToastViewport`].
pub fn use_toast() -> ShowToast {
    use_context::<ShowToast>().expect("use_toast requires an enclosing ToastViewport")
}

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
    #[prop(rename = "type", default)]
    pub kind: Prop<ToastType>,
    pub body: Prop<NodeContent>,
    pub end_content: Prop<Option<NodeContent>>,
    #[prop(default = true)]
    pub is_auto_hide: Prop<bool>,
    #[prop(default = 5000u32)]
    pub auto_hide_duration: Prop<u32>,
    #[prop(default)]
    pub is_exiting: Prop<bool>,
    pub render_content: Prop<Option<ContentRenderer<ToastContentRenderProps>>>,
    #[prop(default = 1i32)]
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
            let active_gen = generation.get_untracked();
            running.replace(Some(time::now()));
            drop(nsh_core::element::set_timeout(remaining.get(), move || {
                if generation.get_untracked() == active_gen {
                    dismiss(ToastDismissReason::Auto);
                }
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
            theme::inverse_surface()
        }
    };
    theme::provide_foreground_override(fg_memo);
    let viewport = use_context::<InsideToastViewport>();
    let render_host = viewport
        .map(|vp| vp.render_host)
        .unwrap_or_else(|| cx.__host());
    let mounted = signal(0u64);
    let generation = std::rc::Rc::new(std::cell::Cell::new(0u64));
    let root = view().element_ref(&anchor);
    let root = root
        .w(px(400.))
        .max_w(relative(1.))
        .flex_row()
        .items_center()
        .gap(px(12.))
        .p(px(16.))
        .rounded(px(12.))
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
                .child(render.render_value(render_host, "renderContent".into(), value))
                .into_element();
        }
        view()
            .flex_row()
            .items_center()
            .gap(px(12.))
            .flex_1()
            .min_w(px(0.))
            .on_layout(move |_: &Bounds<Points>| {
                if mounted.get_untracked() != current {
                    mounted.set(current);
                }
            })
            .child(
                view()
                    .flex_1()
                    .min_w(px(0.))
                    .text_size(px(14.))
                    .line_height(nsh_core::LineHeight::Points(px(20.)))
                    .child(body.render(render_host, "body")),
            )
            .child(end.map(|node| {
                view()
                    .my(px(-4.))
                    .flex_shrink_0()
                    .child(node.render(render_host, "endContent"))
            }))
            .child(
                view().my(px(-4.)).flex_shrink_0().child(
                    crate::button(move || local("Dismiss notification", "关闭通知"))
                        .variant(crate::ButtonVariant::Ghost)
                        .size(crate::ButtonSize::Sm)
                        .is_icon_only(true)
                        .icon(NodeContent::new(|| {
                            crate::icon("close").size(crate::IconSize::Sm)
                        }))
                        .on_click(move || dismiss(ToastDismissReason::Manual)),
                ),
            )
            .into_element()
    }))
}

/// Internal toast entry passed from TSX `ToastViewport` into the native overlay stack.
#[derive(Clone, Debug, JsObject)]
pub struct ToastViewportEntry {
    /// Unique invocation identifier used for dismissal callbacks.
    pub id: SharedString,
    /// Stable row key preserved across `overwrite` collisions so the toast instance is reused.
    pub row_key: SharedString,
    /// Monotonic revision incremented on `overwrite` collisions to reset the auto-hide timer.
    pub revision: u32,
    /// Primary toast message content.
    pub body: NodeContent,
    /// Toast status type controlling color.
    pub r#type: ToastType,
    /// Whether the toast auto-dismisses.
    pub is_auto_hide: bool,
    /// Duration in ms before auto-dismiss.
    pub auto_hide_duration: u32,
    /// Optional trailing content rendered beside the dismiss button.
    pub end_content: Option<NodeContent>,
    /// Optional custom content renderer.
    pub render_content: Option<ContentRenderer<ToastContentRenderProps>>,
}

impl PartialEq for ToastViewportEntry {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id && self.row_key == other.row_key && self.revision == other.revision
    }
}

/// Dismissal payload emitted when a TSX-managed toast entry requests dismissal.
#[derive(Clone, Debug, PartialEq, JsObject)]
pub struct ToastEntryDismiss {
    /// Entry identifier originally supplied in `__entries`.
    pub id: SharedString,
    /// Whether dismissal came from auto-hide timeout or user action.
    pub reason: ToastDismissReason,
}

/// Events emitted by [`ToastViewport`].
#[derive(Clone, Debug, PartialEq, Event)]
pub enum ToastViewportEvent {
    /// A TSX-managed toast entry requested dismissal.
    #[args(event)]
    EntryDismiss(ToastEntryDismiss),
}

#[derive(Clone, PartialEq, Eq)]
enum ToastDismissTarget {
    Rust(u64),
    Js(SharedString),
}

#[derive(Clone)]
struct ViewportToastItem {
    row_key: SharedString,
    revision: u64,
    dismiss_target: ToastDismissTarget,
    kind: ToastType,
    body: NodeContent,
    end_content: Option<NodeContent>,
    is_auto_hide: bool,
    auto_hide_duration: u32,
    render_content: Option<ContentRenderer<ToastContentRenderProps>>,
}

impl PartialEq for ViewportToastItem {
    fn eq(&self, other: &Self) -> bool {
        self.row_key == other.row_key
            && self.revision == other.revision
            && self.dismiss_target == other.dismiss_target
    }
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct ToastViewportProps {
    /// Viewport corner where toasts stack. Defaults to `LayerProvider` config or `bottomEnd`.
    pub position: Prop<Option<ToastPosition>>,
    /// Maximum number of simultaneously visible toasts (default 5).
    pub max_visible: Prop<Option<u32>>,
    /// Edge inset overrides in points.
    pub inset: Prop<Option<ToastInset>>,
    /// Internal TSX-managed toast entries rendered by the native viewport stack.
    #[prop(rename = "__entries")]
    pub js_entries: Prop<Vec<ToastViewportEntry>>,
    /// Application subtree rendered under this toast viewport.
    pub children: Prop<Children>,
}

/// Hosts imperative toasts triggered via [`use_toast`] in a viewport-anchored overlay stack.
#[component]
pub fn ToastViewport(props: ToastViewportProps, cx: Scope<ToastViewportEvent>) -> impl IntoElement {
    let entries = signal(Vec::<ToastEntry>::new());
    let next_id = stored(0u64);
    let controller = ShowToast { entries, next_id };
    provide_context(controller);

    let layer = use_context::<LayerContextScope>();
    let i18n = use_context::<I18nContext>();
    let position = computed(move || {
        props
            .position
            .get()
            .or_else(|| layer.and_then(|scope| scope.toast.get().position))
            .unwrap_or(ToastPosition::BottomEnd)
    });
    let max_visible = computed(move || {
        props
            .max_visible
            .get()
            .or_else(|| layer.and_then(|scope| scope.toast.get().max_visible))
            .unwrap_or(5) as usize
    });
    let inset = computed(move || {
        props
            .inset
            .get()
            .or_else(|| layer.and_then(|scope| scope.toast.get().inset))
            .unwrap_or_default()
    });
    let is_top =
        computed(move || matches!(position.get(), ToastPosition::TopStart | ToastPosition::TopEnd));
    let is_start = computed(move || {
        matches!(
            position.get(),
            ToastPosition::TopStart | ToastPosition::BottomStart
        )
    });
    let is_rtl = computed(move || {
        i18n.map(|ctx| ctx.direction.get() == TextDirection::Rtl)
            .unwrap_or_else(layout_rtl)
    });
    let align_left = computed(move || is_start.get() ^ is_rtl.get());
    let visible_items = computed(move || {
        let cap = max_visible.get();
        if cap == 0 {
            return Vec::new();
        }
        let mut combined = Vec::new();
        entries.with(|rust_all| {
            combined.extend(rust_all.iter().map(|entry| ViewportToastItem {
                row_key: SharedString::from(format!("rust:{}", entry.row_key)),
                revision: entry.revision,
                dismiss_target: ToastDismissTarget::Rust(entry.id),
                kind: entry.options.kind,
                body: entry.options.body.clone(),
                end_content: entry.options.end_content.clone(),
                is_auto_hide: entry.options.resolved_auto_hide(),
                auto_hide_duration: entry.options.auto_hide_duration,
                render_content: entry.options.render_content.clone(),
            }));
        });
        props.js_entries.with(|js_all| {
            combined.extend(js_all.iter().map(|entry| ViewportToastItem {
                row_key: SharedString::from(format!("js:{}", entry.row_key)),
                revision: u64::from(entry.revision),
                dismiss_target: ToastDismissTarget::Js(entry.id.clone()),
                kind: entry.r#type,
                body: entry.body.clone(),
                end_content: entry.end_content.clone(),
                is_auto_hide: entry.is_auto_hide,
                auto_hide_duration: entry.auto_hide_duration,
                render_content: entry.render_content.clone(),
            }));
        });
        if combined.len() <= cap {
            combined
        } else {
            combined.split_off(combined.len() - cap)
        }
    });

    let has_content = computed(move || !visible_items.with(Vec::is_empty));

    let viewport_host = cx.__host();
    let toast_overlay = when(
        move || has_content.get(),
        move || {
            provide_context(InsideToastViewport {
                render_host: viewport_host,
            });
            let stack = view()
                .max_w(move || px((window().width.0 - 32.).max(200.)))
                .gap(px(8.))
                .style_when(move || is_top.get(), |s| s.flex_col_reverse())
                .style_when(move || !is_top.get(), |s| s.flex_col())
                .style_when(move || align_left.get(), |s| s.items_start())
                .style_when(move || !align_left.get(), |s| s.items_end())
                .child(each(
                    visible_items,
                    |item| item.row_key.clone(),
                    move |item, _| {
                        let row_key = item.get_untracked().row_key;
                        toast()
                            .key(format!("toast-{row_key}"))
                            .kind(move || item.get().kind)
                            .body(move || item.get().body)
                            .end_content(move || item.get().end_content)
                            .is_auto_hide(move || item.get().is_auto_hide)
                            .auto_hide_duration(move || item.get().auto_hide_duration)
                            .render_content(move || item.get().render_content)
                            .gesture_direction(move || if is_top.get() { -1 } else { 1 })
                            .timer_key(move || {
                                let current = item.get();
                                Some(format!("{}:{}", current.row_key, current.revision).into())
                            })
                            .on_dismiss(move |reason: &ToastDismissReason| {
                                match item.get_untracked().dismiss_target {
                                    ToastDismissTarget::Rust(id) => {
                                        controller.dismiss(id, *reason);
                                    }
                                    ToastDismissTarget::Js(id) => {
                                        cx.emit(ToastViewportEvent::EntryDismiss(
                                            ToastEntryDismiss {
                                                id,
                                                reason: *reason,
                                            },
                                        ));
                                    }
                                }
                            })
                    },
                ));

            nsh_core::prelude::overlay()
                .anchor_to(|| OverlayAnchor::None)
                .top(move || {
                    if is_top.get() {
                        Length::from(px(inset.get().top.unwrap_or(16.)))
                    } else {
                        Length::Auto
                    }
                })
                .bottom(move || {
                    if !is_top.get() {
                        Length::from(px(inset.get().bottom.unwrap_or(16.)))
                    } else {
                        Length::Auto
                    }
                })
                .left(move || {
                    if align_left.get() {
                        let margins = inset.get();
                        let horizontal = if is_start.get() {
                            margins.start.unwrap_or(16.)
                        } else {
                            margins.end.unwrap_or(16.)
                        };
                        Length::from(px(horizontal))
                    } else {
                        Length::Auto
                    }
                })
                .right(move || {
                    if !align_left.get() {
                        let margins = inset.get();
                        let horizontal = if is_start.get() {
                            margins.start.unwrap_or(16.)
                        } else {
                            margins.end.unwrap_or(16.)
                        };
                        Length::from(px(horizontal))
                    } else {
                        Length::Auto
                    }
                })
                .child(stack)
        },
    );

    view()
        .style_when(
            move || props.children.with(Children::is_empty),
            |s| s.absolute().w(px(0.)).h(px(0.)),
        )
        .child(Children::from(props.children))
        .child(toast_overlay)
}
