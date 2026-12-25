use super::chat::{ChatDensity, chat_children, content_or_empty, visible, words};
use super::chat_message::ListDensity;
use crate::{CallbackProp, IconSize, NodeContent, SpacingStep, icon, theme};
use nsh_core::{LineHeight, prelude::*};
use nsh_base::ScrollbarTarget;
use nsh_core::{
    LiveRegion,
    element::{
        ElementRef, JsHost, JsIn, JsKind, JsOwned, NodeRef, PropError, ScrollEvent, Settles,
        TsTypes, keyboard_height, watch_scroll,
    },
};

/// An omitted scroll button uses the built-in one. An explicit null hides it.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum ChatScrollButtonContent {
    #[default]
    Auto,
    Custom(NodeContent),
}
impl JsValue for ChatScrollButtonContent {
    fn ts_type(_: &mut TsTypes) -> String {
        "JSX.Element | null".into()
    }
    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        if value.kind() == JsKind::Undefined {
            Ok(Self::Auto)
        } else {
            NodeContent::from_js(value).map(Self::Custom)
        }
    }
    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        match self {
            Self::Auto => Ok(JsOwned::new(host, host.undefined())),
            Self::Custom(content) => content.to_js(host),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Props)]
pub struct ChatLayoutProps {
    /// Docked editor or other content below the message viewport.
    pub composer: Prop<NodeContent>,
    /// Content displayed when there are no messages.
    pub empty_state: Prop<Option<NodeContent>>,
    /// Omit for the default scroll button. Pass null to hide it.
    #[prop(default)]
    pub scroll_button: Prop<ChatScrollButtonContent>,
    /// External NSH scroll node, or a ScrollbarTarget in Rust. Defaults to an internal viewport.
    #[prop(default)]
    pub scroll_ref: Prop<ScrollbarTarget>,
    /// Spacing scale for this component. The default is balanced.
    #[prop(default)]
    pub density: Prop<ChatDensity>,
    /// Native content in reading order.
    pub children: Prop<NodeContent>,
}
#[derive(Clone, Copy)]
struct LayoutScroll {
    top: Signal<Option<bool>>,
    messages: Stored<Vec<(nsh_core::NodeId, ElementRef)>>,
    revision: Signal<u64>,
}

/// Track actual message identities. Dock, keyboard and streaming size changes
/// can resize the viewport without introducing a new message.
pub(crate) fn track_message(id: nsh_core::NodeId, element: ElementRef) {
    if let Some(layout) = use_context::<LayoutScroll>() {
        layout.messages.with(|items| items.push((id, element)));
        layout.revision.update(|v| *v += 1);
        cleanup(move || {
            if layout
                .messages
                .try_with(|items| items.retain(|(key, _)| *key != id))
                .is_some()
            {
                layout.revision.update(|v| *v += 1);
            }
        });
    }
}

/// A scrolling conversation with a persistent composer dock.
#[component]
pub fn ChatLayout(props: ChatLayoutProps, cx: Scope<NoEvent>) -> impl IntoElement {
    let host = cx.__host();
    let viewport = element_ref();
    let top = signal(None);
    let messages = stored(Vec::<(nsh_core::NodeId, ElementRef)>::new());
    let revision = signal(0u64);
    provide_context(LayoutScroll {
        top,
        messages,
        revision,
    });
    let following = signal(true);
    let far = signal(false);
    let unread = signal(false);
    let last_message = stored(None);
    effect(move || {
        let version = revision.get();
        let items = messages.get();
        spawn(async move {
            // Request all frames in one host commit so scroll offsets agree.
            let frames: Vec<_> = items
                .iter()
                .map(|(id, element)| (*id, element.measure()))
                .collect();
            let mut tail = None;
            for (id, frame) in frames {
                if let Some(position) = frame.await.map(|m| m.page.y)
                    && tail.is_none_or(|(_, y)| position >= y)
                {
                    tail = Some((id, position));
                }
            }
            if revision.get_untracked() == version {
                let current = tail.map(|(id, _)| id);
                let previous = last_message.replace(current);
                if current.is_some() && current != previous && !following.get_untracked() {
                    unread.set(true);
                }
            }
        });
    });
    let previous = stored(None::<ScrollEvent>);
    let target = move || match props.scroll_ref.get_untracked() {
        ScrollbarTarget::None => viewport.node(),
        target => target.node(),
    };
    let end = move |event: &ScrollEvent, animated| {
        if let Some(node) = target() {
            NodeRef(node).scroll_to(
                point(
                    px(0.),
                    (event.content_size.height - event.size.height).max(px(0.)),
                ),
                animated,
            );
        }
    };
    watch_scroll(target, move |event| {
        if event.size.height <= px(0.) {
            return;
        }
        let last = previous.replace(Some(*event));
        let remaining = event.content_size.height - event.size.height - event.offset.y;
        let moved_up = last.is_some_and(|p| event.offset.y < p.offset.y);
        let resized =
            last.is_none_or(|p| p.content_size != event.content_size || p.size != event.size);
        if moved_up && remaining > px(1.) {
            following.set(false);
        } else if remaining <= px(10.) {
            following.set(true);
            unread.set(false);
        }
        top.set(Some(event.offset.y <= px(0.)));
        far.set(remaining > px(100.));
        if following.get_untracked() && resized && remaining > px(0.) {
            end(event, false);
        }
    });
    let external = move || !matches!(props.scroll_ref.get(), ScrollbarTarget::None);
    let dock_height = signal(px(0.));
    let inset = move || (keyboard_height() - cx.insets().bottom).max(px(0.));
    let width = move || {
        if props.density.get() == ChatDensity::Spacious {
            DefiniteLength::from(px(800.))
        } else {
            relative(1.).into()
        }
    };
    let content = move || {
        view()
            .w_full()
            .max_w(width)
            .self_center()
            .flex_grow(1.)
            .flex_shrink_0()
            .min_w(px(0.))
            .px(move || props.density.get().spacing(0., 0., 16.))
            .pb(move || {
                px(24.)
                    + if external() {
                        dock_height.get() + inset()
                    } else {
                        px(0.)
                    }
            })
            .child(dynamic(move || {
                if visible(&props.children.get()) {
                    props.children.get().render(host, "children")
                } else if let Some(empty) = props.empty_state.get() {
                    view()
                        .flex_1()
                        .min_h(px(200.))
                        .items_center()
                        .justify_center()
                        .child(empty.render(host, "emptyState"))
                        .into_element()
                } else {
                    view().into_element()
                }
            }))
    };
    let dock = move || {
        view()
            .flex_shrink_0()
            .w_full()
            .items_center()
            .on_layout(move |b: &Bounds<Points>| dock_height.set(b.size.height))
            .px(move || props.density.get().spacing(8., 12., 16.))
            .pb(move || props.density.get().spacing(8., 12., 12.))
            .child(
                view()
                    .absolute()
                    .left(px(0.))
                    .right(px(0.))
                    .bottom(px(0.))
                    .h(move || props.density.get().spacing(80., 100., 120.))
                    .pointer_events(|| PointerEvents::None)
                    .accessibility_elements_hidden(true)
                    .backdrop_blur(px(12.))
                    .mask_linear(deg(180.), move || {
                        vec![
                            ColorStop::from((transparent_black(), px(0.))),
                            ColorStop::from((black(), props.density.get().spacing(24., 36., 48.))),
                        ]
                    }),
            )
            .child(dynamic(move || match props.scroll_button.get() {
                ChatScrollButtonContent::Auto => chat_layout_scroll_button()
                    .is_visible(move || far.get() || unread.get())
                    .label(move || unread.get().then(|| words("New messages", "新消息").into()))
                    .on_click(move || {
                        following.set(true);
                        unread.set(false);
                        previous.with(|event| {
                            if let Some(event) = event {
                                end(event, true);
                            }
                        });
                    })
                    .into_element(),
                ChatScrollButtonContent::Custom(c) => c.render(host, "scrollButton"),
            }))
            .child(view().w_full().max_w(width).child(dynamic(move || {
                props.composer.get().render(host, "composer")
            })))
    };
    view()
        .flex_1()
        .min_h(px(0.))
        .min_w(px(0.))
        .text_color(theme::foreground)
        .child(dynamic(move || {
            if external() {
                content().into_element()
            } else {
                scroll()
                    .flex_1()
                    .min_h(px(0.))
                    .element_ref(&viewport)
                    .child(content())
                    .into_element()
            }
        }))
        .child(dynamic(move || {
            if external() {
                overlay()
                    .left(px(0.))
                    .right(px(0.))
                    .bottom(inset)
                    .child(dock())
                    .into_element()
            } else {
                view()
                    .flex_shrink_0()
                    .pb(inset)
                    .child(dock())
                    .into_element()
            }
        }))
}

#[derive(Clone, Debug, PartialEq, Props)]
pub struct ChatLayoutScrollButtonProps {
    /// Activate the caller's scroll action.
    #[prop(rename = "onClick")]
    pub click_handler: Prop<crate::ChatRequiredHandler<()>>,
    /// Show the scroll control and place it in the keyboard order.
    pub is_visible: Prop<bool>,
    /// Accessible name or visible label of the control.
    pub label: Prop<Option<SharedString>>,
}
/// Scroll-to-bottom button that fades out and leaves the tab order when hidden.
#[component]
pub fn ChatLayoutScrollButton(props: ChatLayoutScrollButtonProps) -> impl IntoElement {
    let visible = move || props.is_visible.get();
    let label = move || -> SharedString {
        props
            .label
            .get()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| words("Scroll to bottom", "滚动到底部").into())
    };
    let has_label = move || props.label.get().is_some_and(|s| !s.trim().is_empty());
    let controls = view()
        .role(AccessibilityRole::Button)
        .focusable(visible)
        .disabled(move || !visible())
        .optional_label(move || Some(label()))
        .h(px(32.))
        .min_h(px(32.))
        .min_w(px(32.))
        .rounded(theme::radius_full())
        .bg(AdaptiveColor::TRANSPARENT)
        .text_color(theme::foreground())
        .line_height(LineHeight::Points(px(20.)))
        .flex_row()
        .items_center()
        .justify_center()
        .gap(px(4.))
        .px(px(8.))
        .style_with(move |s| {
            if has_label() {
                s.pe(px(12.))
            } else {
                s
            }
        })
        .on_press(move |_: &PressEvent| {
            if visible() {
                props.click_handler.get_untracked().call((), || {});
            }
        })
        .child(
            icon("chevronDown")
                .size(IconSize::Md)
                .color(crate::IconColor::Inherit),
        )
        .child(dynamic(move || {
            if visible() && has_label() {
                text(label()).into_element()
            } else {
                dynamic(|| ()).into_element()
            }
        }));
    let controls = super::interaction::interactive_chrome(
        controls,
        visible,
        super::interaction::transparent_fill,
        super::interaction::InteractiveChromeOptions::default(),
    );
    view()
        .flex_row()
        .justify_center()
        .pb(px(12.))
        .child(
            view()
                .h(px(32.))
                .max_h(px(32.))
                .max_w(move || {
                    if visible() && has_label() {
                        px(200.)
                    } else {
                        px(32.)
                    }
                })
                .overflow_hidden()
                .rounded_full()
                .bg(theme::background_popover())
                .shadow_md()
                .pointer_events(move || {
                    if visible() {
                        PointerEvents::Auto
                    } else {
                        PointerEvents::None
                    }
                })
                .accessibility_elements_hidden(move || !visible())
                .style_with(move |s| {
                    let s = s
                        .opacity(if visible() { 1.0 } else { 0.0 })
                        .translate_y(px(if visible() { 0.0 } else { 4.0 }))
                        .scale(if visible() { 1.0 } else { 0.96 });
                    if reduce_motion() {
                        s.transition_none()
                    } else {
                        let [x1, y1, x2, y2] = theme::EASE_STANDARD;
                        s.transition_all()
                            .duration(theme::DURATION_FAST_MAX)
                            .ease_bezier(x1, y1, x2, y2)
                    }
                })
                .child(controls),
        )
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
pub enum ChatListAlign {
    Top,
    #[default]
    Bottom,
}
#[derive(Clone, Debug, PartialEq, Props)]
pub struct ChatMessageListProps {
    /// Content displayed when there are no messages.
    pub empty_state: Prop<Option<NodeContent>>,
    /// Load earlier messages when the top enters view. May return a promise.
    pub scroll_to_top_action: Prop<Option<CallbackProp<(), Settles>>>,
    /// Spacing scale for this component. The default is balanced.
    #[prop(default)]
    pub density: Prop<ChatDensity>,
    /// Override the density gap with a four-point spacing step.
    pub gap: Prop<Option<SpacingStep>>,
    /// Place short conversations at the top or bottom. Defaults to bottom.
    #[prop(default)]
    pub align: Prop<ChatListAlign>,
    /// Mark the message collection busy while a reply is streaming.
    #[prop(default)]
    pub is_streaming: Prop<bool>,
    /// Native content in reading order.
    pub children: Prop<NodeContent>,
}
/// Focusable message collection with optional top pagination.
#[component]
pub fn ChatMessageList(props: ChatMessageListProps, cx: Scope<NoEvent>) -> impl IntoElement {
    let parent = use_context::<LayoutScroll>();
    provide_context(ListDensity(props.density));
    let loading = signal(false);
    let entered = stored(false);
    effect(move || {
        let action = props.scroll_to_top_action.get();
        let at_top = parent.map_or(Some(true), |p| p.top.get()) == Some(true) && action.is_some();
        if entered.replace(at_top) || !at_top || loading.get_untracked() {
            return;
        }
        if let Some(action) = action {
            loading.set(true);
            spawn(async move {
                let _ = action.call(()).await;
                loading.set(false);
            });
        }
    });
    view()
        .flex_grow(1.)
        .text_color(theme::foreground)
        .focusable(true)
        .role(AccessibilityRole::List)
        .accessibility_live_region(|| LiveRegion::Polite)
        .accessibility_state(move || AccessibilityState {
            busy: props.is_streaming.get() || loading.get(),
            ..Default::default()
        })
        .focus_visible(|s| {
            s.outline(px(2.))
                .outline_offset(px(-2.))
                .outline_color(theme::focus)
        })
        .px(move || props.density.get().spacing(12., 16., 24.))
        .py(move || props.density.get().spacing(8., 16., 24.))
        .gap(move || {
            props
                .gap
                .get()
                .map(SpacingStep::points)
                .unwrap_or_else(|| props.density.get().spacing(8., 16., 24.))
        })
        .child(when(
            move || loading.get(),
            || {
                crate::spinner()
                    .size(crate::SpinnerSize::Md)
                    .accessibility_elements_hidden(true)
            },
        ))
        .child(when(
            move || props.align.get() == ChatListAlign::Bottom,
            || view().flex_grow(1.).accessibility_elements_hidden(true),
        ))
        .child(content_or_empty(
            props.children,
            props.empty_state,
            cx.__host(),
        ))
}
chat_children!(ChatLayoutElement, ChatMessageListElement);

impl ChatLayoutScrollButtonElement {
    /// Run a scroll action when the button is activated.
    pub fn on_click(self, handler: impl Fn() + 'static) -> Self {
        self.click_handler(crate::ChatRequiredHandler::new(move |()| handler()))
    }
}
