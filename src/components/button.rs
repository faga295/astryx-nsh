use super::callback::{CallbackProp, SyncCallbackProp};
use super::node_content::NodeContent;
use crate::theme;
use nsh_base::{OpenChangeReason, TooltipEvent, tooltip};
use nsh_core::element::{
    Arg, Class, Instance, JsHost, JsIn, JsOwned, PropError, Ret, Settles, TsTypes,
};
use nsh_core::{
    AccessibilityState, BoxShadow, Color, LineHeight,
    element::{
        Animation, StyleRefinement, Timing, announce_for_accessibility, dark, locale, measure_text,
        open_url, os, reduce_motion,
    },
    open_url::check_url,
    platform::Os,
    prelude::*,
};
use std::cell::Cell;

/// The visual priority of a Button.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
pub enum ButtonVariant {
    #[default]
    Secondary,
    Primary,
    Ghost,
    Destructive,
}

/// The height of a Button and the default size of its icon slot.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
pub enum ButtonSize {
    Sm,
    #[default]
    Md,
    Lg,
}

impl ButtonSize {
    fn height(self) -> Points {
        px(match self {
            Self::Sm => 28.0,
            Self::Md => 32.0,
            Self::Lg => 36.0,
        })
    }

    fn icon_size(self) -> Points {
        px(match self {
            Self::Sm | Self::Md => 16.0,
            Self::Lg => 20.0,
        })
    }
}

/// The resting shadow of a standalone Button.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
pub enum ButtonElevation {
    #[default]
    None,
    Low,
    Med,
    High,
}

mod click_events {
    use super::*;
    /// A cancellable native click; this is not a DOM MouseEvent.
    #[class]
    pub struct ButtonClickEvent {
        pub press: PressEvent,
        pub prevented: Cell<bool>,
        pub action_prevented: Cell<Option<bool>>,
    }
    #[class]
    impl ButtonClickEvent {
        /// Skip the action following onClick when called synchronously.
        pub fn prevent_default(&self) {
            self.prevented.set(true);
        }
        /// Whether preventDefault has been called on this event.
        pub fn is_default_prevented(&self) -> bool {
            self.prevented.get()
        }
        /// Live cancellation state, including calls after dispatch.
        #[getter]
        pub fn default_prevented(&self) -> bool {
            self.prevented.get()
        }
        /// Consecutive pointer clicks; zero for keyboard activation.
        #[getter]
        pub fn detail(&self) -> u32 {
            self.press.clicks
        }
        /// Whether Alt or Option was held at activation.
        #[getter]
        pub fn alt_key(&self) -> bool {
            self.press.modifiers.alt
        }
        /// Whether Control was held at activation.
        #[getter]
        pub fn ctrl_key(&self) -> bool {
            self.press.modifiers.ctrl
        }
        /// Whether Command or Super was held at activation.
        #[getter]
        pub fn meta_key(&self) -> bool {
            self.press.modifiers.cmd
        }
        /// Whether Shift was held at activation.
        #[getter]
        pub fn shift_key(&self) -> bool {
            self.press.modifiers.shift
        }
        /// Horizontal activation position in the native root's points.
        #[getter]
        pub fn page_x(&self) -> f32 {
            self.press.page_position.x.0
        }
        /// Vertical activation position in the native root's points.
        #[getter]
        pub fn page_y(&self) -> f32 {
            self.press.page_position.y.0
        }
    }
}

/// The same native event is supplied to onClick and clickAction.
#[derive(Clone, Debug)]
pub struct ButtonClickEvent(Instance<click_events::ButtonClickEvent>);
impl ButtonClickEvent {
    pub(crate) fn new(press: PressEvent) -> Self {
        Self(Instance::new(click_events::ButtonClickEvent {
            press,
            prevented: Cell::new(false),
            action_prevented: Cell::new(None),
        }))
    }
    /// Cancel the action when called synchronously by onClick.
    pub fn prevent_default(&self) {
        self.0.with(|event| event.prevented.set(true));
    }
    /// Whether cancellation has been requested on this event.
    pub fn default_prevented(&self) -> bool {
        self.0.with(|event| event.prevented.get())
    }
    /// The immutable native pointer or keyboard activation snapshot.
    pub fn press(&self) -> PressEvent {
        self.0.with(|event| event.press)
    }
    pub(crate) fn dispatch_to(
        &self,
        handler: &ButtonClickHandler,
    ) -> impl std::future::Future<Output = Result<(), String>> + use<> {
        let decision = self.clone();
        handler.call_with_after(self.clone(), Some(Box::new(move || decision.seal_action())))
    }
    fn seal_action(&self) {
        self.0
            .with(|event| event.action_prevented.set(Some(event.prevented.get())));
    }
    pub(crate) fn action_prevented(&self) -> bool {
        self.0.with(|event| {
            event
                .action_prevented
                .get()
                .unwrap_or_else(|| event.prevented.get())
        })
    }
}
impl PartialEq for ButtonClickEvent {
    fn eq(&self, other: &Self) -> bool {
        self.0.ptr_eq(&other.0)
    }
}
impl JsValue for ButtonClickEvent {
    fn ts_type(types: &mut TsTypes) -> String {
        types.class(click_events::ButtonClickEvent::DEF)
    }
    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        <Instance<click_events::ButtonClickEvent> as Arg>::from_js(value).map(Self)
    }
    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        self.0.clone().into_js(host)
    }
}
/// A synchronous click handler; its returned JS Promise is ignored.
pub type ButtonClickHandler = SyncCallbackProp<ButtonClickEvent>;

pub(crate) fn register_button_types(registry: &mut Registry) {
    registry.class::<click_events::ButtonClickEvent>();
}

impl ButtonElevation {
    pub(super) fn style(self, style: StyleRefinement) -> StyleRefinement {
        let (near, far, inset) = match self {
            Self::None => return style,
            Self::Low => ((2.0, 4.0, 13, 64), (4.0, 8.0, 26, 102), 20),
            Self::Med => ((2.0, 4.0, 13, 89), (4.0, 12.0, 26, 128), 31),
            Self::High => ((4.0, 6.0, 26, 128), (12.0, 24.0, 38, 179), 38),
        };
        let dark = dark();
        let shadow = |(offset, blur, light_alpha, dark_alpha)| BoxShadow {
            offset_x: px(0.0),
            offset_y: px(offset),
            blur: px(blur),
            spread: px(0.0),
            color: Color::rgba(0, 0, 0, if dark { dark_alpha } else { light_alpha }),
            inset: false,
        };
        let edge = BoxShadow {
            offset_x: px(0.0),
            offset_y: px(0.0),
            blur: px(0.0),
            spread: px(1.0),
            color: Color::rgba(255, 255, 255, if dark { inset } else { 0 }),
            inset: true,
        };
        style.shadow([shadow(near), shadow(far), edge])
    }
}

/// Properties shared by Rust and TSX Button instances.
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ButtonProps {
    /// Accessible name and default visible label.
    pub label: Prop<SharedString>,
    /// Visual priority. Defaults to secondary.
    #[prop(default)]
    pub variant: Prop<ButtonVariant>,
    /// Control height. Defaults to md.
    #[prop(default)]
    pub size: Prop<ButtonSize>,
    /// Resting shadow. Defaults to none.
    #[prop(default)]
    pub elevation: Prop<ButtonElevation>,
    /// Dim the button, suppress activation and skip it during Tab traversal.
    #[prop(default)]
    pub is_disabled: Prop<bool>,
    /// Show a spinner and keep the current focus. Prevent repeat activation by default.
    #[prop(default)]
    pub is_loading: Prop<bool>,
    /// Receives the native click event; preventDefault skips clickAction.
    #[prop(rename = "onClick")]
    pub click_handler: Prop<Option<ButtonClickHandler>>,
    /// Run an action after onClick with the same event until its promise settles.
    pub click_action: Prop<Option<CallbackProp<ButtonClickEvent, Settles>>>,
    /// Allow another activation while loading. The caller owns the in-flight action.
    #[prop(default)]
    pub is_interruptible: Prop<bool>,
    /// Show just the icon in a square button; label remains its accessible name.
    #[prop(default)]
    pub is_icon_only: Prop<bool>,
    /// A decorative leading icon.
    pub icon: Prop<Option<NodeContent>>,
    /// Decorative content after the label.
    pub end_content: Prop<Option<NodeContent>>,
    /// Replaces the visible label while preserving the accessible name.
    pub children: Prop<Option<NodeContent>>,
    /// Width in points or a percentage of the parent. Omit for content width.
    pub width: Prop<Option<DefiniteLength>>,
    /// A hint shown on hover or keyboard focus.
    pub tooltip: Prop<Option<SharedString>>,
    /// A link destination. Handle local routes in `onClick`.
    pub href: Prop<Option<SharedString>>,
}

/// Events emitted by a Button.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ButtonEvent {
    /// An asynchronous click action failed; pending state has been cleared.
    #[args(event)]
    ActionError(SharedString),
}

/// An Astryx Neutral action or link with a caller-controlled loading state.
#[component]
pub fn Button(props: ButtonProps, cx: Scope<ButtonEvent>) -> impl IntoElement {
    let pending = signal(0_u32);
    let dispatching = signal(0_u32);
    let loading = computed(move || props.is_loading.get() || pending.get() > 0);
    let icon_only = computed(move || props.is_icon_only.get());
    let enabled = move || {
        !props.is_disabled.get()
            && ((!loading.get() && dispatching.get() == 0) || props.is_interruptible.get())
    };
    let fill = move || props.variant.get().fill();
    let foreground = move || props.variant.get().foreground();
    let destination = computed(move || {
        props
            .href
            .get()
            .filter(|href| super::valid_destination(href))
    });
    let is_link = move || !props.is_disabled.get() && destination.get().is_some();
    let has_href = computed(move || enabled() && destination.get().is_some());

    effect(move || {
        if loading.get() {
            let message = match untracked(locale).language() {
                "zh" => "正在加载",
                _ => "Loading",
            };
            announce_for_accessibility(message);
        }
    });

    let handle = element_ref();
    let popover_trigger = use_context::<Option<super::popover::PopoverButtonContext>>()
        .flatten()
        .filter(|context| (context.claim)(cx.__host(), handle));
    // Content inside a button cannot claim the surrounding popover's trigger.
    provide_context(None::<super::popover::PopoverButtonContext>);
    let popover_activate = popover_trigger
        .as_ref()
        .and_then(|context| context.activate.clone());
    let focused = signal(false);
    // Web retags the anchor when href changes. Restore focus in the same
    // commit, yielding to an explicit focus move made by the caller.
    effect(move || {
        has_href.get();
        if os() == Os::Web && focused.get_untracked() && !props.is_disabled.get_untracked() {
            handle.focus_back(handle);
        }
    });

    let label_width = signal(None::<Points>);
    let cut_label = move || {
        !icon_only.get()
            && props.children.get().is_none()
            && label_width.get().is_some_and(|width| {
                measure_text("500 14px system-ui", &props.label.get()).0 > width.0 + 0.5
            })
    };
    let tooltip_open = signal(false);
    let explicit_tooltip = move || {
        props
            .tooltip
            .get()
            .filter(|message| !message.trim().is_empty())
    };
    let tooltip_text = move || explicit_tooltip().unwrap_or_else(|| props.label.get());

    let content = view()
        .flex_row()
        .items_center()
        .min_w(px(0.0))
        .max_w(relative(1.0))
        .gap(px(8.0))
        .opacity(move || if loading.get() { 0.0_f32 } else { 1.0 })
        .pointer_events(PointerEvents::None)
        .accessibility_elements_hidden(true)
        .child(when(
            move || props.icon.get().is_some_and(is_renderable),
            move || {
                NodeContent::place(props.icon, cx.__host(), "icon", move |slot| {
                    slot.size(move || props.size.get().icon_size())
                        .flex_shrink_0()
                        .items_center()
                        .justify_center()
                })
            },
        ))
        .child(when(
            move || !icon_only.get(),
            move || {
                view()
                    .flex_row()
                    .items_center()
                    .min_w(px(0.0))
                    .flex_shrink(1.0_f32)
                    .gap(px(8.0))
                    .child(when(
                        move || props.children.get().is_none(),
                        move || {
                            text(props.label)
                                .min_w(px(0.0))
                                .flex_shrink(1.0_f32)
                                .truncate()
                                .on_layout(move |bounds: &Bounds<Points>| {
                                    label_width.set(Some(bounds.size.width));
                                })
                        },
                    ))
                    .child(when(
                        move || props.children.get().is_some(),
                        move || {
                            view()
                                .min_w(px(0.0))
                                .flex_shrink(1.0_f32)
                                .overflow_hidden()
                                .child(dynamic(move || {
                                    props
                                        .children
                                        .get()
                                        .map(|content| content.render(cx.__host(), "children"))
                                }))
                        },
                    ))
                    .child(when(
                        move || props.end_content.get().is_some_and(is_renderable),
                        move || {
                            NodeContent::place(
                                props.end_content,
                                cx.__host(),
                                "endContent",
                                |slot| slot.flex_shrink_0().items_center().justify_center(),
                            )
                        },
                    ))
            },
        ));

    view()
        .element_ref(&handle)
        .role(move || {
            if is_link() {
                AccessibilityRole::Link
            } else {
                AccessibilityRole::Button
            }
        })
        .label(props.label)
        .optional_hint(move || {
            explicit_tooltip().filter(|tip| tip.trim() != props.label.get().trim())
        })
        .accessibility_state(move || AccessibilityState {
            busy: loading.get(),
            ..AccessibilityState::default()
        })
        .when_some(popover_trigger, |view, context| {
            view.accessibility_controls(Some(context.panel))
                .accessibility_state(move || AccessibilityState {
                    busy: loading.get(),
                    expanded: Some(context.open.get()),
                    has_popup: true,
                    ..Default::default()
                })
        })
        .__link_href(move || {
            if has_href.get() {
                destination.get()
            } else {
                None
            }
        })
        .focusable(true)
        .disabled(props.is_disabled)
        .relative()
        .self_start()
        .items_center()
        .justify_center()
        .min_h(move || props.size.get().height())
        .rounded(px(10.0))
        .bg(fill)
        .text_color(foreground)
        .text_size(px(14.0))
        .line_height(LineHeight::Points(px(20.0)))
        .font_weight(FontWeight::MEDIUM)
        .no_underline()
        .cursor(Cursor::Default)
        .style_with(move |s| {
            let s = if icon_only.get() {
                let side = props.size.get().height();
                s.size(side).min_w(side).flex_shrink_0()
            } else {
                s.w(props.width.get().map_or(Length::Auto, Length::from))
                    .min_w(px(0.0))
                    .max_w(relative(1.0))
                    .flex_shrink(1.0_f32)
                    .px(px(12.0))
            };
            props.elevation.get().style(s)
        })
        .style_when(enabled, |s| s.cursor_pointer())
        .hover(|s| {
            s.bg(move || {
                if enabled() {
                    theme::button_hover(fill())
                } else {
                    fill()
                }
            })
        })
        .active(|s| {
            s.bg(move || {
                if enabled() {
                    theme::button_pressed(fill())
                } else {
                    fill()
                }
            })
            .scale(move || {
                if enabled() && !reduce_motion() {
                    0.98_f32
                } else {
                    1.0
                }
            })
        })
        .focus_visible(|s| {
            s.outline(px(2.0))
                .outline_offset(px(3.0))
                .outline_color(move || match props.variant.get() {
                    ButtonVariant::Destructive => theme::danger(),
                    _ => theme::focus(),
                })
        })
        .disabled_style(|s| s.opacity(0.5))
        .on_focus(move || focused.set(true))
        .on_blur(move || focused.set(false))
        .on_press(move |press: &PressEvent| {
            if enabled() {
                let event = ButtonClickEvent::new(*press);
                let action = props.click_action.get_untracked();
                let guards_action = action.is_some();
                if guards_action {
                    dispatching.update(|count| *count += 1);
                }
                let handler = props.click_handler.get_untracked();
                let href = destination.get_untracked();
                let popover_activate = popover_activate.clone();
                let handled = handler.map(|handler| event.dispatch_to(&handler));
                if handled.is_none() {
                    event.seal_action();
                }
                spawn(async move {
                    let result = match handled {
                        Some(handled) => handled.await,
                        None => Ok(()),
                    };
                    if guards_action {
                        dispatching.update(|count| *count = count.saturating_sub(1));
                    }
                    if let Err(error) = result {
                        cx.emit(ButtonEvent::ActionError(error.into()));
                        return;
                    }
                    if event.action_prevented() {
                        return;
                    }
                    if let Some(activate) = popover_activate {
                        activate();
                    }
                    if let Some(href) = href
                        && check_url(&href).is_ok()
                    {
                        drop(open_url(href.to_string()));
                    }
                    if let Some(action) = action {
                        pending.update(|count| *count += 1);
                        let result = action.call(event).await;
                        pending.update(|count| *count = count.saturating_sub(1));
                        if let Err(error) = result {
                            cx.emit(ButtonEvent::ActionError(error.into()));
                        }
                    }
                });
            }
        })
        .tooltip(
            tooltip()
                .open(move || {
                    Some(tooltip_open.get() && (explicit_tooltip().is_some() || cut_label()))
                })
                .on_open_change(move |event: &TooltipEvent| {
                    if let TooltipEvent::OpenChange(open, reason) = event {
                        tooltip_open.set(
                            *open
                                && (explicit_tooltip().is_some()
                                    || (*reason == OpenChangeReason::Focus && cut_label())),
                        );
                    }
                })
                .rounded(px(8.0))
                .bg(theme::foreground)
                .text_color(theme::surface)
                .text_size(px(12.0))
                .px(px(8.0))
                .py(px(4.0))
                .child(text(tooltip_text)),
        )
        .child(content)
        .child(when(loading, move || spinner(foreground)))
}

fn is_renderable(content: NodeContent) -> bool {
    match content {
        NodeContent::Empty | NodeContent::Bool(_) => false,
        NodeContent::Text(value) => !value.is_empty(),
        _ => true,
    }
}

impl ButtonElement {
    /// Append native visible content while retaining label as the accessible name.
    pub fn child(mut self, content: impl IntoElement) -> Self {
        let previous = self.0.__props_mut().children;
        let content = NodeContent::element(content);
        self.children(move || {
            Some(match previous.get() {
                Some(previous) => NodeContent::List(vec![previous, content.clone()]),
                None => content.clone(),
            })
        })
    }

    /// Convenience for a Rust click handler that does not inspect the event.
    pub fn on_click(self, handler: impl Fn() + 'static) -> Self {
        self.click_handler(ButtonClickHandler::new(move |_| handler()))
    }
    /// Receives the shared cancellable native event before clickAction.
    pub fn on_click_event(self, handler: impl Fn(ButtonClickEvent) + 'static) -> Self {
        self.click_handler(ButtonClickHandler::new(handler))
    }
}

impl ButtonVariant {
    fn fill(self) -> AdaptiveColor {
        match self {
            Self::Secondary => theme::neutral(),
            Self::Primary => theme::accent(),
            Self::Ghost => AdaptiveColor::TRANSPARENT,
            Self::Destructive => theme::danger_muted(),
        }
    }

    fn foreground(self) -> AdaptiveColor {
        match self {
            Self::Primary => theme::on_accent(),
            Self::Destructive => theme::on_danger_muted(),
            Self::Secondary | Self::Ghost => theme::foreground(),
        }
    }
}

fn spinner(foreground: impl Fn() -> AdaptiveColor + Copy + 'static) -> impl IntoElement {
    spinner_sized(px(14.), foreground)
}

pub(super) fn spinner_sized(
    diameter: Points,
    foreground: impl Fn() -> AdaptiveColor + Copy + 'static,
) -> impl IntoElement {
    let angle = animated_value(0.0);
    effect(move || {
        if !reduce_motion() {
            let rotation =
                Animation::timing(&angle, 360.0, Timing::new(800.0, Easing::Linear)).looped(None);
            rotation.start();
            cleanup(move || rotation.stop());
        }
    });
    view()
        .absolute()
        .inset_0()
        .items_center()
        .justify_center()
        .pointer_events(PointerEvents::None)
        .accessibility_elements_hidden(true)
        .child(
            view()
                .size(diameter)
                .rounded_full()
                .border(px(2.0))
                .border_color(move || foreground().opacity(0.25))
                .border_t_color(foreground)
                .bind_rotate(&angle),
        )
}
