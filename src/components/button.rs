use super::action_lifecycle::{Cancellation, OptimisticAction};
use super::callback::{CallbackProp, SyncCallbackProp};
use super::interaction::{self, FocusRingTone};
use super::node_content::NodeContent;
use crate::theme;
use nsh_base::{OpenChangeReason, TooltipEvent, tooltip};
use nsh_core::element::{
    Arg, Class, Instance, IntoProp, JsHost, JsIn, JsOwned, PropError, Ret, Settles, TsTypes,
};
use nsh_core::{
    AccessibilityState, BoxShadow, Color, LineHeight,
    element::{
        Animation, StyleRefinement, Timing, measure_text, open_url, os, reduce_motion,
    },
    open_url::check_url,
    platform::Os,
    prelude::*,
};

super::theme_variant::theme_variant!(
    ButtonVariant,
    ButtonVariantMap,
    Secondary,
    Secondary = "secondary",
    Primary = "primary",
    Ghost = "ghost",
    Destructive = "destructive",
);

/// The height of a Button and the default size of its icon slot.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
pub enum ButtonSize {
    Sm,
    #[default]
    Md,
    Lg,
}

// Keep reactive size handles accepted by the Button and IconButton builders.
// An absent size is resolved against the enclosing action group at render time.
#[doc(hidden)]
pub struct InheritedButtonSize;

macro_rules! size_handle {
    ($($handle:ident),+) => {$(
        impl IntoProp<Option<ButtonSize>, InheritedButtonSize> for $handle<ButtonSize> {
            fn into_prop(self) -> Reactive<Option<ButtonSize>> {
                self.into_reactive().map(Some)
            }
        }
    )+};
}
size_handle!(Signal, ReadSignal, Memo, Prop);
impl IntoProp<Option<ButtonSize>, InheritedButtonSize> for Reactive<ButtonSize> {
    fn into_prop(self) -> Reactive<Option<ButtonSize>> {
        self.map(Some)
    }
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
        pub cancellation: Cancellation,
    }
    #[class]
    impl ButtonClickEvent {
        /// Skip the action following onClick when called synchronously.
        pub fn prevent_default(&self) {
            self.cancellation.prevent();
        }
        /// Whether preventDefault has been called on this event.
        pub fn is_default_prevented(&self) -> bool {
            self.cancellation.is_prevented()
        }
        /// Live cancellation state, including calls after dispatch.
        #[getter]
        pub fn default_prevented(&self) -> bool {
            self.cancellation.is_prevented()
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
            cancellation: Cancellation::default(),
        }))
    }
    /// Cancel the action when called synchronously by onClick.
    pub fn prevent_default(&self) {
        self.0.with(|event| event.cancellation.prevent());
    }
    /// Whether cancellation has been requested on this event.
    pub fn default_prevented(&self) -> bool {
        self.0.with(|event| event.cancellation.is_prevented())
    }
    /// The immutable native pointer or keyboard activation snapshot.
    pub fn press(&self) -> PressEvent {
        self.0.with(|event| event.press)
    }
    pub(crate) fn dispatch_to(
        &self,
        handler: &ButtonClickHandler,
    ) -> impl std::future::Future<Output = Result<(), String>> + use<> {
        handler.call_with_after(self.clone(), Some(self.seal_callback()))
    }
    pub(crate) fn seal_action(&self) {
        self.0.with(|event| event.cancellation.seal());
    }
    pub(crate) fn seal_callback(&self) -> Box<dyn FnOnce()> {
        let event = self.clone();
        Box::new(move || event.seal_action())
    }
    pub(crate) fn action_prevented(&self) -> bool {
        self.0
            .with(|event| event.cancellation.is_action_prevented())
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
        let dark = crate::theme::is_dark();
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
    pub size: Prop<Option<ButtonSize>>,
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
    /// Custom router for an enabled link. Overrides the nearest LinkProvider.
    #[prop(rename = "as")]
    pub link_as: Prop<Option<crate::LinkComponentType>>,
    /// Browsing-context hint forwarded to a custom router.
    pub target: Prop<Option<SharedString>>,
    /// Link relationship tokens forwarded to a custom router.
    pub rel: Prop<Option<SharedString>>,
    /// A link destination. Handle local routes in `onClick`.
    pub href: Prop<Option<SharedString>>,
    /// Caller-supplied toggle state (`"true"`, `"false"`, or `"mixed"`).
    pub aria_pressed: Prop<Option<SharedString>>,
    /// Associates the button with a form element by ID.
    pub form: Prop<Option<SharedString>>,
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
    super::typeahead_menu::warn_if_outside_custom_listbox();
    render_button(props, cx)
}

#[derive(Clone, Copy)]
pub(super) struct SpinnerOwner;

#[derive(Clone, Copy)]
pub(super) struct InsideInteractiveControl;

#[derive(Clone, Copy)]
pub(super) struct ButtonExpandedContext(pub Memo<bool>);

#[derive(Clone, Copy)]
pub(super) struct BreadcrumbButtonStyle(pub(super) super::breadcrumbs::BreadcrumbMenuTrigger);

#[derive(Clone)]
pub(super) struct ButtonPressDownContext {
    pub claim: std::rc::Rc<dyn Fn(ElementRef) -> bool>,
    pub on_down: std::rc::Rc<dyn Fn(&PressEvent)>,
    pub on_drag_end: std::rc::Rc<dyn Fn()>,
}

pub(super) fn render_button(props: ButtonProps, cx: Scope<ButtonEvent>) -> impl IntoElement {
    render_button_with_toggle(props, cx, None)
}

fn parse_aria_pressed(value: Option<SharedString>) -> Option<nsh_core::Checked> {
    match value.as_deref().map(str::trim) {
        Some("true") => Some(nsh_core::Checked::True),
        Some("false") => Some(nsh_core::Checked::False),
        Some("mixed") => Some(nsh_core::Checked::Mixed),
        _ => None,
    }
}

pub(super) fn render_button_with_toggle(
    props: ButtonProps,
    cx: Scope<ButtonEvent>,
    toggle: Option<super::toggle_button::ToggleState>,
) -> impl IntoElement {
    theme::enable_icon_foreground_inheritance();
    provide_context(SpinnerOwner);
    provide_context(InsideInteractiveControl);
    let bar = use_context::<super::action_group::ActionGroup>();
    let input_group = use_context::<super::input_group::InputGroupState>();
    let size = props.size;
    let inherited = bar.as_ref().map(|group| group.size);
    let size = move || {
        size.get()
            .or_else(|| inherited.map(|s| s.get()))
            .or_else(|| {
                input_group.map(|group| match group.size.get() {
                    crate::FieldSize::Sm => ButtonSize::Sm,
                    crate::FieldSize::Md => ButtonSize::Md,
                    crate::FieldSize::Lg => ButtonSize::Lg,
                })
            })
            .unwrap_or_default()
    };
    provide_context(super::icon::IconSlotSize(computed(move || match size() {
        ButtonSize::Sm | ButtonSize::Md => crate::IconSize::Sm,
        ButtonSize::Lg => crate::IconSize::Md,
    })));
    let parent_disabled = bar.as_ref().map(|group| group.disabled);
    let disabled = computed(move || {
        props.is_disabled.get()
            || parent_disabled.is_some_and(|p| p.get())
            || input_group.is_some_and(|g| g.disabled.get())
    });
    let lifecycle = OptimisticAction::<()>::new();
    let loading = computed(move || props.is_loading.get() || lifecycle.is_pending());
    let show_spinner = signal(false);
    effect(move || {
        let delayed = lifecycle.is_pending() || props.is_interruptible.get();
        if loading.get() && delayed && !reduce_motion() {
            let task = nsh_core::element::set_timeout(
                std::time::Duration::from_millis(theme::DURATION_MEDIUM_MIN as u64),
                move || show_spinner.set(true),
            );
            cleanup(move || task.cancel());
        } else {
            show_spinner.set(loading.get());
        }
    });
    let icon_only = computed(move || props.is_icon_only.get());
    let enabled = move || {
        !disabled.get()
            && ((!loading.get() && !lifecycle.is_active()) || props.is_interruptible.get())
    };
    let fill = move || {
        if toggle.is_some_and(|state| state.is_pressed()) {
            theme::toggle_pressed()
        } else {
            props.variant.get().fill()
        }
    };
    let destination = computed(move || {
        props
            .href
            .get()
            .filter(|href| super::valid_destination(href))
    });
    let is_link = move || !disabled.get() && destination.get().is_some();
    let has_href = computed(move || enabled() && destination.get().is_some());

    // A button initially mounted busy must expose the empty status region
    // before publishing its first message to assistive technology.
    let announcement_ready = signal(!loading.get_untracked());
    if !announcement_ready.get_untracked() {
        spawn(async move {
            next_frame().await;
            announcement_ready.set(true);
        });
    }

    let standalone = bar.is_none();
    let stop = bar.as_ref().map(|g| g.focus.tab_stop());
    let handle = bar
        .as_ref()
        .map_or_else(element_ref, |g| g.register(disabled));
    let bar_for_disabled_stop = bar.clone();
    let is_disabled_group_stop = computed(move || {
        disabled.get()
            && bar_for_disabled_stop
                .as_ref()
                .is_some_and(|g| g.disabled_fallback_stop() == Some(handle))
    });
    let is_toolbar_member = bar.as_ref().is_some_and(|g| g.reaches_disabled);
    // Disabled standalone buttons stay keyboard-focusable (`DisabledTabStop::Focusable`),
    // disabled Toolbar buttons stay arrow-key reachable without extra Tab stops,
    // and a disabled ButtonGroup member only keeps the group's single fallback Tab stop.
    let focusable_disabled = computed(move || {
        disabled.get() && (standalone || is_toolbar_member || is_disabled_group_stop.get())
    });
    let native_disabled = computed(move || disabled.get() && !focusable_disabled.get());
    let pressed_state = computed(move || {
        toggle
            .map(|state| state.checked())
            .or_else(|| parse_aria_pressed(props.aria_pressed.get()))
    });
    let member = bar.as_ref().map(|g| g.focus.clone());
    let connected = bar.as_ref().and_then(|g| g.connected);
    let button_expanded = use_context::<ButtonExpandedContext>();
    let breadcrumb = use_context::<Option<BreadcrumbButtonStyle>>().flatten();
    provide_context(None::<BreadcrumbButtonStyle>);
    let button_press_down = use_context::<Option<ButtonPressDownContext>>()
        .flatten()
        .filter(|context| (context.claim)(handle));
    provide_context(None::<ButtonPressDownContext>);
    let popover_trigger = use_context::<Option<super::popover::PopoverButtonContext>>()
        .flatten()
        .filter(|context| (context.claim)(cx.__host(), handle));
    // Content inside a button cannot claim the surrounding popover's trigger.
    provide_context(None::<super::popover::PopoverButtonContext>);
    let popover_activate = popover_trigger
        .as_ref()
        .and_then(|context| context.activate.clone());
    let focused = signal(false);
    cleanup(move || super::search_handles::clear_focused_opener(handle));
    // Web retags the anchor when href changes. Restore focus in the same
    // commit, yielding to an explicit focus move made by the caller.
    effect(move || {
        has_href.get();
        if os() == Os::Web && focused.get_untracked() && !disabled.get_untracked() {
            handle.focus_back(handle);
        }
    });

    let provider = use_context::<Prop<crate::LinkComponentType>>();
    let router = computed(move || {
        if !is_link() {
            return None;
        }
        let renderer = props.link_as.get().or_else(|| provider.map(|p| p.get()));
        match renderer {
            Some(crate::LinkComponentType::Custom(renderer)) => Some(renderer),
            _ => None,
        }
    });
    let popover_activate = stored(popover_activate);
    let activate =
        move |event: ButtonClickEvent, system: bool, forwarded: Option<Result<(), String>>| {
            if enabled() {
                let action = props.click_action.get_untracked();
                let guards_action = action.is_some();
                if guards_action {
                    lifecycle.begin_dispatch();
                }
                let next_pressed = toggle.map(|state| (state, state.next()));
                let handler = props.click_handler.get_untracked();
                let href = system.then(|| destination.get_untracked()).flatten();
                let popover_activate = popover_activate.get();
                let handled = handler
                    .filter(|_| forwarded.is_none())
                    .map(|handler| event.dispatch_to(&handler));
                if handled.is_none() && forwarded.is_none() {
                    event.seal_action();
                }
                spawn(async move {
                    let result = match handled {
                        Some(handled) => handled.await,
                        None => forwarded.unwrap_or(Ok(())),
                    };
                    if guards_action {
                        lifecycle.end_dispatch();
                    }
                    if let Err(error) = result {
                        cx.emit(ButtonEvent::ActionError(error.into()));
                        return;
                    }
                    if let Some((toggle, next)) = next_pressed {
                        if let Err(error) = toggle.request(next, event.clone()).await {
                            cx.emit(ButtonEvent::ActionError(error.into()));
                        }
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
                        let result = lifecycle.run_action((), action.call(event)).await;
                        if let Err(error) = result {
                            cx.emit(ButtonEvent::ActionError(error.into()));
                        }
                    }
                });
            }
        };

    let routed_sender = stored(None);
    let button_owner = Owner::current();
    let route_handler = move || {
        let sender = routed_sender.get().unwrap_or_else(|| {
            let (tx, mut rx) =
                tokio::sync::mpsc::unbounded_channel::<super::link::RoutedButtonClick>();
            button_owner.run(|| {
                spawn(async move {
                    while let Some(click) = rx.recv().await {
                        activate(click.event, false, click.handled);
                    }
                })
            });
            routed_sender.replace(Some(tx.clone()));
            tx
        });
        super::link::LinkClick::Button {
            sender,
            handler: props.click_handler.get(),
        }
    };
    let toggle_pressed = move || toggle.is_some_and(|state| state.is_pressed());
    let popover_open = popover_trigger.as_ref().map(|context| context.open);
    let popup_open = move || {
        popover_open.is_some_and(|open| open.get())
            || button_expanded.is_some_and(|state| state.0.get())
    };
    let label_width = signal(None::<Points>);
    let cut_label = move || {
        !icon_only.get()
            && props.children.get().is_none()
            && label_width.get().is_some_and(|width| {
                let weight =
                    if breadcrumb.is_some_and(|bc| bc.0.is_current.get()) || toggle_pressed() {
                        600
                    } else {
                        500
                    };
                let font_size = if breadcrumb.is_some_and(|bc| bc.0.supporting.get()) {
                    12
                } else {
                    14
                };
                measure_text(&format!("{weight} {font_size}px system-ui"), &props.label.get()).0
                    > width.0 + 0.5
            })
    };
    let tooltip_open = signal(false);
    let explicit_tooltip = move || {
        props
            .tooltip
            .get()
            .filter(|message| !message.trim().is_empty())
    };
    let tooltip_visible =
        move || tooltip_open.get() && (explicit_tooltip().is_some() || cut_label());

    let content_gap = px(if breadcrumb.is_some() { 4.0 } else { 8.0 });
    let content = move || {
        view()
            .flex_row()
            .items_center()
            .min_w(px(0.0))
            .max_w(relative(1.0))
            .gap(content_gap)
            .style_with(move |s| {
                theme::transition_opacity(s, theme::MotionSpec::FAST).opacity(
                    if show_spinner.get() { 0.0_f32 } else { 1.0 },
                )
            })
            .pointer_events(PointerEvents::None)
            .accessibility_elements_hidden(true)
            .child(when(
                move || props.icon.get().is_some_and(is_renderable),
                move || {
                    NodeContent::place(props.icon, cx.__host(), "icon", move |slot| {
                        slot.size(move || size().icon_size())
                            .flex_shrink_0()
                            .items_center()
                            .justify_center()
                            .pointer_events(PointerEvents::None)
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
                        .gap(content_gap)
                        .child(when(
                            move || props.children.get().is_none(),
                            move || {
                                let visible_label = text(props.label)
                                    .min_w(px(0.0))
                                    .max_w(relative(1.0))
                                    .flex_shrink(1.0_f32)
                                    .truncate()
                                    .on_layout(move |bounds: &Bounds<Points>| {
                                        label_width.set(Some(bounds.size.width));
                                    });
                                if toggle.is_some() {
                                    view()
                                        .flex_col()
                                        .items_center()
                                        .justify_center()
                                        .min_w(px(0.0))
                                        .max_w(relative(1.0))
                                        .flex_shrink(1.0_f32)
                                        .child(visible_label)
                                        .child(
                                            text(props.label)
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .h(px(0.0))
                                                .max_w(relative(1.0))
                                                .overflow_hidden()
                                                .opacity(0.0_f32)
                                                .pointer_events(PointerEvents::None)
                                                .accessibility_elements_hidden(true),
                                        )
                                        .into_element()
                                } else {
                                    visible_label.into_element()
                                }
                            },
                        ))
                        .child(when(
                            move || props.children.get().is_some(),
                            move || {
                                let content_view = view()
                                    .min_w(px(0.0))
                                    .max_w(relative(1.0))
                                    .flex_shrink(1.0_f32)
                                    .overflow_hidden()
                                    .when(breadcrumb.is_some(), |v| v.whitespace_nowrap())
                                    .child(dynamic(move || {
                                        props
                                            .children
                                            .get()
                                            .map(|content| content.render(cx.__host(), "children"))
                                    }));
                                if toggle.is_some() {
                                    view()
                                        .flex_col()
                                        .items_center()
                                        .justify_center()
                                        .min_w(px(0.0))
                                        .max_w(relative(1.0))
                                        .flex_shrink(1.0_f32)
                                        .child(content_view)
                                        .child(when(
                                            move || {
                                                props
                                                    .children
                                                    .get()
                                                    .is_some_and(|c| !c.plain_text().is_empty())
                                            },
                                            move || {
                                                text(move || {
                                                    props
                                                        .children
                                                        .get()
                                                        .map(|c| SharedString::from(c.plain_text()))
                                                        .unwrap_or_default()
                                                })
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .h(px(0.0))
                                                .max_w(relative(1.0))
                                                .overflow_hidden()
                                                .opacity(0.0_f32)
                                                .pointer_events(PointerEvents::None)
                                                .accessibility_elements_hidden(true)
                                            },
                                        ))
                                        .into_element()
                                } else {
                                    content_view.into_element()
                                }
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
            ))
    };

    member
        .map_or_else(view, |group| group.row(handle))
        .element_ref(&handle)
        .role(move || {
            if router.get().is_some() {
                AccessibilityRole::None
            } else if is_link() {
                AccessibilityRole::Link
            } else {
                AccessibilityRole::Button
            }
        })
        .optional_label(move || router.get().is_none().then(|| props.label.get()))
        .optional_accessibility_description(move || {
            let base = explicit_tooltip().filter(|tip| tip.trim() != props.label.get().trim());
            if focusable_disabled.get() {
                interaction::disabled_accessibility_description(true, None, base)
            } else {
                base
            }
        })
        .accessibility_state(move || AccessibilityState {
            busy: loading.get(),
            pressed: pressed_state.get(),
            expanded: button_expanded.map(|state| state.0.get()),
            ..AccessibilityState::default()
        })
        .when_some(popover_trigger, |view, context| {
            let disclosure = context.disclosure;
            view.accessibility_controls(move || {
                disclosure.available.get().then_some(disclosure.target)
            })
            .accessibility_state(move || AccessibilityState {
                busy: loading.get() || disclosure.busy.get(),
                pressed: pressed_state.get(),
                expanded: Some(context.open.get() && disclosure.available.get()),
                has_popup: disclosure.available.get(),
                ..Default::default()
            })
        })
        .__link_href(move || {
            if has_href.get() && router.get().is_none() {
                destination.get()
            } else {
                None
            }
        })
        .focusable(move || {
            router.get().is_none()
                && if standalone {
                    true
                } else if is_toolbar_member {
                    stop.is_none_or(|s| s.get() == Some(handle)) || is_disabled_group_stop.get()
                } else if disabled.get() {
                    focusable_disabled.get()
                } else {
                    stop.is_none_or(|s| s.get() == Some(handle))
                }
        })
        .disabled(move || native_disabled.get())
        .project_data("disabled", move || focusable_disabled.get())
        .project_data("is-pressed-true", move || {
            pressed_state.get() == Some(nsh_core::Checked::True)
        })
        .project_data("is-pressed-false", move || {
            pressed_state.get() == Some(nsh_core::Checked::False)
        })
        .project_data("is-pressed-mixed", move || {
            pressed_state.get() == Some(nsh_core::Checked::Mixed)
        })
        .capture_keys(move || {
            if focusable_disabled.get() {
                interaction::disabled_activation_key_capture()
            } else {
                KeyCapture::None
            }
        })
        .relative()
        .items_center()
        .justify_center()
        .hit_slop(move || {
            use nsh_core::{EdgeInsets, element::idiom, platform::Idiom};
            let extra =
                if enabled() && icon_only.get() && matches!(idiom(), Idiom::Phone | Idiom::Pad) {
                    (44. - size().height().0) / 2.
                } else {
                    0.
                };
            EdgeInsets::all(px(extra))
        })
        .style_with(move |s| {
            let height = if breadcrumb.is_some() {
                px(match size() {
                    ButtonSize::Sm => 24.0,
                    ButtonSize::Md => 28.0,
                    ButtonSize::Lg => 32.0,
                })
            } else {
                size().height()
            };
            theme::transition_surface(s, theme::MotionSpec::FAST)
                .h(height)
                .min_h(height)
        })
        .rounded(move || {
            if breadcrumb.is_some() {
                theme::radius_inner()
            } else {
                theme::radius_element()
            }
        })
        .app_class(move || {
            if let Some(axis) = connected {
                Some(if axis.get() == nsh_core::geometry::Axis::Horizontal {
                    "rounded-none first:rounded-s-[10px] last:rounded-e-[10px] border-s first:border-s-0".into()
                } else {
                    "rounded-none first:rounded-t-[10px] last:rounded-b-[10px] border-t first:border-t-0".into()
                })
            } else if input_group.is_some() {
                Some("rounded-none first:rounded-s-lg last:rounded-e-lg -ms-[1px] first:ms-0".into())
            } else {
                None
            }
        })
        .style_when(
            move || connected.is_some(),
            |s| s.border_color(move || props.variant.get().divider_color()),
        )
        .bg(fill)
        .style_with(move |s| {
            let s = if let Some(bc) = breadcrumb {
                s.text_color(if bc.0.is_current.get() {
                    theme::foreground()
                } else {
                    theme::secondary_foreground()
                })
                .font_weight(if bc.0.is_current.get() {
                    FontWeight::SEMIBOLD
                } else {
                    FontWeight::MEDIUM
                })
            } else {
                let s = match props.variant.get().text_color() {
                    Some(color) => s.text_color(color),
                    None => s,
                };
                s.font_weight(if toggle_pressed() {
                    FontWeight::SEMIBOLD
                } else {
                    FontWeight::MEDIUM
                })
            };
            s
        })
        .text_size(move || {
            px(if breadcrumb.is_some_and(|bc| bc.0.supporting.get()) {
                12.0
            } else {
                14.0
            })
        })
        .line_height(LineHeight::Points(px(20.0)))
        .no_underline()
        .cursor(Cursor::Default)
        .style_with(move |s| {
            let s = if icon_only.get() {
                let side = size().height();
                let s = s.size(side).min_w(side).flex_shrink_0();
                match props.width.get() {
                    Some(width) => s.w(Length::from(width)),
                    None => s,
                }
            } else {
                let s = s
                    .w(props.width.get().map_or(Length::Auto, Length::from))
                    .min_w(px(0.0))
                    .max_w(relative(1.0))
                    .px(px(if breadcrumb.is_some() { 4.0 } else { 12.0 }));
                if input_group.is_some() {
                    s.flex_shrink_0()
                } else {
                    s.flex_shrink(1.0_f32)
                }
            };
            if connected.is_none() {
                props.elevation.get().style(s)
            } else {
                s
            }
        })
        .style_when(enabled, |s| s.cursor_pointer())
        .hover(move |s| {
            let s = s.bg(move || {
                if enabled() {
                    theme::button_hover(fill())
                } else {
                    fill()
                }
            });
            if breadcrumb.is_some() {
                s.text_color(move || {
                    if enabled() {
                        theme::foreground()
                    } else {
                        theme::secondary_foreground()
                    }
                })
            } else {
                s
            }
        })
        .active(move |s| {
            s.bg(move || {
                if enabled() {
                    theme::button_pressed(fill())
                } else {
                    fill()
                }
            })
            .scale(move || {
                if enabled() && connected.is_none() && !popup_open() && !reduce_motion() {
                    interaction::PRESS_SCALE_FACTOR
                } else {
                    1.0
                }
            })
        })
        .focus_visible(move |s| {
            interaction::focus_ring_style(
                s,
                match props.variant.get() {
                    ButtonVariant::Destructive => FocusRingTone::Danger,
                    _ => FocusRingTone::Accent,
                },
            )
        })
        .disabled_style(|s| s.opacity(0.5))
        .style_when(disabled, |s| s.opacity(0.5))
        .on_focus(move || {
            focused.set(true);
            super::search_handles::note_focused_opener(handle);
        })
        .on_blur(move || {
            focused.set(false);
            super::search_handles::clear_focused_opener(handle);
        })
        .when_some(button_press_down, |view, handler| {
            let down = handler.on_down;
            let drag_end = handler.on_drag_end;
            view.on_press_down(move |press: &PressEvent| {
                if enabled() {
                    down(press);
                }
            })
            .on_touch(move |touch: &nsh_core::TouchEvent| {
                if matches!(
                    touch.phase,
                    nsh_core::TouchPhase::End | nsh_core::TouchPhase::Cancel
                ) {
                    drag_end();
                }
            })
        })
        .on_press(move |press: &PressEvent| {
            if disabled.get_untracked() {
                return;
            }
            if router.get_untracked().is_none() {
                activate(ButtonClickEvent::new(*press), true, None);
            }
        })
        .tooltip(
            tooltip()
                .open(move || Some(tooltip_visible()))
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
                .bg(theme::inverse_surface)
                .text_color(theme::surface)
                .text_size(px(12.0))
                .px(px(8.0))
                .py(px(4.0))
                .child(when(tooltip_visible, move || {
                    text(move || explicit_tooltip().unwrap_or_else(|| props.label.get()))
                })),
        )
        .child(
            crate::visually_hidden(move || {
                if loading.get() && announcement_ready.get() {
                    super::field::local("Loading", "正在加载")
                } else {
                    ""
                }
            })
            .role(AccessibilityRole::Summary)
            .accessibility_live_region(nsh_core::LiveRegion::Polite),
        )
        .child(when(move || router.get().is_none(), content))
        .child(dynamic(move || {
            router.get().map(|renderer| {
                let href = enabled().then(|| destination.get()).flatten();
                let target = props.target.get();
                let rel = super::link::anchor_rel(target.as_deref(), props.rel.get());
                let content = if icon_only.get() {
                    props.icon.get().unwrap_or_default()
                } else {
                    NodeContent::List(vec![
                        props.icon.get().unwrap_or_default(),
                        props
                            .children
                            .get()
                            .unwrap_or_else(|| NodeContent::from(props.label.get())),
                        props.end_content.get().unwrap_or_default(),
                    ])
                };
                view()
                    .opacity(move || if show_spinner.get() { 0_f32 } else { 1. })
                    .child(renderer.render(
                        cx.__host(),
                        "buttonLink".into(),
                        super::link::LinkRenderProps {
                            to: href.clone().map(crate::LinkDestination::Path),
                            href: href.map(crate::LinkDestination::Path),
                            target,
                            rel,
                            label: Some(props.label.get()),
                            children: content,
                            download: None,
                            referrer_policy: None,
                            on_click: enabled().then(route_handler),
                            is_loading: loading.get(),
                            is_disabled: !enabled(),
                            is_external_link: false,
                            new_tab_label: None,
                            has_underline: false,
                            is_standalone: false,
                            tooltip: props.tooltip.get(),
                            text_type: crate::LinkTextType::default(),
                            display: crate::TextDisplay::Inline,
                            max_lines: 0,
                            color: Some(crate::TextColor::Inherit.into()),
                            size: None,
                            weight: None,
                        },
                    ))
            })
        }))
        .child(when(loading, move || {
            view()
                .absolute()
                .inset_0()
                .items_center()
                .justify_center()
                .pointer_events(PointerEvents::None)
                .accessibility_elements_hidden(true)
                .style_with(move |s| theme::fade_enter_style(s, show_spinner.get()))
                .child(
                    super::spinner::spinner()
                        .size(super::spinner::SpinnerSize::Sm)
                        .shade(super::spinner::SpinnerShade::Inherit)
                        .accessibility_elements_hidden(true)
                        .self_center(),
                )
        }))
}

fn is_renderable(content: NodeContent) -> bool {
    match content {
        NodeContent::Empty | NodeContent::Bool(_) => false,
        NodeContent::Text(value) => !value.is_empty(),
        _ => true,
    }
}

/// An action that remains discoverable by keyboard while it is unavailable.
#[derive(Clone, Copy)]
pub(crate) struct FocusableButton {
    pub button: ElementRef,
    pub disabled_stop: ElementRef,
}

impl FocusableButton {
    pub fn new() -> Self {
        Self::from_ref(element_ref())
    }

    pub fn from_ref(button: ElementRef) -> Self {
        Self {
            button,
            disabled_stop: element_ref(),
        }
    }

    pub fn target(self, disabled: bool) -> ElementRef {
        if disabled && os() == Os::MacOs {
            self.disabled_stop
        } else {
            self.button
        }
    }

    pub fn wrap(
        self,
        button: ButtonElement,
        disabled: impl Fn() -> bool + Copy + 'static,
        activate: impl Fn() + 'static,
    ) -> AnyElement {
        let button = button.element_ref(&self.button).on_click(move || {
            if !disabled() {
                activate()
            }
        });
        self.scope(disabled, |state| button.is_disabled(state).into_element())
            .into_element()
    }

    pub fn wrap_trigger(self, trigger: View, disabled: impl Fn() -> bool + Copy + 'static) -> View {
        self.scope(disabled, |state| {
            trigger
                .element_ref(&self.button)
                .disabled(state)
                .into_element()
        })
        .flex_1()
    }

    fn scope(
        self,
        disabled: impl Fn() -> bool + Copy + 'static,
        make: impl FnOnce(Prop<bool>) -> AnyElement,
    ) -> View {
        let state = Prop::bind(move || os() != Os::Web && disabled());
        let content = make(state);
        match os() {
            // The Web button inherits the group's disabled state and keeps its Tab stop.
            Os::Web => view()
                .role(move || {
                    if disabled() {
                        AccessibilityRole::Group
                    } else {
                        AccessibilityRole::None
                    }
                })
                .disabled(disabled)
                .disabled_style(|s| s.opacity(0.5))
                .child(content),
            Os::MacOs => {
                // AppKit uses two key views for the same action. Transfer keyboard focus
                // when a controlled update swaps the active key view under the user.
                let inside = stored(false);
                self.disabled_stop.on_focus_in(move || {
                    inside.replace(true);
                });
                self.disabled_stop.on_focus_out(move || {
                    inside.replace(false);
                });
                effect(move || {
                    let stop = self.target(disabled());
                    if inside.get() {
                        after_answer(move || stop.focus());
                    }
                });
                view()
                    .element_ref(&self.disabled_stop)
                    .focusable(disabled)
                    .focus_visible(|s| s.outline(px(2.)).outline_color(theme::focus))
                    .on_focus(move || self.button.set_accessibility_focus())
                    .child(content)
            }
            _ => view().child(content),
        }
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
            Self::Custom(name) => nsh_core::element::tokens()
                .color(&format!("astryx-button-{name}-background"))
                .unwrap_or(AdaptiveColor::TRANSPARENT),
        }
    }

    fn divider_color(self) -> AdaptiveColor {
        match self {
            Self::Primary => theme::on_accent(),
            Self::Secondary | Self::Ghost | Self::Destructive | Self::Custom(_) => {
                theme::button_group_secondary_divider()
            }
        }
    }

    fn text_color(self) -> Option<AdaptiveColor> {
        match self {
            Self::Primary => Some(theme::on_accent()),
            Self::Destructive => Some(theme::on_danger_muted()),
            Self::Secondary | Self::Ghost => {
                (!theme::inherits_surface_foreground()).then(theme::foreground)
            }
            Self::Custom(name) => nsh_core::element::tokens()
                .color(&format!("astryx-button-{name}-foreground"))
                .or_else(|| (!theme::inherits_surface_foreground()).then(theme::foreground)),
        }
    }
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
