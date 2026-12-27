use super::{
    button::ButtonElevation,
    content_renderer::ContentRenderer,
    dropdown_menu::{DropdownMenuTriggerAction, DropdownMenuTriggerRef},
    field::{effective_rtl, local},
    interaction::{self, FocusRingTone},
};
use crate::{NodeContent, SpacingStep, theme};
use nsh_core::element::{JsHost, JsIn, JsKind, JsOwned, JsValue, NodeRef, PropError, TsTypes};
use nsh_core::{
    TouchEvent, TouchPhase,
    overlay::OverlayAnchor,
    prelude::*,
};
use crate::CallbackProp;
use std::rc::Rc;

type ResolvedAnchorSlot = Rc<std::cell::RefCell<Option<(NodeRef, Option<CallbackProp>)>>>;

struct AnchorResolve {
    source: super::node_content::RetainedJsValue,
    slot: ResolvedAnchorSlot,
}

fn extract_anchor_target(target: JsIn<'_>) -> Option<(NodeRef, Option<CallbackProp>)> {
    if matches!(target.kind(), JsKind::Null | JsKind::Undefined) {
        return None;
    }
    let node = NodeRef::from_js(target).ok()?;
    let focus_cb = if let Ok(method) = target.field("focus")
        && method.get().kind() == JsKind::Function
        && let Ok(retained) = super::node_content::retain_js_value(target)
        && let Ok(receiver) = retained.to_js(target.host())
        && let Ok(bound) = super::js_method::invoke(method.get(), "bind", vec![receiver])
    {
        CallbackProp::from_js(bound.get()).ok()
    } else {
        None
    };
    Some((node, focus_cb))
}

impl JsValue for AnchorResolve {
    fn ts_type(_: &mut TsTypes) -> String {
        "void".into()
    }
    fn from_js(v: JsIn<'_>) -> Result<Self, PropError> {
        Err(v.expected("an anchor resolution"))
    }
    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        if let Ok(root) = self.source.to_js(host) {
            let target = if let Ok(current) = root.get().field("current")
                && !matches!(current.get().kind(), JsKind::Undefined)
            {
                current
            } else {
                root
            };
            *self.slot.borrow_mut() = extract_anchor_target(target.get());
        }
        Ok(JsOwned::new(host, host.undefined()))
    }
}

#[derive(Clone)]
struct DeferredAnchor {
    source: super::node_content::RetainedJsValue,
    trigger: CallbackProp<AnchorResolve>,
}

/// External anchor reference for sibling-mode `Popover` anchoring (`ViewRef` or `{ current: ViewRef | null }`).
#[derive(Clone)]
pub struct PopoverAnchorRef {
    pub node: Option<NodeRef>,
    focus_cb: Option<CallbackProp>,
    deferred: Option<DeferredAnchor>,
}

impl PartialEq for PopoverAnchorRef {
    fn eq(&self, other: &Self) -> bool {
        self.node == other.node
            && self.focus_cb == other.focus_cb
            && match (&self.deferred, &other.deferred) {
                (Some(a), Some(b)) => a.source == b.source,
                (None, None) => true,
                _ => false,
            }
    }
}

impl std::fmt::Debug for PopoverAnchorRef {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PopoverAnchorRef")
            .field("node", &self.node)
            .field("has_deferred", &self.deferred.is_some())
            .finish()
    }
}

impl PopoverAnchorRef {
    fn focus(&self) {
        if let Some(cb) = self.focus_cb.clone() {
            spawn(async move {
                let _ = cb.call(()).await;
            });
        }
    }

    fn resolve_later(&self, out: Signal<Option<(NodeRef, Option<CallbackProp>)>>) {
        if let Some(deferred) = self.deferred.clone() {
            spawn(async move {
                let slot: ResolvedAnchorSlot = Rc::new(std::cell::RefCell::new(None));
                let _ = deferred
                    .trigger
                    .call(AnchorResolve {
                        source: deferred.source,
                        slot: slot.clone(),
                    })
                    .await;
                let resolved = slot.borrow_mut().take();
                let _ = out.try_set(resolved);
            });
        }
    }
}

impl From<NodeRef> for PopoverAnchorRef {
    fn from(node: NodeRef) -> Self {
        Self {
            node: Some(node),
            focus_cb: None,
            deferred: None,
        }
    }
}

impl JsValue for PopoverAnchorRef {
    fn ts_type(_: &mut TsTypes) -> String {
        "{ current: ViewRef | null } | ViewRef".into()
    }
    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        let is_ref_box = value
            .field("current")
            .is_ok_and(|c| !matches!(c.get().kind(), JsKind::Undefined));
        let deferred = if is_ref_box {
            let source = super::node_content::retain_js_value(value)?;
            let dispatch = JsOwned::new(value.host(), value.host().new_function(Box::new(|| {}))?);
            let trigger = CallbackProp::from_js(dispatch.get())?;
            Some(DeferredAnchor { source, trigger })
        } else {
            None
        };
        let target = if is_ref_box {
            value.field("current")?
        } else {
            super::node_content::retain_js_value(value)?.to_js(value.host())?
        };
        if let Some((node, focus_cb)) = extract_anchor_target(target.get()) {
            Ok(Self {
                node: Some(node),
                focus_cb,
                deferred,
            })
        } else {
            Ok(Self {
                node: None,
                focus_cb: None,
                deferred,
            })
        }
    }
    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        match self.node {
            Some(node) => node.to_js(host),
            None => Option::<NodeRef>::None.to_js(host),
        }
    }
}

/// Internal wiring for this library's button, independent of platform key bubbling.
#[derive(Clone)]
pub(crate) struct PopoverButtonContext {
    pub claim: Rc<dyn Fn(nsh_core::NodeId, ElementRef) -> bool>,
    pub activate: Option<Rc<dyn Fn()>>,
    pub disclosure: PopoverDisclosure,
    pub open: Memo<bool>,
}

/// A field may disclose a list inside the panel and temporarily become read-only.
#[derive(Clone, Copy)]
pub(crate) struct PopoverDisclosure {
    pub target: ElementRef,
    pub available: Memo<bool>,
    pub busy: Memo<bool>,
}

/// Logical placement, mirrored with the current writing direction.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum LayerPlacement {
    Above,
    #[default]
    Below,
    Start,
    End,
    /// Compatibility spelling of above.
    Top,
    /// Compatibility spelling of below.
    Bottom,
    /// Physical-side compatibility spelling.
    Left,
    /// Physical-side compatibility spelling.
    Right,
}
impl LayerPlacement {
    pub(crate) fn physical(self, rtl: bool) -> Placement {
        match self {
            Self::Above | Self::Top => Placement::Top,
            Self::Below | Self::Bottom => Placement::Bottom,
            Self::Start if rtl => Placement::Right,
            Self::End if rtl => Placement::Left,
            Self::Start | Self::Left => Placement::Left,
            Self::End | Self::Right => Placement::Right,
        }
    }

    pub(crate) fn motion(self, rtl: bool) -> theme::LayerMotionPlacement {
        match self {
            Self::Above | Self::Top => theme::LayerMotionPlacement::Above,
            Self::Below | Self::Bottom => theme::LayerMotionPlacement::Below,
            Self::Start => theme::LayerMotionPlacement::Start,
            Self::End => theme::LayerMotionPlacement::End,
            Self::Left => {
                if rtl {
                    theme::LayerMotionPlacement::End
                } else {
                    theme::LayerMotionPlacement::Start
                }
            }
            Self::Right => {
                if rtl {
                    theme::LayerMotionPlacement::Start
                } else {
                    theme::LayerMotionPlacement::End
                }
            }
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PopoverRole {
    #[default]
    Dialog,
    None,
}

pub(crate) fn compact_touch_viewport() -> bool {
    !is_desktop() && (window().width.0 < 768. || window().height.0 < 500.)
}

pub(crate) fn latched_sheet_open(
    open: impl Fn() -> bool + Copy + 'static,
    presentation: impl Fn() -> PopoverPresentation + Copy + 'static,
) -> Memo<bool> {
    let requested = move || match presentation() {
        PopoverPresentation::Popover => false,
        PopoverPresentation::BottomSheet => true,
        PopoverPresentation::Adaptive => compact_touch_viewport(),
    };
    let held = signal(None::<bool>);
    effect(move || {
        if open() {
            if held.get_untracked().is_none() {
                held.set(Some(requested()));
            }
        } else {
            held.set(None);
        }
    });
    computed(move || held.get().unwrap_or_else(requested))
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PopoverPresentation {
    #[default]
    Popover,
    #[prop(rename = "bottom-sheet")]
    BottomSheet,
    Adaptive,
}

/// Explicit trigger wiring passed to function-valued Popover children.
#[derive(Debug, Clone, PartialEq)]
pub struct PopoverTriggerRenderProps {
    /// Attach to the actual custom control; Rust renderers can attach an ElementRef.
    pub trigger_ref: DropdownMenuTriggerRef,
    /// Forward the click snapshot to toggle; a cancelled click does not toggle.
    pub on_click: DropdownMenuTriggerAction,
    /// Whether the associated panel is currently open.
    pub aria_expanded: bool,
    /// The native panel identifier; native accessibility uses its ElementRef relation.
    pub aria_controls: SharedString,
}
impl JsValue for PopoverTriggerRenderProps {
    fn ts_type(types: &mut TsTypes) -> String {
        types.declare("PopoverTriggerRenderProps", |types| format!(
            "export interface PopoverTriggerRenderProps {{ ref: (node: ViewRef | null) => void; onClick: {}; 'aria-haspopup': 'dialog'; 'aria-expanded': boolean; 'aria-controls': string; }}",
            <DropdownMenuTriggerAction as JsValue>::ts_type(types),
        ))
    }
    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        Err(value.expected("the trigger props supplied to Popover children"))
    }
    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        let object = JsOwned::new(host, host.new_object()?);
        for (key, value) in [
            ("ref", self.trigger_ref.to_js(host)?),
            ("onClick", self.on_click.to_js(host)?),
            ("aria-haspopup", SharedString::from("dialog").to_js(host)?),
            ("aria-expanded", self.aria_expanded.to_js(host)?),
            ("aria-controls", self.aria_controls.to_js(host)?),
        ] {
            host.set_field(object.get().raw(), key, value.into_raw())?;
        }
        Ok(object)
    }
}

/// Native trigger renderer whose closure owns its own reactive state updates.
#[doc(hidden)]
#[derive(Clone)]
pub struct StablePopoverTrigger(Rc<dyn Fn(&PopoverTriggerRenderProps) -> AnyElement>);
impl StablePopoverTrigger {
    fn render(&self, props: &PopoverTriggerRenderProps) -> AnyElement {
        (self.0)(props)
    }
}
impl std::fmt::Debug for StablePopoverTrigger {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("StablePopoverTrigger")
    }
}
impl PartialEq for StablePopoverTrigger {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

/// Ordinary trigger content or a renderer that receives explicit trigger wiring.
#[derive(Debug, Clone, PartialEq)]
pub enum PopoverChildren {
    /// A trigger node, or popup content when using the compatibility trigger prop.
    Content(NodeContent),
    /// A Rust trigger renderer; JavaScript functions use the same render contract.
    Trigger(ContentRenderer<PopoverTriggerRenderProps>),
    /// A native trigger renderer whose closure tracks its own reactive trigger state.
    #[doc(hidden)]
    StableTrigger(StablePopoverTrigger),
}
impl PopoverChildren {
    /// Render a native trigger with the supplied reference, click handler and state.
    pub fn render<E: IntoElement>(
        render: impl Fn(&PopoverTriggerRenderProps) -> E + 'static,
    ) -> Self {
        Self::Trigger(ContentRenderer::new(render))
    }
    pub(crate) fn render_stable<E: IntoElement>(
        render: impl Fn(&PopoverTriggerRenderProps) -> E + 'static,
    ) -> Self {
        Self::StableTrigger(StablePopoverTrigger(Rc::new(move |props| {
            render(props).into_element()
        })))
    }
    fn content(&self) -> Option<NodeContent> {
        match self {
            Self::Content(content) => Some(content.clone()),
            Self::Trigger(_) | Self::StableTrigger(_) => None,
        }
    }
    fn is_function(&self) -> bool {
        match self {
            Self::Content(content) => content.is_function(),
            Self::Trigger(_) | Self::StableTrigger(_) => true,
        }
    }
}
impl From<NodeContent> for PopoverChildren {
    fn from(content: NodeContent) -> Self {
        Self::Content(content)
    }
}
impl From<NodeContent> for Option<PopoverChildren> {
    fn from(content: NodeContent) -> Self {
        Some(content.into())
    }
}
impl JsValue for PopoverChildren {
    fn ts_type(types: &mut TsTypes) -> String {
        format!(
            "Exclude<JSX.Element, (...args: any[]) => unknown> | ((props: {}) => JSX.Element)",
            PopoverTriggerRenderProps::ts_type(types),
        )
    }
    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        if value.kind() == JsKind::Function {
            ContentRenderer::from_js(value).map(Self::Trigger)
        } else {
            NodeContent::from_js(value).map(Self::Content)
        }
    }
    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        match self {
            Self::Content(content) => content.to_js(host),
            Self::Trigger(renderer) => renderer.to_js(host),
            Self::StableTrigger(_) => Err(PropError(
                "Native renderers cannot be exported as JavaScript".into(),
            )),
        }
    }
}

/// Properties shared by the Rust and TSX Popover.
#[derive(Debug, Clone, PartialEq, Props)]
pub struct PopoverProps {
    /// Popup content. With this prop, children are the trigger.
    pub content: Prop<Option<NodeContent>>,
    /// Compatibility trigger slot; when used without content, children are the popup.
    pub trigger: Prop<Option<NodeContent>>,
    /// Accessible name for the dialog panel.
    pub label: Prop<Option<SharedString>>,
    /// Controlled visibility, taking precedence over open.
    pub is_open: Prop<Option<bool>>,
    /// Compatibility alias for isOpen.
    pub open: Prop<Option<bool>>,
    /// Initial uncontrolled visibility.
    #[prop(default)]
    pub default_open: Prop<bool>,
    /// Whether activating the trigger can change visibility.
    #[prop(default = true)]
    pub is_enabled: Prop<bool>,
    /// Logical side of the trigger used by an anchored panel.
    #[prop(default)]
    pub placement: Prop<LayerPlacement>,
    /// Alignment along the trigger, overriding the align alias.
    pub alignment: Prop<Option<Align>>,
    /// Compatibility alias for alignment.
    #[prop(default = Align::Start)]
    pub align: Prop<Align>,
    /// Content width, with the trigger width as its minimum by default.
    pub width: Prop<Option<DefiniteLength>>,
    /// Shared spacing scale, default 3 (12 points).
    pub padding: Prop<Option<SpacingStep>>,
    /// Dialog by default; none lets content supply its own role.
    #[prop(default)]
    pub role: Prop<PopoverRole>,
    /// Isolate a dialog-style popover from the rest of the window.
    #[prop(default = true)]
    pub is_modal: Prop<bool>,
    /// Anchored popover, bottom sheet, or a choice based on the touch viewport.
    #[prop(default)]
    pub presentation: Prop<PopoverPresentation>,
    /// Move focus into an anchored dialog when it opens.
    pub has_auto_focus: Prop<Option<bool>>,
    /// Compatibility alias for hasAutoFocus.
    #[prop(default = true)]
    pub auto_focus: Prop<bool>,
    /// Allow Escape or platform cancel to request closing.
    pub has_escape_dismiss: Prop<Option<bool>>,
    /// Compatibility alias for hasEscapeDismiss.
    #[prop(default = true)]
    pub close_on_escape: Prop<bool>,
    /// Allow a press outside the panel to request closing.
    pub has_light_dismiss: Prop<Option<bool>>,
    /// Compatibility alias for hasLightDismiss.
    #[prop(default = true)]
    pub close_on_press_outside: Prop<bool>,
    /// Include the fallback close control, shown on keyboard focus.
    #[prop(default = true)]
    pub has_close_button: Prop<bool>,
    /// Accessible name of the fallback close control.
    pub close_button_label: Prop<Option<SharedString>>,
    /// External element reference for sibling-mode anchoring without wrapping a trigger.
    pub anchor_ref: Prop<Option<PopoverAnchorRef>>,
    /// Trigger node or function receiving PopoverTriggerRenderProps; panel content in legacy mode.
    pub children: Prop<Option<PopoverChildren>>,
}

/// Visibility requests and lifecycle notifications for a Popover.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PopoverEvent {
    /// The trigger, an outside press, or a platform cancel requested a change.
    #[args(event)]
    OpenChange(bool),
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

#[derive(Clone, Copy)]
struct AutomaticTriggerContext {
    anchor: ElementRef,
    panel: ElementRef,
    width: Signal<Points>,
    name: Signal<Option<SharedString>>,
}
#[derive(Debug, Clone, PartialEq, Props)]
struct AutomaticTriggerProps {
    content: Prop<Option<Slot>>,
    is_open: Prop<bool>,
    is_enabled: Prop<bool>,
}
#[derive(Debug, Clone, PartialEq, Event)]
enum AutomaticTriggerEvent {
    Activate,
}
#[component]
fn AutomaticTrigger(
    props: AutomaticTriggerProps,
    cx: Scope<AutomaticTriggerEvent>,
) -> impl IntoElement {
    let target = use_context::<AutomaticTriggerContext>().expect("popover trigger context");
    props.content.place(move |control| {
        control
            .element_ref(&target.anchor)
            .accessibility_controls(Some(target.panel))
            .accessibility_state(move || AccessibilityState {
                expanded: Some(props.is_open.get()),
                has_popup: true,
                ..Default::default()
            })
            .on_layout(move |bounds: &Bounds<Points>| {
                target.width.set(bounds.size.width);
                spawn(async move {
                    target
                        .name
                        .set(Some(target.anchor.text_content().await.into()));
                });
            })
            .on_press(move || {
                if props.is_enabled.get_untracked() {
                    cx.emit(AutomaticTriggerEvent::Activate);
                }
            })
    })
}

/// An Astryx Neutral panel anchored to a button.
#[component]
pub fn Popover(props: PopoverProps, cx: Scope<PopoverEvent>) -> impl IntoElement {
    let children = Prop::bind(move || props.children.get().and_then(|value| value.content()));
    let own_open = signal(props.default_open.get_untracked());
    let controlled = move || props.is_open.get().or_else(|| props.open.get());
    let open = move || controlled().unwrap_or_else(|| own_open.get());
    let legacy = move || props.content.get().is_none() && props.trigger.get().is_some();
    let legacy_trigger = move || {
        props.trigger.get().is_some()
            && (props.content.get().is_none() || props.children.get().is_none())
    };
    let explicit_trigger = move || {
        !legacy_trigger()
            && props
                .children
                .get()
                .is_some_and(|content| content.is_function())
    };
    let light_dismiss = move || {
        props
            .has_light_dismiss
            .get()
            .unwrap_or_else(|| props.close_on_press_outside.get())
    };
    let escape_dismiss = move || {
        props
            .has_escape_dismiss
            .get()
            .unwrap_or_else(|| props.close_on_escape.get())
            || light_dismiss()
    };
    let late_anchor = signal(None::<(NodeRef, Option<CallbackProp>)>);
    effect(move || {
        let is_open = open();
        let ext = props.anchor_ref.get();
        match ext {
            Some(ref a) if a.node.is_some() => {
                late_anchor.set(None);
            }
            Some(a) if is_open && a.deferred.is_some() => {
                after_answer(move || {
                    a.resolve_later(late_anchor);
                });
            }
            None => {
                late_anchor.set(None);
            }
            _ => {}
        }
    });
    let resolved_anchor_node = move || {
        props
            .anchor_ref
            .get()
            .and_then(|a| a.node)
            .or_else(|| late_anchor.get().map(|(n, _)| n))
    };
    let shown = move || {
        open()
            && (resolved_anchor_node().is_some()
                || props.trigger.get().is_some()
                || props.children.get().is_some())
    };
    let modal_panel = move || props.is_modal.get() && props.role.get() == PopoverRole::Dialog;
    let request = move |next, _reason: PopoverReason| {
        cx.emit(PopoverEvent::OpenChange(next));
        if untracked(controlled).is_none() {
            own_open.set(next);
        }
    };
    let sheet_mode = latched_sheet_open(open, move || props.presentation.get());
    let sheet = move || sheet_mode.get();
    let presence = theme::LayerPresence::new(
        move || shown() && !sheet(),
        theme::DURATION_EXIT,
        false,
    );
    let trigger_width = signal(px(0.));
    let trigger_text = signal(None::<SharedString>);
    let anchor = element_ref();
    let trigger_ref = DropdownMenuTriggerRef::new();
    let panel_id = stored(SharedString::from(format!(
        "astryx-popover-{}",
        cx.__host()
    )));
    let panel = element_ref();
    provide_context(AutomaticTriggerContext {
        anchor,
        panel,
        width: trigger_width,
        name: trigger_text,
    });
    let automatic_focus = stored(None::<crate::CallbackProp>);
    let native_trigger = stored(None::<ElementRef>);
    let return_to_trigger = stored(false);
    let restore_trigger = move || {
        if return_to_trigger.get()
            && let Some(target) = native_trigger.get()
            && target.node().is_some()
        {
            return_to_trigger.replace(false);
            target.focus_back(panel);
        }
    };
    let trigger_bounds = stored(None::<Bounds<Points>>);
    let touch_start = stored(None::<(u32, Point<Points>)>);
    let focus_inside = stored(false);
    let disclosure = use_context::<Option<PopoverDisclosure>>()
        .flatten()
        .unwrap_or_else(|| PopoverDisclosure {
            target: panel,
            available: computed(|| true),
            busy: computed(|| false),
        });
    provide_context(None::<PopoverDisclosure>);
    panel.on_focus_in(move || {
        focus_inside.replace(true);
    });
    panel.on_focus_out(move || {
        focus_inside.replace(false);
    });

    let was_shown = stored(false);
    let generation = stored(0_u64);
    let probing_focus = signal(false);
    let restore_ref = trigger_ref.clone();
    effect(move || {
        let is_shown = shown();
        match (was_shown.replace(is_shown), is_shown) {
            (false, true) => {
                return_to_trigger.replace(false);
                let opening = generation.get();
                let wants_auto_focus = props
                    .has_auto_focus
                    .get_untracked()
                    .unwrap_or_else(|| props.auto_focus.get_untracked())
                    && props.role.get_untracked() == PopoverRole::Dialog
                    && !untracked(sheet);
                if wants_auto_focus {
                    probing_focus.set(true);
                }
                after_answer(move || {
                    if generation.get() != opening {
                        probing_focus.set(false);
                        return;
                    }
                    if wants_auto_focus {
                        // Focus the first focusable caller content control (skipping the
                        // sr-only fallback close button); if none exists, the sentinel
                        // redirects focus to the panel itself.
                        panel.focus_past(None, true);
                        after_answer(move || {
                            if generation.get() == opening {
                                probing_focus.set(false);
                            }
                        });
                    }
                    cx.emit(PopoverEvent::Open);
                });
            }
            (true, false) => {
                probing_focus.set(false);
                generation.replace(generation.get().wrapping_add(1));
                if focus_inside.get() {
                    if native_trigger.get().is_some() {
                        // A controlled TSX children getter may replace the trigger
                        // in a later mount batch of the same visibility change.
                        return_to_trigger.replace(true);
                        after_answer(restore_trigger);
                    } else if untracked(explicit_trigger) {
                        restore_ref.restore(panel);
                    } else if automatic_focus.get().is_some() {
                        after_answer(move || {
                            if let Some(focus) = automatic_focus.get() {
                                spawn(async move {
                                    let _ = focus.call(()).await;
                                });
                            }
                        });
                    } else if anchor.node().is_some() {
                        anchor.focus_back(panel);
                    } else if let Some(ext) = props.anchor_ref.get_untracked()
                        && ext.focus_cb.is_some()
                    {
                        after_answer(move || ext.focus());
                    } else if let Some((_, Some(cb))) = late_anchor.get_untracked() {
                        after_answer(move || {
                            let cb = cb.clone();
                            spawn(async move {
                                let _ = cb.call(()).await;
                            });
                        });
                    }
                }
                after_answer(move || cx.emit(PopoverEvent::Close));
            }
            _ => {}
        }
    });

    let desktop = is_desktop();
    let trigger_open = computed(open);
    let explicit_target = stored(trigger_ref.clone());
    let provide_button_context = move |native: bool| {
        let claim = Rc::new(move |host, handle| {
            fn contains_host(content: NodeContent, host: nsh_core::NodeId) -> bool {
                match content {
                    NodeContent::List(children) => children
                        .into_iter()
                        .any(|content| contains_host(content, host)),
                    content => content.node_id() == Some(host),
                }
            }
            let is_trigger = native
                || (untracked(explicit_trigger) && explicit_target.get().node_id() == Some(host))
                || (!untracked(explicit_trigger)
                    && (if untracked(legacy_trigger) {
                        props.trigger.get_untracked()
                    } else {
                        children.get_untracked()
                    })
                    .is_some_and(|content| contains_host(content, host)));
            if !is_trigger {
                return false;
            }
            // A TSX children getter can mount a replacement before its old
            // Button is disposed. The JS node id identifies the new trigger.
            if native && native_trigger.get().is_some() {
                return false;
            }
            native_trigger.replace(Some(handle));
            if return_to_trigger.get() {
                after_answer(restore_trigger);
            }
            cleanup(move || {
                native_trigger.try_with(|current| {
                    if *current == Some(handle) {
                        *current = None;
                    }
                });
            });
            true
        });
        provide_context(Some(PopoverButtonContext {
            claim,
            activate: Some(Rc::new(move || {
                if !untracked(explicit_trigger) && props.is_enabled.get_untracked() {
                    request(!untracked(open), PopoverReason::TriggerPress);
                }
            }) as Rc<dyn Fn()>),
            disclosure,
            open: trigger_open,
        }));
    };
    provide_button_context(false);
    let explicit_action = DropdownMenuTriggerAction::new(move |_| {
        if props.is_enabled.get_untracked() {
            request(!untracked(open), PopoverReason::TriggerPress);
        }
    });
    let bind_trigger = move |trigger: View| {
        trigger
            .element_ref(&anchor)
            .on_layout(move |bounds: &Bounds<Points>| {
                trigger_width.set(bounds.size.width);
                spawn(async move {
                    trigger_text.set(Some(anchor.text_content().await.into()));
                    trigger_bounds.replace(anchor.measure().await.map(|measurement| Bounds {
                        origin: measurement.page,
                        size: measurement.frame.size,
                    }));
                });
            })
            .accessibility_controls(move || disclosure.available.get().then_some(disclosure.target))
            .accessibility_state(move || AccessibilityState {
                expanded: Some(open() && disclosure.available.get()),
                has_popup: disclosure.available.get(),
                busy: disclosure.busy.get(),
                ..Default::default()
            })
    };
    let render_automatic = move |content: Prop<Option<NodeContent>>, key: &'static str| {
        dynamic(move || {
            let Some(content) = content.get() else {
                return view().into_element();
            };
            if !matches!(&content, NodeContent::Script(_)) {
                provide_button_context(true);
            }
            if matches!(
                &content,
                NodeContent::Script(_) | NodeContent::Native(_) | NodeContent::List(_)
            ) {
                automatic_focus.replace(content.focus_callback());
                bind_trigger(view().child(content.render(cx.__host(), key)))
                    .on_touch(move |event: &TouchEvent| {
                        if native_trigger.get().is_some() {
                            return;
                        }
                        let Some(point) = event.points.iter().find(|point| point.changed) else {
                            return;
                        };
                        match event.phase {
                            TouchPhase::Start => {
                                touch_start.replace(Some((point.id, point.page)));
                            }
                            TouchPhase::Move => {
                                if let Some((id, start)) = touch_start.get() {
                                    if id == point.id
                                        && ((point.page.x.0 - start.x.0).abs() > 8.
                                            || (point.page.y.0 - start.y.0).abs() > 8.)
                                    {
                                        touch_start.replace(None);
                                    }
                                }
                            }
                            TouchPhase::Cancel => {
                                touch_start.replace(None);
                            }
                            TouchPhase::End => {
                                if let Some((id, start)) = touch_start.replace(None) {
                                    if id == point.id
                                        && (point.page.x.0 - start.x.0).abs() <= 8.
                                        && (point.page.y.0 - start.y.0).abs() <= 8.
                                        && trigger_bounds
                                            .get()
                                            .is_none_or(|bounds| bounds.contains(&point.page))
                                        && props.is_enabled.get_untracked()
                                    {
                                        request(!untracked(open), PopoverReason::TriggerPress);
                                    }
                                }
                            }
                        }
                    })
                    .on_key_down(move |event: &KeyEvent| {
                        if !event.repeat
                            && native_trigger.get().is_none()
                            && !event.default_prevented
                            && matches!(event.key.as_ref(), "Enter" | " ")
                            && props.is_enabled.get_untracked()
                        {
                            request(!untracked(open), PopoverReason::TriggerPress);
                        }
                    })
                    .into_element()
            } else {
                automatic_focus.replace(None);
                automatic_trigger()
                    .content(content.render(cx.__host(), key))
                    .is_open(open)
                    .is_enabled(props.is_enabled)
                    .on_activate(move || request(!untracked(open), PopoverReason::TriggerPress))
                    .into_element()
            }
        })
    };
    let body = move || {
        scroll().min_h(px(0.0)).flex_shrink(1.0_f32).child(
            view()
                .when(untracked(sheet), |view| {
                    view.element_ref(&panel).native_id(&panel_id.get())
                })
                .p(move || {
                    props
                        .padding
                        .get()
                        .unwrap_or(SpacingStep::from(3.))
                        .points()
                })
                .gap(px(8.0))
                .child(NodeContent::place(
                    props.content,
                    cx.__host(),
                    "popover:content",
                    |slot| slot,
                ))
                .child(when(legacy, move || {
                    view().child(NodeContent::place(
                        children,
                        cx.__host(),
                        "popover:children",
                        |slot| slot,
                    ))
                }))
                .child(when(
                    move || probing_focus.get(),
                    move || {
                        view()
                            .absolute()
                            .w(px(1.))
                            .h(px(1.))
                            .opacity(0.0_f32)
                            .pointer_events(PointerEvents::None)
                            .focusable(true)
                            .on_focus(move || {
                                probing_focus.set(false);
                                panel.focus();
                            })
                    },
                ))
                .child(when(
                    move || props.has_close_button.get(),
                    move || {
                        let close_focused = signal(false);
                        view()
                            .role(AccessibilityRole::Button)
                            .focusable(true)
                            .label(move || {
                                props
                                    .close_button_label
                                    .get()
                                    .unwrap_or_else(|| local("Close popover", "关闭弹层").into())
                            })
                            .absolute()
                            .bottom(px(0.))
                            .right(px(0.))
                            .items_center()
                            .justify_center()
                            .rounded(theme::radius_inner)
                            .text_color(theme::portal_foreground)
                            .on_focus(move || close_focused.set(true))
                            .on_blur(move || close_focused.set(false))
                            .style_with(move |s| {
                                if close_focused.get() {
                                    s.size(px(28.))
                                        .opacity(1.0_f32)
                                        .pointer_events(PointerEvents::Auto)
                                        .cursor(Cursor::Pointer)
                                        .bg(theme::surface())
                                } else {
                                    s.size(px(1.))
                                        .overflow_hidden()
                                        .opacity(0.0_f32)
                                        .pointer_events(PointerEvents::None)
                                        .cursor(Cursor::Default)
                                }
                            })
                            .focus_visible(|s| {
                                interaction::focus_ring_style(s, FocusRingTone::Accent)
                            })
                            .on_press(move || {
                                if close_focused.get_untracked() {
                                    request(false, PopoverReason::Cancel);
                                }
                            })
                            .child(crate::icon("close").size(crate::IconSize::Sm))
                    },
                )),
        )
    };
    view()
        .child(when(legacy_trigger, move || {
            render_automatic(props.trigger, "popover:trigger")
        }))
        .child(when(
            move || !legacy_trigger() && !explicit_trigger(),
            move || render_automatic(children, "popover:children"),
        ))
        .child(when(explicit_trigger, move || {
            let trigger_ref = trigger_ref.clone();
            let explicit_action = explicit_action.clone();
            bind_trigger(view().child(dynamic(move || {
                let Some(children) = props.children.get() else {
                    return view().into_element();
                };
                match children {
                    PopoverChildren::Trigger(renderer) => {
                        let trigger_ref = trigger_ref.clone();
                        let explicit_action = explicit_action.clone();
                        renderer
                            .render_reactive(
                                cx.__host(),
                                "popover:explicit-trigger".into(),
                                move || PopoverTriggerRenderProps {
                                    trigger_ref: trigger_ref.clone(),
                                    on_click: explicit_action.clone(),
                                    aria_expanded: open(),
                                    aria_controls: panel_id.get(),
                                },
                            )
                            .into_element()
                    }
                    PopoverChildren::StableTrigger(render) => {
                        render.render(&PopoverTriggerRenderProps {
                            trigger_ref: trigger_ref.clone(),
                            on_click: explicit_action.clone(),
                            aria_expanded: untracked(open),
                            aria_controls: untracked(|| panel_id.get()),
                        })
                    }
                    PopoverChildren::Content(_) => view().into_element(),
                }
            })))
        }))
        .child(when(
            move || shown() && !sheet() && !modal_panel(),
            move || {
                (!desktop).then(|| {
                    overlay()
                        .inset_0()
                        .role(AccessibilityRole::Group)
                        .focusable(false)
                        .pointer_events(move || {
                            if light_dismiss() {
                                PointerEvents::Auto
                            } else {
                                PointerEvents::None
                            }
                        })
                        .on_press(move || request(false, PopoverReason::PressOutside))
                })
            },
        ))
        .child(when(
            move || presence.rendered.get(),
            move || {
                let closing = super::anchored_overlay::presence_closing(presence, shown);
                let frozen_bounds = signal(None::<Bounds<Points>>);
                dynamic(move || {
                    let is_dialog_role = props.role.get() == PopoverRole::Dialog;
                    let make_layer = move |is_exiting: bool| -> Overlay {
                        let exit_entered = is_exiting.then(super::anchored_overlay::exiting_entered);
                        super::anchored_overlay::AnchoredOverlay::new(
                            super::anchored_overlay::AnchorSource::dynamic(move || {
                                resolved_anchor_node()
                                    .map(|a| OverlayAnchor::Node(a.0))
                                    .or_else(|| anchor.node().map(OverlayAnchor::Content))
                                    .unwrap_or(OverlayAnchor::None)
                            }),
                            closing,
                        )
                        .placement(move || props.placement.get().physical(effective_rtl()))
                        .align(move || props.alignment.get().unwrap_or_else(|| props.align.get()))
                        .offset(px(6.0))
                        .margin(px(8.0))
                        .frozen_bounds(frozen_bounds)
                        .build()
                        .when(!is_exiting && is_dialog_role, |layer| layer.on_press(|| {}))
                        .when(!is_exiting && desktop && !modal_panel(), |layer| {
                            layer.on_press_outside(move |_: &Point<Points>| {
                                if untracked(light_dismiss) {
                                    request(false, PopoverReason::PressOutside);
                                }
                            })
                        })
                        .when(!is_exiting, |layer| {
                            layer
                                .on_cancel(move || {
                                    if untracked(escape_dismiss) {
                                        request(false, PopoverReason::Cancel);
                                    }
                                })
                                .element_ref(&panel)
                                .native_id(&panel_id.get())
                                .focusable(move || props.role.get() == PopoverRole::Dialog)
                        })
                        .when(is_exiting, |layer| layer.focusable(false))
                        .role(move || {
                            if props.role.get() == PopoverRole::Dialog {
                                AccessibilityRole::Dialog
                            } else {
                                AccessibilityRole::None
                            }
                        })
                        .optional_label(props.label)
                        .focus_visible(|style| {
                            interaction::focus_ring_style(style, FocusRingTone::Accent)
                        })
                        .style_with(move |style| {
                            let style = match props.width.get() {
                                Some(width) => style.w(width),
                                None => style,
                            };
                            let style = ButtonElevation::Low.style(style);
                            let rtl = effective_rtl();
                            let entered = match exit_entered {
                                Some(sig) => sig.get(),
                                None => presence.entered.get(),
                            };
                            theme::layer_enter_style(
                                style,
                                entered,
                                props.placement.get().motion(rtl),
                                rtl,
                            )
                        })
                        .min_w(move || {
                            if props.width.get().is_none() {
                                trigger_width.get()
                            } else {
                                px(0.)
                            }
                        })
                        .max_w(relative(1.0))
                        .max_h(relative(1.0))
                        .rounded(theme::radius_container)
                        .bg(theme::background_popover)
                        .text_color(theme::portal_foreground)
                        .child(super::table::layer_content(body))
                    };
                    if !modal_panel() {
                        return make_layer(false).into_element();
                    }
                    // A modal is a transparent full-window root. The overlay
                    // keeps its anchor and is reparented into that root, while
                    // the platform scopes focus, input and accessibility to it.
                    let make_backdrop = move || dynamic(move || {
                        let base = view().absolute().inset_0().focusable(false);
                        if light_dismiss() {
                            interaction::non_button_pointer_activate(
                                base,
                                || false,
                                move |_: &PressEvent| {
                                    request(false, PopoverReason::PressOutside);
                                },
                            )
                        } else {
                            base
                        }
                    });
                    super::anchored_overlay::anchored_modal(
                        shown,
                        None,
                        move || {
                            if untracked(escape_dismiss) {
                                request(false, PopoverReason::Cancel);
                            }
                        },
                        make_backdrop,
                        make_layer,
                    )
                })
            },
        ))
        .child(when(sheet, move || {
            nsh_base::sheet()
                .open(move || Some(shown()))
                .side(Placement::Bottom)
                .close_on_escape(move || {
                    props
                        .has_escape_dismiss
                        .get()
                        .unwrap_or_else(|| props.close_on_escape.get())
                })
                .close_on_backdrop_press(true)
                .close_on_swipe(true)
                .accessibility_label(move || props.label.get().or_else(|| trigger_text.get()))
                .popup_style(|style| {
                    ButtonElevation::High.style(
                        style
                            .bg(theme::surface)
                            .text_color(theme::portal_foreground)
                            .rounded_t(theme::radius_container())
                            .max_h(relative(0.92)),
                    )
                })
                .backdrop_style(|style| style.bg(theme::overlay_scrim()))
                .on_open_change(move |event: &nsh_base::SheetEvent| {
                    if let nsh_base::SheetEvent::OpenChange(next, _) = event {
                        request(*next, PopoverReason::Cancel);
                    }
                })
                .child(super::table::layer_content(body))
        }))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn logical_placements_follow_direction() {
        assert_eq!(LayerPlacement::Start.physical(false), Placement::Left);
        assert_eq!(LayerPlacement::Start.physical(true), Placement::Right);
        assert_eq!(LayerPlacement::End.physical(true), Placement::Left);
        assert_eq!(LayerPlacement::Left.physical(true), Placement::Left);
    }
}

impl PopoverElement {
    /// Place the canonical trigger in the children slot.
    pub fn child(self, content: impl IntoElement) -> Self {
        self.children(NodeContent::element(content))
    }
}
