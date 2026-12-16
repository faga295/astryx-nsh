use super::{
    button::ButtonElevation,
    callback::CallbackProp,
    interaction,
    js_method,
    node_content::retain_js_value,
};
use crate::{CodeBlockLength, DialogPurpose, SpacingStep, UiAction, theme};
use nsh_core::{
    element::{JsHost, JsIn, JsKind, JsOwned, PropError, TsTypes, set_timeout},
    prelude::*,
};
use std::{rc::Rc, time::Duration};

struct FocusInvoke {
    source: super::node_content::RetainedJsValue,
}

impl JsValue for FocusInvoke {
    fn ts_type(_: &mut TsTypes) -> String {
        "void".into()
    }
    fn from_js(v: JsIn<'_>) -> Result<Self, PropError> {
        Err(v.expected("a focus invocation"))
    }
    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        let root = self.source.to_js(host)?;
        let target = if let Ok(current) = root.get().field("current")
            && !matches!(current.get().kind(), JsKind::Undefined)
        {
            current
        } else {
            root
        };
        if !matches!(target.get().kind(), JsKind::Null | JsKind::Undefined)
            && let Ok(method) = target.get().field("focus")
            && method.get().kind() == JsKind::Function
        {
            let _ = js_method::invoke(target.get(), "focus", Vec::new());
        }
        Ok(JsOwned::new(host, host.undefined()))
    }
}

#[derive(Clone)]
enum BottomSheetFocusTarget {
    Native(ElementRef),
    Js(
        super::node_content::RetainedJsValue,
        CallbackProp<FocusInvoke>,
    ),
}

/// Optional focus target restored when a `BottomSheet` closes.
#[derive(Clone)]
pub struct BottomSheetFocusRef(BottomSheetFocusTarget);

impl PartialEq for BottomSheetFocusRef {
    fn eq(&self, other: &Self) -> bool {
        match (&self.0, &other.0) {
            (BottomSheetFocusTarget::Native(a), BottomSheetFocusTarget::Native(b)) => a == b,
            (BottomSheetFocusTarget::Js(a, _), BottomSheetFocusTarget::Js(b, _)) => a == b,
            _ => false,
        }
    }
}

impl std::fmt::Debug for BottomSheetFocusRef {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match &self.0 {
            BottomSheetFocusTarget::Native(_) => f.write_str("BottomSheetFocusRef::Native"),
            BottomSheetFocusTarget::Js(_, _) => f.write_str("BottomSheetFocusRef::Js"),
        }
    }
}

impl BottomSheetFocusRef {
    fn focus(&self) {
        match &self.0 {
            BottomSheetFocusTarget::Native(el) => el.focus(),
            BottomSheetFocusTarget::Js(source, trigger) => {
                let source = source.clone();
                let trigger = trigger.clone();
                spawn(async move {
                    let _ = trigger.call(FocusInvoke { source }).await;
                });
            }
        }
    }
}

impl From<ElementRef> for BottomSheetFocusRef {
    fn from(el: ElementRef) -> Self {
        Self(BottomSheetFocusTarget::Native(el))
    }
}

impl JsValue for BottomSheetFocusRef {
    fn ts_type(_: &mut TsTypes) -> String {
        "{ current: ViewRef | null } | ViewRef".into()
    }
    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        let source = retain_js_value(value)?;
        let dispatch = JsOwned::new(value.host(), value.host().new_function(Box::new(|| {}))?);
        let trigger = CallbackProp::from_js(dispatch.get())?;
        Ok(Self(BottomSheetFocusTarget::Js(source, trigger)))
    }
    fn to_js<'a>(&self, _: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        Err(PropError(
            "BottomSheetFocusRef is only accepted as an input prop".into(),
        ))
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub enum BottomSheetHeight {
    Hug,
    #[default]
    Capped,
    Tall,
    Length(CodeBlockLength),
}

impl JsValue for BottomSheetHeight {
    fn ts_type(types: &mut TsTypes) -> String {
        types.declare("BottomSheetHeight", |_| {
            "export type BottomSheetHeight = 'hug' | 'capped' | 'tall' | number | string;".into()
        })
    }
    fn from_js(v: JsIn<'_>) -> Result<Self, PropError> {
        match v.as_string().as_deref() {
            Some("hug") => Ok(Self::Hug),
            Some("capped") => Ok(Self::Capped),
            Some("tall") => Ok(Self::Tall),
            _ => CodeBlockLength::from_js(v).map(Self::Length),
        }
    }
    fn to_js<'a>(&self, h: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        match self {
            Self::Hug => SharedString::new_static("hug").to_js(h),
            Self::Capped => SharedString::new_static("capped").to_js(h),
            Self::Tall => SharedString::new_static("tall").to_js(h),
            Self::Length(len) => len.to_js(h),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum BottomSheetSnapPoint {
    Fraction(f32),
    Length(CodeBlockLength),
}

impl BottomSheetSnapPoint {
    fn resolve(&self, viewport_height: f32) -> f32 {
        match self {
            Self::Fraction(f) => (viewport_height * f.clamp(0.1, 0.95)).max(80.),
            Self::Length(len) => match len.length() {
                Some(DefiniteLength::Absolute(AbsoluteLength::Points(p))) => {
                    p.0.clamp(80., viewport_height * 0.95)
                }
                Some(DefiniteLength::Fraction(f)) => {
                    (viewport_height * f.0.clamp(0.1, 0.95)).max(80.)
                }
                _ => viewport_height * 0.5,
            },
        }
    }
}

impl JsValue for BottomSheetSnapPoint {
    fn ts_type(types: &mut TsTypes) -> String {
        types.declare("BottomSheetSnapPoint", |_| {
            "export type BottomSheetSnapPoint = number | string;".into()
        })
    }
    fn from_js(v: JsIn<'_>) -> Result<Self, PropError> {
        if let Some(n) = v.as_number() {
            let f = n as f32;
            if f > 0. && f <= 1. {
                return Ok(Self::Fraction(f));
            }
            return Ok(Self::Length(CodeBlockLength::Points(f)));
        }
        CodeBlockLength::from_js(v).map(Self::Length)
    }
    fn to_js<'a>(&self, h: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        match self {
            Self::Fraction(f) => (*f).to_js(h),
            Self::Length(len) => len.to_js(h),
        }
    }
}

/// Internal coordination context supplied by `BottomSheetSwitcher`.
#[derive(Clone)]
pub(super) struct BottomSheetSwitcherContext {
    pub active: Prop<Option<SharedString>>,
    pub metadata: Signal<std::collections::HashMap<SharedString, (DialogPurpose, SharedString)>>,
    pub dismiss: UiAction,
}

#[derive(Clone, Debug, PartialEq, Props)]
pub struct BottomSheetProps {
    /// Whether the sheet is open. Defaults to false; coordinated sheets follow their switcher.
    #[prop(default)]
    pub is_open: Prop<bool>,
    pub label: Prop<SharedString>,
    pub children: Prop<Children>,
    pub padding: Prop<Option<SpacingStep>>,
    #[prop(default)]
    pub height: Prop<BottomSheetHeight>,
    #[prop(default)]
    pub snap_points: Prop<Vec<BottomSheetSnapPoint>>,
    #[prop(default)]
    pub purpose: Prop<DialogPurpose>,
    #[prop(default = true)]
    pub has_scrim: Prop<bool>,
    /// Optional element to receive focus when the sheet finishes closing.
    pub final_focus_ref: Prop<Option<BottomSheetFocusRef>>,
    /// Stable identifier used when coordinated by a `BottomSheetSwitcher`.
    pub sheet_id: Prop<Option<SharedString>>,
}

#[derive(Clone, Debug, PartialEq, Event)]
pub enum BottomSheetEvent {
    #[args(event)]
    OpenChange(bool),
}

/// Bottom-anchored modal or non-modal sheet supporting snap points, drag dismissal, and purpose-based close rules.
#[component]
pub fn BottomSheet(props: BottomSheetProps, cx: Scope<BottomSheetEvent>) -> impl IntoElement {
    let mut props = props;
    let switcher = use_context::<Option<BottomSheetSwitcherContext>>().flatten();
    let switcher_for_focus = switcher.clone();
    // Nested sheets inside sheet content act as standalone sheets.
    provide_context(None::<BottomSheetSwitcherContext>);
    let has_switcher = switcher.is_some();
    let coordinated = computed(move || {
        has_switcher
            && props
                .sheet_id
                .get()
                .is_some_and(|id| !id.as_ref().is_empty())
    });
    if let Some(ctx) = switcher.clone() {
        let original_open = props.is_open;
        let original_scrim = props.has_scrim;
        let original_sheet_id = props.sheet_id;
        let original_purpose = props.purpose;
        let original_label = props.label;
        let register_ctx = ctx.clone();
        effect(move || {
            let ctx = register_ctx.clone();
            let Some(id) = original_sheet_id
                .get()
                .filter(|id| !id.as_ref().is_empty())
            else {
                return;
            };
            let purpose = original_purpose.get();
            let label = original_label.get();
            ctx.metadata.update(|map| {
                map.insert(id.clone(), (purpose, label));
            });
        });
        let open_ctx = ctx.clone();
        props.is_open = Prop::bind(move || {
            match original_sheet_id.get().filter(|id| !id.as_ref().is_empty()) {
                Some(id) => open_ctx.active.get().as_ref() == Some(&id),
                None => original_open.get(),
            }
        });
        props.has_scrim = Prop::bind(move || {
            if original_sheet_id
                .get()
                .is_some_and(|id| !id.as_ref().is_empty())
            {
                false
            } else {
                original_scrim.get()
            }
        });
    }
    let announcements = super::announcements::Announcements::provide_modal(move || {
        props.is_open.get() && props.has_scrim.get()
    });
    super::table::reset_table_context();
    provide_context(None::<super::form_layout::FormDefaults>);

    let padding = move || {
        props
            .padding
            .get()
            .map(SpacingStep::points)
            .unwrap_or_else(|| {
                px(nsh_core::element::tokens()
                    .number("astryx-bottom-sheet-padding")
                    .unwrap_or(16.))
            })
    };
    let scroll_ref = element_ref();
    let content_ref = element_ref();
    let panel_ref = element_ref();
    let was_panel_open = stored(props.is_open.get_untracked());
    {
        let is_open = props.is_open;
        let coord = coordinated;
        effect(move || {
            let open = is_open.get();
            let previous = was_panel_open.replace(open);
            if coord.get() && open && !previous {
                let target = panel_ref;
                after_answer(move || {
                    if is_open.get_untracked() {
                        target.focus();
                    }
                });
            }
        });
    }
    let layout_tick = signal(0_u64);
    let scroll_content_height = signal(0_f32);
    let inline_pad = computed(padding);
    let block_start_pad = computed(move || px((padding().0 - 8.).max(0.)));
    let block_end_pad = computed(padding);
    let zero_border = computed(|| px(0.));
    let container_padding = super::scrollable_area::ContainerPadding::new(
        inline_pad,
        inline_pad,
        block_start_pad,
        block_end_pad,
        zero_border,
        zero_border,
        Prop::bind(|| None::<crate::NodeContent>),
        content_ref,
        layout_tick,
        scroll_content_height,
    );
    super::scrollable_area::provide_container_padding(container_padding);
    super::list::provide_list_padding(move || inline_pad.get(), move || inline_pad.get());
    nsh_core::element::watch_scroll(
        move || scroll_ref.node(),
        move |event: &nsh_core::element::ScrollEvent| {
            let next = event.content_size.height.0;
            if (scroll_content_height.get_untracked() - next).abs() > 0.5 {
                scroll_content_height.set(next);
                layout_tick.update(|n| *n += 1);
            }
        },
    );

    let active_snap = signal(None::<f32>);
    let drag_start_y = stored(None::<f32>);
    let drag_offset = signal(0.0f32);
    let dragging = signal(false);

    // Keep the sheet mounted during exit animation, matching upstream presence hold.
    let is_rendered = signal(props.is_open.get_untracked());
    let presented = signal(false);
    let exit_timer = stored(None::<Spawned<()>>);
    let enter_task = stored(None::<Spawned<()>>);
    let was_open = stored(props.is_open.get_untracked());

    effect(move || {
        let open = props.is_open.get();
        let prev = was_open.replace(open);
        if let Some(t) = exit_timer.replace(None) {
            t.cancel();
        }
        if let Some(t) = enter_task.replace(None) {
            t.cancel();
        }
        if open {
            is_rendered.set(true);
            if coordinated.get_untracked() || (reduce_motion() && is_desktop()) {
                presented.set(true);
            } else {
                presented.set(false);
                enter_task.replace(theme::schedule_enter_frame(move || {
                    if props.is_open.get_untracked() {
                        presented.set(true);
                    }
                }));
            }
        } else {
            presented.set(false);
            active_snap.set(None);
            drag_offset.set(0.);
            drag_start_y.replace(None);
            dragging.set(false);
            let focus_ctx = switcher_for_focus.clone();
            let restore_final_focus = move || {
                if coordinated.get_untracked()
                    && focus_ctx
                        .as_ref()
                        .is_some_and(|ctx| ctx.active.get_untracked().is_some())
                {
                    return;
                }
                if !props.is_open.get_untracked()
                    && let Some(target) = props.final_focus_ref.get_untracked()
                {
                    // Run after modal unmount has unlocked inert page siblings.
                    after_answer(move || {
                        if !props.is_open.get_untracked() {
                            target.focus();
                        }
                    });
                }
            };
            if is_rendered.get_untracked() {
                let exit_ms = if reduce_motion() {
                    if is_desktop() {
                        0.0
                    } else {
                        theme::DURATION_REDUCED_FADE
                    }
                } else {
                    theme::DURATION_MEDIUM
                };
                if exit_ms <= 0.0 {
                    is_rendered.set(false);
                    if prev {
                        restore_final_focus();
                    }
                } else {
                    exit_timer.replace(Some(set_timeout(
                        Duration::from_millis(exit_ms as u64),
                        move || {
                            if !props.is_open.get_untracked() {
                                is_rendered.set(false);
                                if prev {
                                    restore_final_focus();
                                }
                            }
                        },
                    )));
                }
            } else if prev {
                restore_final_focus();
            }
        }
    });

    let dismiss_sheet: Rc<dyn Fn()> = Rc::new(move || {
        if coordinated.get_untracked() {
            if let Some(ctx) = switcher.as_ref() {
                ctx.dismiss.call();
            }
        } else {
            cx.emit(BottomSheetEvent::OpenChange(false));
        }
    });
    let dismiss_for_cancel = dismiss_sheet.clone();
    let cancel_action: Rc<dyn Fn()> = Rc::new(move || {
        if props.is_open.get_untracked() && props.purpose.get_untracked() != DialogPurpose::Required
        {
            dismiss_for_cancel.as_ref()();
        }
    });

    let base_max_height = move || {
        let vh = window().height.0.max(320.);
        match props.height.get() {
            BottomSheetHeight::Hug => vh * 0.92,
            BottomSheetHeight::Capped => vh * 0.62,
            BottomSheetHeight::Tall => vh * 0.92,
            BottomSheetHeight::Length(len) => match len.length() {
                Some(DefiniteLength::Absolute(AbsoluteLength::Points(p))) => p.0.min(vh * 0.95),
                Some(DefiniteLength::Fraction(f)) => (vh * f.0).min(vh * 0.95),
                _ => vh * 0.62,
            },
        }
    };

    let panel = move || {
        let dismiss_on_release = dismiss_sheet.clone();
        let can_drag = move || {
            props.purpose.get() == DialogPurpose::Info || !props.snap_points.get().is_empty()
        };
        let grab_bar = view()
            .w_full()
            .h(px(24.))
            .items_center()
            .justify_center()
            .cursor(move || {
                if !can_drag() {
                    Cursor::Default
                } else if dragging.get() {
                    Cursor::Grabbing
                } else {
                    Cursor::Grab
                }
            })
            .claim_touches(TouchClaim::on_start().ask(move |claim: &ClaimRequest| {
                if props.purpose.get_untracked() == DialogPurpose::Info
                    || !props.snap_points.get_untracked().is_empty()
                {
                    claim.claim();
                }
            }))
            .keep_touches(true)
            .on_responder_grant(move |e: &ResponderEvent| {
                drag_start_y.replace(Some(e.gesture.position.y.0));
                drag_offset.set(0.);
                dragging.set(true);
            })
            .on_responder_move(move |e: &ResponderEvent| {
                if let Some(start) = drag_start_y.get() {
                    let vh = window().height.0.max(320.);
                    let current_h = active_snap.get_untracked().unwrap_or_else(base_max_height);
                    let max_h = props
                        .snap_points
                        .get_untracked()
                        .iter()
                        .map(|s| s.resolve(vh))
                        .fold(base_max_height(), f32::max)
                        .min(vh * 0.95);
                    let min_delta = -((max_h - current_h).max(0.) + 40.);
                    drag_offset.set((e.gesture.position.y.0 - start).max(min_delta));
                }
            })
            .on_responder_release(move |_: &ResponderEvent| {
                let delta = drag_offset.get_untracked();
                drag_start_y.replace(None);
                dragging.set(false);
                drag_offset.set(0.);
                let vh = window().height.0.max(320.);
                let full_h = base_max_height();
                let current_h = active_snap.get_untracked().unwrap_or(full_h);
                let target_h = current_h - delta;
                let snaps = props.snap_points.get_untracked();
                if !snaps.is_empty() {
                    let mut candidates: Vec<f32> =
                        snaps.iter().map(|s| s.resolve(vh)).collect();
                    candidates.push(full_h);
                    let min_snap = candidates
                        .iter()
                        .copied()
                        .fold(f32::INFINITY, f32::min);
                    if props.purpose.get_untracked() == DialogPurpose::Info
                        && ((current_h <= min_snap + 1.0 && delta > 80.)
                            || target_h < min_snap - 80.)
                    {
                        dismiss_on_release.as_ref()();
                        return;
                    }
                    if let Some(&nearest) = candidates.iter().min_by(|a, b| {
                        ((*a - target_h).abs()).total_cmp(&((*b - target_h).abs()))
                    }) {
                        active_snap.set(Some(nearest));
                    }
                } else if delta > 80. && props.purpose.get_untracked() == DialogPurpose::Info {
                    dismiss_on_release.as_ref()();
                }
            })
            .on_responder_terminate(move |_: &ResponderEvent| {
                drag_start_y.replace(None);
                dragging.set(false);
                drag_offset.set(0.);
            })
            .child(
                view()
                    .w(px(36.))
                    .h(px(4.))
                    .rounded_full()
                    .bg(theme::border),
            );

        let fixed_height = move || {
            !matches!(props.height.get(), BottomSheetHeight::Hug)
                || active_snap.get().is_some()
        };

        view()
            .absolute()
            .left(px(0.))
            .right(px(0.))
            .bottom(px(0.))
            .items_center()
            .pointer_events(PointerEvents::BoxNone)
            .z_index(move || {
                if coordinated.get() {
                    if props.is_open.get() { 2 } else { 1 }
                } else {
                    0
                }
            })
            .child(
                view()
                    .w_full()
                    .max_w(px(640.))
                    .rounded_t(theme::radius_container)
                    .bg(theme::surface)
                    .text_color(theme::foreground)
                    .border_t(px(1.))
                    .border_l(px(1.))
                    .border_r(px(1.))
                    .border_color(theme::border)
                    .element_ref(&panel_ref)
                    .role(AccessibilityRole::Group)
                    .label(props.label)
                    .on_press(|| {})
                    .disabled(move || coordinated.get() && !props.is_open.get())
                    .focusable(move || coordinated.get())
                    .style_with(move |s| {
                        let mut s = ButtonElevation::High.style(s);
                        let vh = window().height.0.max(320.);
                        let mh = active_snap.get().unwrap_or_else(base_max_height);
                        let adjusted = (mh - drag_offset.get()).clamp(80., vh * 0.95);
                        s = s.max_h(px(adjusted));
                        if fixed_height() {
                            s = s.h(px(adjusted));
                        }
                        s = s.pointer_events(if props.is_open.get() {
                            PointerEvents::Auto
                        } else {
                            PointerEvents::None
                        });
                        let is_shown = presented.get();
                        let reduced = reduce_motion();
                        if dragging.get() {
                            s.transition_none()
                                .translate_y(relative(0.))
                                .opacity(1.0_f32)
                        } else if reduced {
                            if is_desktop() {
                                s.transition_none()
                                    .translate_y(relative(0.))
                                    .opacity(if is_shown { 1.0_f32 } else { 0.0_f32 })
                            } else {
                                theme::transition_opacity(s, theme::MotionSpec::REDUCED_FADE)
                                    .translate_y(relative(0.))
                                    .opacity(if is_shown { 1.0_f32 } else { 0.0_f32 })
                            }
                        } else {
                            let spec = if is_shown {
                                theme::MotionSpec::MEDIUM
                            } else {
                                theme::MotionSpec::new(theme::DURATION_MEDIUM, theme::EASE_EXIT)
                            };
                            theme::transition_surface(s, spec)
                                .translate_y(relative(if is_shown { 0.0 } else { 1.0 }))
                                .opacity(1.0_f32)
                        }
                    })
                    .child(grab_bar)
                    .child(
                        scroll()
                            .element_ref(&scroll_ref)
                            .w_full()
                            .style_with(move |s| {
                                let vh = window().height.0.max(320.);
                                let mh = active_snap.get().unwrap_or_else(base_max_height);
                                let body_max =
                                    ((mh - drag_offset.get()).clamp(80., vh * 0.95) - 24.).max(56.);
                                if fixed_height() {
                                    s.h(px(body_max))
                                } else {
                                    s.max_h(px(body_max))
                                }
                            })
                            .child(
                                view()
                                    .element_ref(&content_ref)
                                    .on_layout(move |_: &Bounds<Points>| {
                                        layout_tick.update(|n| *n += 1);
                                    })
                                    .style_when(fixed_height, |s| {
                                        s.h(relative(1.)).min_h(px(0.)).flex_shrink_0()
                                    })
                                    .ps(move || container_padding.inline_start.get())
                                    .pe(move || container_padding.inline_end.get())
                                    .pt(move || container_padding.effective_block_start.get())
                                    .pb(move || container_padding.effective_block_end.get())
                                    .child(props.children),
                            ),
                    ),
            )
    };

    when(
        move || is_rendered.get(),
        move || {
            let cancel_action = cancel_action.clone();
            let panel = panel.clone();
            dynamic(move || {
                let role = move || {
                    if props.has_scrim.get() && props.purpose.get() == DialogPurpose::Required {
                        AccessibilityRole::AlertDialog
                    } else {
                        AccessibilityRole::Dialog
                    }
                };
                if props.has_scrim.get() {
                    nsh_base::dialog()
                        .animation(ModalAnimation::None)
                        .label(props.label)
                        .role(role)
                        .close_on_escape(false)
                        .close_on_backdrop_press(false)
                        .close_on_swipe(false)
                        .on_cancel({
                            let c = cancel_action.clone();
                            move || c.as_ref()()
                        })
                        .pointer_events(move || {
                            if props.is_open.get() {
                                PointerEvents::Auto
                            } else {
                                PointerEvents::None
                            }
                        })
                        .accessibility_elements_hidden(move || !props.is_open.get())
                        .flex_1()
                        .child(interaction::non_button_pointer_activate(
                            view()
                                .absolute()
                                .inset_0()
                                .accessibility_elements_hidden(true)
                                .pointer_events(move || {
                                    if props.is_open.get() {
                                        PointerEvents::Auto
                                    } else {
                                        PointerEvents::None
                                    }
                                })
                                .bg(|| {
                                    theme::adaptive(
                                        "astryx-overlay",
                                        AdaptiveColor::new(
                                            rgb(0).opacity(0.5),
                                            rgb(0).opacity(0.8),
                                        ),
                                    )
                                })
                                .style_with(move |s| {
                                    let is_shown = presented.get();
                                    let mh = active_snap.get().unwrap_or_else(base_max_height).max(80.);
                                    let drag_thin = (1.0 - (drag_offset.get().max(0.) / mh).clamp(0.0, 0.85)).max(0.0);
                                    let target_opacity = if is_shown { drag_thin } else { 0.0_f32 };
                                    if dragging.get() {
                                        s.transition_none().opacity(target_opacity)
                                    } else {
                                        let spec = if reduce_motion() {
                                            theme::MotionSpec::REDUCED_FADE
                                        } else if is_shown {
                                            theme::MotionSpec::MEDIUM
                                        } else {
                                            theme::MotionSpec::EXIT
                                        };
                                        theme::transition_opacity(s, spec).opacity(target_opacity)
                                    }
                                }),
                            || false,
                            move |_: &PressEvent| {
                                if props.is_open.get_untracked()
                                    && props.purpose.get_untracked() == DialogPurpose::Info
                                {
                                    cx.emit(BottomSheetEvent::OpenChange(false));
                                }
                            },
                        ))
                        .child(panel())
                        .child(announcements.region())
                        .into_element()
                } else if coordinated.get() {
                    panel()
                        .accessibility_elements_hidden(move || !props.is_open.get())
                        .into_element()
                } else {
                    nsh_core::element::overlay()
                        .absolute()
                        .inset_0()
                        .pointer_events(PointerEvents::BoxNone)
                        .accessibility_elements_hidden(move || !props.is_open.get())
                        .label(props.label)
                        .role(role)
                        .on_cancel({
                            let c = cancel_action.clone();
                            move || c.as_ref()()
                        })
                        .child(panel())
                        .into_element()
                }
            })
        },
    )
    .into_element()
}
