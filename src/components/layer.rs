//! Layer provider configuration, viewport insets, and internal overlay surface for `useLayer`.
use crate::{LayerPlacement, NodeContent};
use nsh_core::{
    element::{NodeRef, layout_rtl},
    overlay::OverlayAnchor,
    prelude::*,
};

/// Alignment along the placement axis for anchored layers.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum LayerAlignment {
    #[default]
    Start,
    Center,
    End,
}

impl LayerAlignment {
    pub(crate) fn align(self) -> Align {
        match self {
            Self::Start => Align::Start,
            Self::Center => Align::Center,
            Self::End => Align::End,
        }
    }
}

/// Viewport corner where toasts stack under a `LayerProvider`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum LayerToastPosition {
    #[prop(rename = "topEnd")]
    TopEnd,
    #[prop(rename = "topStart")]
    TopStart,
    #[default]
    #[prop(rename = "bottomEnd")]
    BottomEnd,
    #[prop(rename = "bottomStart")]
    BottomStart,
}

/// Toast-specific inset overrides from viewport edges in points.
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
pub struct LayerToastInset {
    pub top: Option<f32>,
    pub bottom: Option<f32>,
    pub start: Option<f32>,
    pub end: Option<f32>,
}

/// Toast viewport configuration provided by `LayerProvider`.
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
pub struct LayerToastConfig {
    pub position: Option<LayerToastPosition>,
    pub max_visible: Option<u32>,
    pub inset: Option<LayerToastInset>,
}

/// App-declared viewport edge inset for persistent bars cleared by anchored layers and toasts.
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
pub struct LayerInset {
    pub block_start: Option<DefiniteLength>,
    pub block_end: Option<DefiniteLength>,
    pub inline_start: Option<DefiniteLength>,
    pub inline_end: Option<DefiniteLength>,
}

fn definite_points(length: Option<DefiniteLength>) -> Option<f32> {
    match length? {
        DefiniteLength::Absolute(points) => Some(
            points
                .to_points(nsh_core::geometry::REM_SIZE)
                .0,
        ),
        DefiniteLength::Fraction(_) => None,
    }
}

fn inset_margin(inset: Option<&LayerInset>) -> Option<Points> {
    let inset = inset?;
    // Overlay margins apply uniformly on all edges. The provider's inline
    // gutter applies to both inline edges (max of start/end), matching the
    // viewport gutter; block insets are carried to toasts separately.
    let inline = [
        inset.inline_start,
        inset.inline_end,
    ]
    .into_iter()
    .filter_map(definite_points)
    .fold(0.0_f32, f32::max);
    (inline > 0.0).then_some(px(inline))
}

fn inset_to_toast(inset: Option<&LayerInset>, base: &mut LayerToastInset) {
    let Some(inset) = inset else {
        return;
    };
    if base.top.is_none() {
        base.top = definite_points(inset.block_start);
    }
    if base.bottom.is_none() {
        base.bottom = definite_points(inset.block_end);
    }
    if base.start.is_none() {
        base.start = definite_points(inset.inline_start);
    }
    if base.end.is_none() {
        base.end = definite_points(inset.inline_end);
    }
}

#[derive(Clone, Copy)]
pub(crate) struct LayerContextScope {
    pub inset: Memo<Option<LayerInset>>,
    pub toast: Memo<LayerToastConfig>,
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct LayerProviderProps {
    /// Persistent viewport edge insets cleared by anchored layers and toasts.
    pub inset: Prop<Option<LayerInset>>,
    /// Toast viewport configuration. Ignored by nested providers so the outer root owns toasts.
    pub toast: Prop<Option<LayerToastConfig>>,
    /// Subtree rendered under this layer provider.
    pub children: Prop<Children>,
}

/// Configures viewport insets and toast presentation for layers in a subtree.
/// Nested providers preserve the outer toast configuration and only override `inset` when given.
#[component]
pub fn LayerProvider(props: LayerProviderProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let outer = use_context::<LayerContextScope>();
    let inset = computed(move || {
        props
            .inset
            .get()
            .or_else(|| outer.and_then(|parent| parent.inset.get()))
    });
    let toast = computed(move || match outer {
        Some(parent) => parent.toast.get(),
        None => {
            let mut config = props.toast.get().unwrap_or_default();
            let mut toast_inset = config.inset.unwrap_or_default();
            let current = inset.get();
            inset_to_toast(current.as_ref(), &mut toast_inset);
            config.inset = Some(toast_inset);
            config
        }
    });
    provide_context(LayerContextScope { inset, toast });
    let content = Children::from(props.children);
    if outer.is_some() {
        content.into_element()
    } else {
        super::toast::toast_viewport()
            .child(content)
            .into_element()
    }
}

/// Positioning strategy for the internal `NativeLayerSurface` bridge used by `useLayer`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum LayerSurfaceMode {
    #[default]
    Context,
    Fixed,
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct NativeLayerSurfaceProps {
    #[prop(default)]
    pub is_open: Prop<bool>,
    #[prop(default)]
    pub mode: Prop<LayerSurfaceMode>,
    pub x: Prop<Option<f32>>,
    pub y: Prop<Option<f32>>,
    #[prop(default)]
    pub placement: Prop<LayerPlacement>,
    #[prop(default)]
    pub alignment: Prop<LayerAlignment>,
    #[prop(default)]
    pub offset: Prop<f32>,
    #[prop(default)]
    pub light_dismiss: Prop<bool>,
    pub role: Prop<Option<AccessibilityRole>>,
    pub label: Prop<Option<SharedString>>,
    pub anchor_ref: Prop<Option<NodeRef>>,
    /// Additional CSS utility classes applied to the layer surface.
    #[prop(rename = "className")]
    pub class_name: Prop<Option<SharedString>>,
    /// Inline view styles applied to the layer surface.
    pub style: Prop<Option<nsh_core::element::Style>>,
    /// Optional requested web container tag.
    #[prop(rename = "as")]
    pub as_tag: Prop<Option<SharedString>>,
    /// Positioning mode (`anchor` or `custom`).
    pub positioning: Prop<Option<SharedString>>,
    /// Whether children mount only when the layer opens.
    #[prop(default = true)]
    pub lazy_mount: Prop<bool>,
    /// Invoked when the pointer enters the layer surface.
    pub on_mouse_enter: Prop<Option<crate::CallbackProp>>,
    /// Invoked when the pointer leaves the layer surface.
    pub on_mouse_leave: Prop<Option<crate::CallbackProp>>,
    #[prop(default)]
    pub children: Prop<NodeContent>,
}

#[derive(Debug, Clone, PartialEq, Event)]
pub enum NativeLayerSurfaceEvent {
    Hide,
}

/// Internal overlay host backing `useLayer` in `astryx-nsh/Layer`.
#[component]
pub fn NativeLayerSurface(
    props: NativeLayerSurfaceProps,
    cx: Scope<NativeLayerSurfaceEvent>,
) -> impl IntoElement {
    crate::theme::restore_icon_foreground_inheritance(None);
    super::media_theme::reset_media_theme_scope();
    super::selectable_card::reset_selectable_card_group();
    let presence = crate::theme::LayerPresence::new(
        move || props.is_open.get(),
        crate::theme::DURATION_EXIT,
        false,
    );
    when(
        move || props.is_open.get() || presence.rendered.get() || !props.lazy_mount.get(),
        move || {
            let open = move || props.is_open.get();
            let closing = super::anchored_overlay::presence_closing(presence, open);
            let frozen_bounds = signal(None::<Bounds<Points>>);
            effect(move || {
                if (!props.is_open.get() && !presence.rendered.get())
                    || props.mode.get() != LayerSurfaceMode::Context
                    || props.positioning.get().as_deref() == Some("custom")
                {
                    frozen_bounds.set(None);
                }
            });
            let dismiss = move || {
                if props.light_dismiss.get_untracked() {
                    cx.emit(NativeLayerSurfaceEvent::Hide);
                }
            };
            let host = cx.__host();
            let children = props.children.get_untracked();
            let motion_placement = move |mode: LayerSurfaceMode| -> crate::theme::LayerMotionPlacement {
                match mode {
                    LayerSurfaceMode::Fixed => crate::theme::LayerMotionPlacement::Below,
                    LayerSurfaceMode::Context => {
                        match props.placement.get().physical(layout_rtl()) {
                            Placement::Top => crate::theme::LayerMotionPlacement::Above,
                            Placement::Bottom => crate::theme::LayerMotionPlacement::Below,
                            Placement::Left => crate::theme::LayerMotionPlacement::Start,
                            Placement::Right => crate::theme::LayerMotionPlacement::End,
                        }
                    }
                }
            };
            let make_surface = move |is_exiting: bool| {
                let exit_entered = is_exiting.then(super::anchored_overlay::exiting_entered);
                let surface_children = children.clone();
                let surface = view()
                    .text_color(crate::theme::portal_foreground)
                    .child(dynamic(move || {
                        surface_children.clone().render(host, "layer-surface:children")
                    }));
                let surface = crate::components::interaction::non_button_pointer_activate(
                    surface,
                    || false,
                    move |_: &PressEvent| {},
                );
                let mode = props.mode.get();
                surface
                    .role(move || {
                        props
                            .role
                            .get()
                            .unwrap_or(AccessibilityRole::Group)
                    })
                    .optional_label(props.label)
                    .app_class(props.class_name)
                    .inline_style(move || props.style.get().unwrap_or_default())
                    .when(!is_exiting, |v| {
                        v.on_mouse_enter(move |_: &nsh_core::MouseEvent| {
                            if let Some(cb) = props.on_mouse_enter.get_untracked() {
                                spawn(async move {
                                    let _ = cb.call(()).await;
                                });
                            }
                        })
                        .on_mouse_leave(move |_: &nsh_core::MouseEvent| {
                            if let Some(cb) = props.on_mouse_leave.get_untracked() {
                                spawn(async move {
                                    let _ = cb.call(()).await;
                                });
                            }
                        })
                    })
                    .accessibility_elements_hidden(move || !open())
                    .pointer_events(move || {
                        if open() {
                            PointerEvents::Auto
                        } else {
                            PointerEvents::None
                        }
                    })
                    .style_with(move |s| {
                        if open() || presence.rendered.get() {
                            let entered = match exit_entered {
                                Some(sig) => sig.get(),
                                None => presence.entered.get(),
                            };
                            crate::theme::layer_enter_style(
                                s,
                                entered,
                                motion_placement(mode),
                                layout_rtl(),
                            )
                        } else {
                            s.invisible().w(px(0.)).h(px(0.)).overflow_hidden()
                        }
                    })
            };
            let make_surface = std::rc::Rc::new(make_surface);

            let make_layer = std::rc::Rc::new(move |is_exiting: bool| match props.mode.get() {
                LayerSurfaceMode::Fixed => {
                    let overlay = nsh_core::prelude::overlay()
                        .closing(closing)
                        .anchor_to(|| OverlayAnchor::None)
                        .left(move || px(props.x.get().unwrap_or(0.)))
                        .top(move || px(props.y.get().unwrap_or(0.)));
                    let overlay = if is_exiting {
                        overlay
                            .pointer_events(PointerEvents::None)
                            .accessibility_elements_hidden(true)
                            .disabled(true)
                    } else {
                        overlay
                            .pointer_events(move || {
                                if closing() {
                                    PointerEvents::None
                                } else {
                                    PointerEvents::Auto
                                }
                            })
                            .accessibility_elements_hidden(closing)
                            .disabled(closing)
                            .on_cancel(dismiss)
                            .on_press_outside(move |_: &Point<Points>| dismiss())
                    };
                    let declared_inset = use_context::<LayerContextScope>()
                        .and_then(|scope| scope.inset.get());
                    let margin = inset_margin(declared_inset.as_ref());
                    let overlay = if let Some(margin) = margin {
                        overlay.margin(margin)
                    } else {
                        overlay
                    };
                    let surface = std::rc::Rc::clone(&make_surface);
                    overlay.child(super::table::layer_content(move || surface(is_exiting)))
                }
                LayerSurfaceMode::Context => {
                    let custom = move || {
                        props
                            .positioning
                            .get()
                            .as_deref()
                            .is_some_and(|mode| mode == "custom")
                    };
                    let declared_inset = use_context::<LayerContextScope>()
                        .and_then(|scope| scope.inset.get());
                    let margin = inset_margin(declared_inset.as_ref());
                    let overlay = super::anchored_overlay::AnchoredOverlay::new(
                        super::anchored_overlay::AnchorSource::dynamic(move || {
                            if custom() {
                                OverlayAnchor::None
                            } else {
                                props
                                    .anchor_ref
                                    .get()
                                    .map(|node| OverlayAnchor::Node(node.0))
                                    .unwrap_or(OverlayAnchor::None)
                            }
                        }),
                        closing,
                    )
                    .placement(move || {
                        if custom() {
                            Placement::Bottom
                        } else {
                            props.placement.get().physical(layout_rtl())
                        }
                    })
                    .align(move || {
                        if custom() {
                            Align::Start
                        } else {
                            props.alignment.get().align()
                        }
                    })
                    .offset(move || {
                        if custom() {
                            px(0.)
                        } else {
                            px(props.offset.get())
                        }
                    })
                    .optional_margin(margin)
                    .custom_pointer_a11y()
                    .frozen_bounds(frozen_bounds)
                    .freeze_enabled(move || !custom())
                    .build();
                    let overlay = if is_exiting {
                        overlay
                            .pointer_events(PointerEvents::None)
                            .accessibility_elements_hidden(true)
                            .disabled(true)
                    } else {
                        overlay
                            .pointer_events(move || {
                                if closing() {
                                    PointerEvents::None
                                } else {
                                    PointerEvents::Auto
                                }
                            })
                            .accessibility_elements_hidden(closing)
                            .disabled(closing)
                            .on_cancel(dismiss)
                            .on_press_outside(move |_: &Point<Points>| dismiss())
                    };
                    let surface = std::rc::Rc::clone(&make_surface);
                    overlay.child(super::table::layer_content(move || surface(is_exiting)))
                }
            });

            if !props.light_dismiss.get() {
                return make_layer(false).into_element();
            }

            let make_layer_modal = std::rc::Rc::clone(&make_layer);
            super::anchored_overlay::anchored_modal(
                open,
                None,
                dismiss,
                move || {
                    crate::components::interaction::non_button_pointer_activate(
                        view().absolute().inset_0().accessibility_elements_hidden(true),
                        || false,
                        move |_: &PressEvent| dismiss(),
                    )
                },
                move |is_exiting| make_layer_modal(is_exiting),
            )
        },
    )
}
