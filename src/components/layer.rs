//! Layer provider configuration, viewport insets, and internal overlay surface for `useLayer`.
use crate::{LayerPlacement, NodeContent};
use nsh_core::{
    element::{NodeRef, layout_rtl, modal},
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
    let toast = computed(move || match outer {
        Some(parent) => parent.toast.get(),
        None => props.toast.get().unwrap_or_default(),
    });
    let inset = computed(move || {
        props
            .inset
            .get()
            .or_else(|| outer.and_then(|parent| parent.inset.get()))
    });
    provide_context(LayerContextScope { inset, toast });
    Children::from(props.children)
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
    provide_context(super::media_theme::MediaThemeScope(computed(|| None)));
    when(
        move || props.is_open.get(),
        move || {
            let dismiss = move || {
                if props.light_dismiss.get_untracked() {
                    cx.emit(NativeLayerSurfaceEvent::Hide);
                }
            };
            dynamic(move || {
                let host = cx.__host();
                let make_surface = move || {
                    view()
                        .text_color(crate::theme::ambient_foreground)
                        .on_press(|| {})
                        .role(move || props.role.get().unwrap_or(AccessibilityRole::None))
                        .optional_label(props.label)
                        .child(dynamic(move || {
                            props
                                .children
                                .get()
                                .render(host, "layer-surface:children")
                        }))
                };

                let layer = match props.mode.get() {
                    LayerSurfaceMode::Fixed => nsh_core::prelude::overlay()
                        .anchor_to(|| OverlayAnchor::None)
                        .left(move || px(props.x.get().unwrap_or(0.)))
                        .top(move || px(props.y.get().unwrap_or(0.)))
                        .on_cancel(dismiss)
                        .on_press_outside(move |_: &Point<Points>| dismiss())
                        .child(super::table::layer_content(make_surface)),
                    LayerSurfaceMode::Context => nsh_core::prelude::overlay()
                        .anchor_to(move || {
                            props
                                .anchor_ref
                                .get()
                                .map(|node| OverlayAnchor::Node(node.0))
                                .unwrap_or(OverlayAnchor::None)
                        })
                        .placement(move || props.placement.get().physical(layout_rtl()))
                        .align(move || props.alignment.get().align())
                        .offset(move || px(props.offset.get()))
                        .on_cancel(dismiss)
                        .on_press_outside(move |_: &Point<Points>| dismiss())
                        .child(super::table::layer_content(make_surface)),
                };

                if !props.light_dismiss.get() {
                    return layer.into_element();
                }

                modal()
                    .animation(ModalAnimation::None)
                    .close_on_escape(false)
                    .close_on_backdrop_press(false)
                    .close_on_swipe(false)
                    .on_cancel(dismiss)
                    .child(
                        view()
                            .absolute()
                            .inset_0()
                            .focusable(false)
                            .on_press(dismiss),
                    )
                    .child(layer)
                    .into_element()
            })
        },
    )
}
