//! A focusable grip that requests changes to an adjacent pane's size.

use super::callback::CallbackProp;
use super::node_content::NodeContent;
use crate::theme;
use nsh_core::element::{JsHost, JsIn, JsOwned, PropError, TsTypes, layout_rtl};
use nsh_core::{
    AccessibilityActionDef, AccessibilityValue, Cursor,
    geometry::{Along, Axis},
    prelude::*,
};

const HIT_WIDTH: Points = px(16.);
const GRIP_WIDTH: Points = px(3.);
const GRIP_LENGTH: Points = px(32.);

/// The public controller props consumed by Astryx ResizeHandle.
#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct ResizableProps {
    #[prop(rename = "_size")]
    pub size: f32,
    #[prop(rename = "_isCollapsed")]
    pub is_collapsed: bool,
    #[prop(rename = "_minSizePx")]
    pub min_size_px: f32,
    #[prop(rename = "_maxSizePx")]
    pub max_size_px: f32,
    #[prop(rename = "_snaps")]
    pub snaps: Vec<f32>,
    #[prop(rename = "_collapsedSize")]
    pub collapsed_size: f32,
    #[prop(rename = "_collapsible")]
    pub collapsible: bool,
    #[prop(rename = "_onResizeStart")]
    pub on_resize_start: CallbackProp<()>,
    #[prop(rename = "_onResizeMove")]
    pub on_resize_move: CallbackProp<f32>,
    #[prop(rename = "_onResizeEnd")]
    pub on_resize_end: CallbackProp<()>,
    #[prop(rename = "_onResizeCancel")]
    pub on_resize_cancel: Option<CallbackProp<()>>,
    #[prop(rename = "_direction")]
    pub direction: Option<Axis>,
    #[prop(rename = "_isResizableProps")]
    pub is_resizable_props: bool,
}

/// A region controller, with the same public shape as useResizable's result.
#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct ResizableRegion {
    pub size: f32,
    pub is_collapsed: bool,
    pub collapse: CallbackProp<()>,
    pub expand: CallbackProp<()>,
    pub resize: CallbackProp<f32>,
    pub props: ResizableProps,
}

/// A region or its props; the controller owns actual pane sizes.
#[derive(Debug, Clone, PartialEq)]
pub enum ResizeController {
    Props(ResizableProps),
    Region(ResizableRegion),
}

impl ResizeController {
    pub(super) fn props(&self) -> &ResizableProps {
        match self {
            Self::Props(props) => props,
            Self::Region(region) => &region.props,
        }
    }
}

impl JsValue for ResizeController {
    fn ts_type(types: &mut TsTypes) -> String {
        format!(
            "{} | {}",
            ResizableRegion::ts_type(types),
            ResizableProps::ts_type(types)
        )
    }
    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        if !value.field("props")?.get().is_nullish() {
            ResizableRegion::from_js(value).map(Self::Region)
        } else {
            ResizableProps::from_js(value).map(Self::Props)
        }
    }
    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        match self {
            Self::Props(props) => props.to_js(host),
            Self::Region(region) => region.to_js(host),
        }
    }
}
/// Position of the handle relative to its panel.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ResizeHandlePosition {
    #[default]
    Inline,
    Overlay,
}

/// Side of the divider occupied by the pill.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PillPlacement {
    #[default]
    Auto,
    Start,
    End,
    Center,
}

const KEY_STEP: f32 = 10.;
const LARGE_KEY_STEP: f32 = 50.;

/// The pane size and appearance of a [`ResizeHandle`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ResizeHandleProps {
    /// Upstream controller, preferred over the native size/onResize extension.
    pub resizable: Prop<Option<ResizeController>>,
    /// Accessible name of the pane being resized.
    #[prop(default = SharedString::from("Resize handle"))]
    pub label: Prop<SharedString>,
    /// Current pane size in points, owned by the application.
    #[prop(default)]
    pub size: Prop<f32>,
    /// Minimum pane size in points.
    #[prop(default)]
    pub min_size: Prop<f32>,
    /// Maximum pane size in points.
    #[prop(default)]
    pub max_size: Prop<f32>,
    /// Direction of motion. A horizontal axis draws a vertical grip.
    #[prop(default = Axis::Horizontal)]
    pub axis: Prop<Axis>,
    /// Canonical upstream direction; overrides the legacy axis property.
    pub direction: Prop<Option<Axis>>,
    /// Inline seam or an overlay at the panel's ending edge.
    #[prop(default)]
    pub position: Prop<ResizeHandlePosition>,
    /// Pill side; auto follows whether the region is collapsed.
    #[prop(default)]
    pub pill_placement: Prop<PillPlacement>,
    /// Custom content replaces the default pill.
    pub children: Prop<Option<NodeContent>>,
    /// Grow toward the left or top for a pane after the grip.
    #[prop(default)]
    pub is_reversed: Prop<bool>,
    /// Draw a divider through the center of the grip.
    #[prop(default)]
    pub has_divider: Prop<bool>,
    /// Show the grip at rest as well as on hover, focus and drag.
    #[prop(default = true)]
    pub is_always_visible: Prop<bool>,
    /// Prevent resizing and remove the handle from the Tab order.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Canonical disabled state; overrides the legacy disabled property.
    pub is_disabled: Prop<Option<bool>>,
}

/// Resize requests emitted by a [`ResizeHandle`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ResizeHandleEvent {
    /// Apply this size in points to the pane and pass it back as `size`.
    #[args(size)]
    Resize(f32),
    /// A controller callback failed.
    #[args(event)]
    CallbackError(SharedString),
}

#[derive(Clone, Copy)]
struct SizeRange {
    min: f32,
    max: f32,
    current: f32,
}

impl SizeRange {
    fn new(min: f32, max: f32, current: f32) -> Self {
        let min = if min.is_finite() { min.max(0.) } else { 0. };
        let max = if max == f32::INFINITY {
            f32::MAX
        } else if max.is_finite() {
            max.max(min)
        } else {
            min
        };
        let current = if current.is_finite() {
            current.clamp(min, max)
        } else {
            min
        };
        Self { min, max, current }
    }
}

#[derive(Clone, Copy, PartialEq)]
struct Drag {
    axis: Axis,
    direction: f32,
    start_size: f32,
    last_size: f32,
    start_page: Point<Points>,
    last_offset: f32,
}

const DEFAULT_RESIZABLE_SIZE: f32 = 240.;
const DEFAULT_SNAP_THRESHOLD: f32 = 12.;

/// Options for [`use_resizable`].
#[derive(Debug, Clone, PartialEq)]
pub struct UseResizableOptions {
    pub default_size: f32,
    pub min_size: f32,
    pub max_size: f32,
    pub collapsible: bool,
    pub collapsed_size: f32,
    pub default_is_collapsed: bool,
    pub snaps: Vec<f32>,
    pub snap_threshold: f32,
    pub direction: Option<Axis>,
}

impl Default for UseResizableOptions {
    fn default() -> Self {
        Self {
            default_size: DEFAULT_RESIZABLE_SIZE,
            min_size: 0.,
            max_size: f32::INFINITY,
            collapsible: false,
            collapsed_size: 0.,
            default_is_collapsed: false,
            snaps: Vec::new(),
            snap_threshold: DEFAULT_SNAP_THRESHOLD,
            direction: None,
        }
    }
}

impl UseResizableOptions {
    pub fn new(default_size: f32) -> Self {
        Self {
            default_size,
            ..Self::default()
        }
    }

    pub fn min_size(mut self, min_size: f32) -> Self {
        self.min_size = min_size;
        self
    }

    pub fn max_size(mut self, max_size: f32) -> Self {
        self.max_size = max_size;
        self
    }

    pub fn collapsible(mut self, collapsible: bool) -> Self {
        self.collapsible = collapsible;
        self
    }

    pub fn collapsed_size(mut self, collapsed_size: f32) -> Self {
        self.collapsed_size = collapsed_size;
        self
    }

    pub fn default_is_collapsed(mut self, default_is_collapsed: bool) -> Self {
        self.default_is_collapsed = default_is_collapsed;
        self
    }

    pub fn snaps(mut self, snaps: impl Into<Vec<f32>>) -> Self {
        self.snaps = snaps.into();
        self
    }

    pub fn snap_threshold(mut self, snap_threshold: f32) -> Self {
        self.snap_threshold = snap_threshold;
        self
    }

    pub fn direction(mut self, direction: Axis) -> Self {
        self.direction = Some(direction);
        self
    }
}

#[derive(Debug, Clone, PartialEq)]
struct ResizableConfig {
    min_size: f32,
    max_size: f32,
    collapsible: bool,
    collapsed_size: f32,
    snaps: Vec<f32>,
    snap_threshold: f32,
    direction: Option<Axis>,
}

impl ResizableConfig {
    fn from_options(options: UseResizableOptions) -> (Self, f32, bool) {
        let min_size = if options.min_size.is_finite() {
            options.min_size.max(0.)
        } else {
            0.
        };
        let max_size = if options.max_size == f32::INFINITY {
            f32::INFINITY
        } else if options.max_size.is_finite() {
            options.max_size.max(min_size)
        } else {
            min_size
        };
        let collapsed_size = if options.collapsed_size.is_finite() {
            options.collapsed_size.max(0.)
        } else {
            0.
        };
        let snap_threshold = if options.snap_threshold.is_finite() {
            options.snap_threshold.max(0.)
        } else {
            DEFAULT_SNAP_THRESHOLD
        };
        let snaps = options
            .snaps
            .into_iter()
            .filter(|point| point.is_finite())
            .map(|point| point.clamp(min_size, max_size))
            .collect();
        let default_expanded = if options.default_size.is_finite() {
            options.default_size.clamp(min_size, max_size)
        } else {
            DEFAULT_RESIZABLE_SIZE.clamp(min_size, max_size)
        };
        let is_collapsed = options.collapsible && options.default_is_collapsed;
        (
            Self {
                min_size,
                max_size,
                collapsible: options.collapsible,
                collapsed_size,
                snaps,
                snap_threshold,
                direction: options.direction,
            },
            default_expanded,
            is_collapsed,
        )
    }

    fn collapse_threshold(&self) -> f32 {
        if self.min_size > self.collapsed_size {
            self.collapsed_size + (self.min_size - self.collapsed_size) * 0.5
        } else {
            self.collapsed_size
        }
    }

    fn snap(&self, value: f32) -> f32 {
        let mut best = None;
        let mut best_distance = self.snap_threshold;
        for &point in &self.snaps {
            let distance = (value - point).abs();
            if distance <= best_distance {
                best_distance = distance;
                best = Some(point);
            }
        }
        best.unwrap_or(value)
    }

    fn resolve_move(&self, start_size: f32, delta: f32) -> (f32, bool) {
        let raw = start_size + delta;
        if self.collapsible && raw <= self.collapse_threshold() {
            return (self.collapsed_size, true);
        }
        let clamped = raw.clamp(self.min_size, self.max_size);
        (self.snap(clamped), false)
    }
}

/// Reactive state returned by [`use_resizable`].
#[derive(Clone, Copy)]
pub struct ResizableState {
    size: Signal<f32>,
    is_collapsed: Signal<bool>,
    last_expanded: Stored<f32>,
    drag_start: Stored<(f32, bool)>,
    config: Stored<ResizableConfig>,
}

impl ResizableState {
    pub fn size(&self) -> f32 {
        self.size.get()
    }

    pub fn is_collapsed(&self) -> bool {
        self.is_collapsed.get()
    }

    pub fn collapse(&self) {
        let config = self.config.get();
        if !config.collapsible || self.is_collapsed.get_untracked() {
            return;
        }
        let current = self.size.get_untracked().clamp(config.min_size, config.max_size);
        self.last_expanded.replace(current);
        self.is_collapsed.set(true);
        self.size.set(config.collapsed_size);
    }

    pub fn expand(&self) {
        if !self.is_collapsed.get_untracked() {
            return;
        }
        let config = self.config.get();
        let target = self
            .last_expanded
            .get()
            .clamp(config.min_size, config.max_size);
        self.is_collapsed.set(false);
        self.size.set(target);
    }

    pub fn resize(&self, next_size: f32) {
        if !next_size.is_finite() {
            return;
        }
        let config = self.config.get();
        if config.collapsible && next_size <= config.collapsed_size {
            self.collapse();
            return;
        }
        let clamped = next_size.clamp(config.min_size, config.max_size);
        self.last_expanded.replace(clamped);
        if self.is_collapsed.get_untracked() {
            self.is_collapsed.set(false);
        }
        self.size.set(clamped);
    }

    pub fn props(&self) -> ResizableProps {
        let state = *self;
        let config = self.config.get();
        ResizableProps {
            size: self.size.get(),
            is_collapsed: self.is_collapsed.get(),
            min_size_px: config.min_size,
            max_size_px: config.max_size,
            snaps: config.snaps,
            collapsed_size: config.collapsed_size,
            collapsible: config.collapsible,
            on_resize_start: CallbackProp::sync(move |()| {
                state
                    .drag_start
                    .replace((state.size.get_untracked(), state.is_collapsed.get_untracked()));
            }),
            on_resize_move: CallbackProp::sync(move |delta: f32| {
                if !delta.is_finite() {
                    return;
                }
                let (start_size, start_collapsed) = state.drag_start.get();
                let (next_size, collapsed) = state.config.get().resolve_move(start_size, delta);
                if collapsed {
                    if !start_collapsed {
                        let cfg = state.config.get();
                        state
                            .last_expanded
                            .replace(start_size.clamp(cfg.min_size, cfg.max_size));
                    }
                    state.is_collapsed.set(true);
                    state.size.set(next_size);
                } else {
                    state.last_expanded.replace(next_size);
                    state.is_collapsed.set(false);
                    state.size.set(next_size);
                }
            }),
            on_resize_end: CallbackProp::sync(|()| {}),
            on_resize_cancel: Some(CallbackProp::sync(move |()| {
                let (start_size, start_collapsed) = state.drag_start.get();
                state.is_collapsed.set(start_collapsed);
                state.size.set(start_size);
            })),
            direction: config.direction,
            is_resizable_props: true,
        }
    }

    pub fn region(&self) -> ResizableRegion {
        let state = *self;
        ResizableRegion {
            size: self.size.get(),
            is_collapsed: self.is_collapsed.get(),
            collapse: CallbackProp::sync(move |()| state.collapse()),
            expand: CallbackProp::sync(move |()| state.expand()),
            resize: CallbackProp::sync(move |next: f32| state.resize(next)),
            props: self.props(),
        }
    }

    pub fn controller(&self) -> ResizeController {
        ResizeController::Region(self.region())
    }
}

/// Create a reactive resizable pane controller with bounds, snaps, and optional collapse.
pub fn use_resizable(options: UseResizableOptions) -> ResizableState {
    let (config, default_expanded, is_collapsed) = ResizableConfig::from_options(options);
    let initial_size = if is_collapsed {
        config.collapsed_size
    } else {
        default_expanded
    };
    ResizableState {
        size: signal(initial_size),
        is_collapsed: signal(is_collapsed),
        last_expanded: stored(default_expanded),
        drag_start: stored((initial_size, is_collapsed)),
        config: stored(config),
    }
}

fn keyboard_delta(region: &ResizableProps, key: &str, shift: bool, direction: f32) -> Option<f32> {
    match key {
        "Home" => return Some(region.min_size_px - region.size),
        "End" => {
            return region
                .max_size_px
                .is_finite()
                .then_some(region.max_size_px - region.size);
        }
        _ => {}
    }
    let sign = match key {
        "ArrowRight" | "ArrowDown" => direction,
        "ArrowLeft" | "ArrowUp" => -direction,
        _ => return None,
    };
    let step = if shift { LARGE_KEY_STEP } else { KEY_STEP };
    if region.is_collapsed {
        return (sign > 0.).then_some((region.min_size_px + step).max(region.collapsed_size));
    }
    if !region.snaps.is_empty() {
        let mut points: Vec<_> = region
            .snaps
            .iter()
            .copied()
            .filter(|point| point.is_finite())
            .map(|point| point.max(region.min_size_px).min(region.max_size_px))
            .collect();
        points.sort_by(f32::total_cmp);
        points.dedup();
        if sign < 0. {
            points.reverse();
        }
        let ahead: Vec<_> = points
            .into_iter()
            .filter(|point| (*point - region.size) * sign > 0.)
            .collect();
        return ahead
            .get(if shift {
                1.min(ahead.len().saturating_sub(1))
            } else {
                0
            })
            .map(|point| point - region.size);
    }
    Some(sign * step)
}

/// Renders a Neutral resize grip with a controlled size and keyboard support.
#[component]
pub fn ResizeHandle(props: ResizeHandleProps, cx: Scope<ResizeHandleEvent>) -> impl IntoElement {
    let axis = move || props.direction.get().unwrap_or_else(|| props.axis.get());
    let disabled = move || {
        props
            .is_disabled
            .get()
            .unwrap_or_else(|| props.disabled.get())
    };
    let overlay = move || props.position.get() == ResizeHandlePosition::Overlay;
    let thickness = move || {
        if overlay() {
            HIT_WIDTH
        } else if props.has_divider.get() {
            px(1.)
        } else {
            px(0.)
        }
    };
    let range = move || {
        if let Some(controller) = props.resizable.get() {
            let region = controller.props();
            SizeRange::new(
                region.min_size_px,
                region.max_size_px,
                if region.is_collapsed {
                    region.min_size_px
                } else {
                    region.size
                },
            )
        } else {
            SizeRange::new(props.min_size.get(), props.max_size.get(), props.size.get())
        }
    };
    let direction = move || if props.is_reversed.get() { -1. } else { 1. };
    let physical_direction = move || {
        direction()
            * if axis() == Axis::Horizontal && layout_rtl() {
                -1.
            } else {
                1.
            }
    };
    let step_controller = move |region: ResizableProps, delta: f32| {
        // Queue all three callbacks in order in the same engine turn. Controller
        // state is synchronous, even though the bridge returns an Answer.
        let start = region.on_resize_start.call(());
        let movement = region.on_resize_move.call(delta);
        let end = region.on_resize_end.call(());
        spawn(async move {
            for result in [start.await, movement.await, end.await] {
                if let Err(error) = result {
                    cx.emit(ResizeHandleEvent::CallbackError(error.into()));
                }
            }
        });
    };
    let toggle_collapse = move || {
        if untracked(disabled) {
            return;
        }
        if let Some(controller) = props.resizable.get_untracked() {
            let region = controller.props();
            if !region.collapsible {
                return;
            }
            match &controller {
                ResizeController::Region(value) => {
                    let callback = if region.is_collapsed {
                        &value.expand
                    } else {
                        &value.collapse
                    };
                    let result = callback.call(());
                    spawn(async move {
                        if let Err(error) = result.await {
                            cx.emit(ResizeHandleEvent::CallbackError(error.into()));
                        }
                    });
                }
                ResizeController::Props(region) => step_controller(
                    region.clone(),
                    if region.is_collapsed {
                        region.min_size_px
                    } else {
                        -region.size
                    },
                ),
            }
        }
    };
    let request = move |size: f32, bounds: SizeRange| {
        let size = size.clamp(bounds.min, bounds.max);
        if !untracked(disabled) && size != bounds.current {
            if let Some(controller) = props.resizable.get_untracked() {
                let region = controller.props().clone();
                let delta = size - region.size;
                step_controller(region, delta);
                return;
            }
            cx.emit(ResizeHandleEvent::Resize(size));
        }
    };
    let drag = signal(None::<Drag>);
    let active_controller = stored(None::<ResizableProps>);
    let finish_drag = move |cancel: bool| {
        drag.set(None);
        if let Some(controller) = active_controller.replace(None) {
            let callback = if cancel {
                controller.on_resize_cancel
            } else {
                Some(controller.on_resize_end)
            };
            if let Some(callback) = callback {
                let result = callback.call(());
                spawn(async move {
                    if let Err(error) = result.await {
                        cx.emit(ResizeHandleEvent::CallbackError(error.into()));
                    }
                });
            }
        }
    };
    let hovered = signal(false);
    let focused = signal(false);
    effect(move || {
        axis();
        props.is_reversed.get();
        if disabled() || drag.get_untracked().is_some() {
            finish_drag(true);
        }
    });
    cleanup(move || finish_drag(true));
    let has_controller = computed(move || props.resizable.get().is_some());
    effect(move || {
        if !has_controller.get() && active_controller.get().is_some() {
            finish_drag(true);
        }
    });
    let move_drag = move |event: &ResponderEvent| {
        if let Some(mut active) = drag.get_untracked() {
            let bounds = range();
            let offset = (event.page - active.start_page).along(active.axis).0;
            if !offset.is_finite() {
                return;
            }
            if let Some(controller) = active_controller.get() {
                if offset != active.last_offset {
                    active.last_offset = offset;
                    drag.set(Some(active));
                    let callback = controller.on_resize_move;
                    let result = callback.call(offset * active.direction);
                    spawn(async move {
                        if let Err(error) = result.await {
                            cx.emit(ResizeHandleEvent::CallbackError(error.into()));
                        }
                    });
                }
                return;
            }
            let next =
                (active.start_size + offset * active.direction).clamp(bounds.min, bounds.max);
            if next.is_finite() && next != active.last_size {
                active.last_size = next;
                active.last_offset = offset;
                drag.set(Some(active));
                request(next, bounds);
            }
        }
    };
    let divider = view()
        .absolute()
        .pointer_events(PointerEvents::None)
        .bg(theme::border)
        .style_with(move |s| {
            let s = s.opacity(if props.has_divider.get() && !overlay() {
                1.
            } else {
                0.
            });
            let center = (HIT_WIDTH - px(1.)) / 2.;
            match axis() {
                Axis::Horizontal => s.top(px(0.)).bottom(px(0.)).left(center).w(px(1.)),
                Axis::Vertical => s.left(px(0.)).right(px(0.)).top(center).h(px(1.)),
            }
        });
    let grip = move || {
        view().absolute().rounded(GRIP_WIDTH).style_with(move |s| {
            let dragging = drag.get().is_some();
            let visible =
                props.is_always_visible.get() || hovered.get() || focused.get() || dragging;
            let s = s.opacity(if visible { 1. } else { 0. }).bg(if dragging {
                theme::accent()
            } else {
                theme::foreground().opacity(0.45)
            });
            let offset = HIT_WIDTH / 2.
                + match props.pill_placement.get() {
                    PillPlacement::Center => -GRIP_WIDTH / 2.,
                    PillPlacement::Start => -GRIP_WIDTH - px(4.),
                    PillPlacement::End => GRIP_WIDTH + px(4.),
                    PillPlacement::Auto
                        if props.is_reversed.get()
                            != props
                                .resizable
                                .get()
                                .is_some_and(|c| c.props().is_collapsed) =>
                    {
                        GRIP_WIDTH + px(4.)
                    }
                    PillPlacement::Auto => -GRIP_WIDTH - px(4.),
                };
            match axis() {
                Axis::Horizontal => {
                    let s = if layout_rtl() {
                        s.right(offset)
                    } else {
                        s.left(offset)
                    };
                    s.w(GRIP_WIDTH).h(GRIP_LENGTH).max_h(relative(1.))
                }
                Axis::Vertical => s
                    .top(offset)
                    .w(GRIP_LENGTH)
                    .h(GRIP_WIDTH)
                    .max_w(relative(1.)),
            }
        })
    };

    // Keep the focusable native node at a real size. NSH excludes a zero-area
    // node from its tab stops even when hitSlop makes it pointer reachable.
    // The outer seam still takes exactly zero or one point in normal layout.
    let resize_with_key = move |key: &str, shift: bool| {
        if drag.get_untracked().is_some() || untracked(disabled) {
            return;
        }
        let bounds = range();
        if key == "Enter" {
            toggle_collapse();
            return;
        }
        if let Some(controller) = props.resizable.get_untracked() {
            let region = controller.props();
            if let Some(delta) = keyboard_delta(region, key, shift, physical_direction()) {
                step_controller(region.clone(), delta);
            }
            return;
        }
        let step = if shift { LARGE_KEY_STEP } else { KEY_STEP } * physical_direction();
        let size = match (axis(), key) {
            (Axis::Horizontal, "ArrowLeft") | (Axis::Vertical, "ArrowUp") => bounds.current - step,
            (Axis::Horizontal, "ArrowRight") | (Axis::Vertical, "ArrowDown") => {
                bounds.current + step
            }
            (_, "Home") => bounds.min,
            (_, "End") => bounds.max,
            _ => return,
        };
        request(size, bounds);
    };
    effect(move || {
        if !focused.get() || disabled() {
            return;
        }
        let arrows = match axis() {
            Axis::Horizontal => [("left", "ArrowLeft"), ("right", "ArrowRight")],
            Axis::Vertical => [("up", "ArrowUp"), ("down", "ArrowDown")],
        };
        let bind = |stroke: &str, key: &'static str, shift: bool| {
            on_key_with(
                stroke,
                KeyOptions {
                    for_focus: true,
                    repeat: key != "Enter",
                    ..Default::default()
                },
                move |_| resize_with_key(key, shift),
            );
        };
        for (stroke, key) in arrows {
            bind(stroke, key, false);
            bind(&format!("shift+{stroke}"), key, true);
        }
        for (stroke, key) in [("home", "Home"), ("end", "End"), ("return", "Enter")] {
            bind(stroke, key, false);
        }
    });
    let handle = view()
        .absolute()
        .justify_center()
        .items_center()
        .style_with(move |s| match (axis(), disabled()) {
            (Axis::Horizontal, disabled) => s
                .w(HIT_WIDTH)
                .top(px(0.))
                .bottom(px(0.))
                .left((thickness() - HIT_WIDTH) / 2.)
                .cursor(if disabled {
                    Cursor::Default
                } else {
                    Cursor::ColResize
                }),
            (Axis::Vertical, disabled) => s
                .h(HIT_WIDTH)
                .left(px(0.))
                .right(px(0.))
                .top((thickness() - HIT_WIDTH) / 2.)
                .cursor(if disabled {
                    Cursor::Default
                } else {
                    Cursor::RowResize
                }),
        })
        .child(divider)
        .child(
            when(move || props.children.get().is_none(), grip).otherwise(move || {
                view().absolute().child(dynamic(move || {
                    props
                        .children
                        .get()
                        .map(|content| content.render(cx.__host(), "children"))
                }))
            }),
        )
        .disabled(disabled)
        .disabled_style(|s| s.opacity(0.45))
        .focusable(move || !disabled())
        .focus_visible(|s| {
            s.outline(px(2.))
                .outline_offset(px(-2.))
                .outline_color(theme::focus)
        })
        // NSH 0.9.0 AccessibilityRole does not define a Separator variant, and nsh-platform-web
        // restricts aria-value* attributes to RANGE_ROLES (including Adjustable -> slider).
        .accessible(true)
        .role(AccessibilityRole::Adjustable)
        .label(props.label)
        .accessibility_orientation(move || Some(axis()))
        .accessibility_value(move || {
            let bounds = range();
            Some(AccessibilityValue {
                min: Some(bounds.min),
                max: Some(bounds.max),
                now: Some(bounds.current),
                text: None,
            })
        })
        .accessibility_actions(move || {
            if disabled() {
                return Vec::new();
            }
            ["increment", "decrement"]
                .into_iter()
                .map(|name| AccessibilityActionDef {
                    name: name.into(),
                    label: None,
                })
                .collect()
        })
        .on_accessibility_action(move |action: &str| {
            let bounds = range();
            match action {
                "increment" => request(bounds.current + KEY_STEP, bounds),
                "decrement" => request(bounds.current - KEY_STEP, bounds),
                _ => {}
            }
        })
        // As with NSH sliders, a press makes the grip focusable while the responder owns the drag.
        .on_press(move |event: &PressEvent| {
            if event.clicks == 2 {
                toggle_collapse();
            }
        })
        .on_focus(move || focused.set(true))
        .on_blur(move || focused.set(false))
        .on_mouse_enter(move |_: &MouseEvent| hovered.set(true))
        .on_mouse_leave(move |_: &MouseEvent| hovered.set(false))
        .claim_touches(TouchClaim::on_start().ask(move |claim: &ClaimRequest| {
            if !untracked(disabled) {
                claim.claim();
            }
        }))
        .keep_touches(true)
        .on_responder_grant(move |event: &ResponderEvent| {
            if untracked(disabled) {
                return;
            }
            let start_size = range().current;
            if let Some(controller) = props.resizable.get_untracked() {
                active_controller.replace(Some(controller.props().clone()));
                let result = controller.props().on_resize_start.call(());
                spawn(async move {
                    if let Err(error) = result.await {
                        cx.emit(ResizeHandleEvent::CallbackError(error.into()));
                    }
                });
            }
            drag.set(Some(Drag {
                axis: untracked(axis),
                direction: physical_direction(),
                start_size,
                last_size: start_size,
                start_page: event.page,
                last_offset: 0.,
            }));
        })
        .on_responder_move(move_drag)
        .on_responder_release(move |event: &ResponderEvent| {
            move_drag(event);
            finish_drag(false);
        })
        .on_responder_terminate(move |_: &ResponderEvent| {
            finish_drag(true);
        });

    view()
        .relative()
        .z_index(2)
        .self_stretch()
        .flex_shrink_0()
        .style_with(move |s| {
            let s = match axis() {
                Axis::Horizontal => s.w(thickness()),
                Axis::Vertical => s.h(thickness()),
            };
            if overlay() {
                match axis() {
                    Axis::Horizontal => {
                        let s = s.absolute().top(px(0.)).bottom(px(0.));
                        if layout_rtl() {
                            s.left(px(0.))
                        } else {
                            s.right(px(0.))
                        }
                    }
                    Axis::Vertical => s.absolute().bottom(px(0.)).left(px(0.)).right(px(0.)),
                }
            } else {
                s
            }
        })
        .child(handle)
}

#[cfg(test)]
mod tests {
    use super::{
        CallbackProp, ResizableConfig, ResizableProps, SizeRange, UseResizableOptions,
        keyboard_delta,
    };

    #[test]
    fn resizable_config_snaps_clamps_and_collapses() {
        let (config, default_size, collapsed) = ResizableConfig::from_options(
            UseResizableOptions::new(240.)
                .min_size(160.)
                .max_size(360.)
                .collapsible(true)
                .snaps(vec![200., 280.]),
        );
        assert_eq!(default_size, 240.);
        assert!(!collapsed);
        // Within 12pt snap threshold of 280 -> snaps to 280.
        assert_eq!(config.resolve_move(240., 35.), (280., false));
        // Outside snap threshold -> stays at raw clamped value.
        assert_eq!(config.resolve_move(240., 20.), (260., false));
        // Clamps to maxSize.
        assert_eq!(config.resolve_move(240., 200.), (360., false));
        // Above collapse threshold (80) but below minSize (160) -> clamps to minSize.
        assert_eq!(config.resolve_move(240., -140.), (160., false));
        // At or below collapse threshold (80) -> collapses to collapsedSize (0).
        assert_eq!(config.resolve_move(240., -160.), (0., true));
        // Growing out of collapsed state past threshold expands and clamps to minSize.
        assert_eq!(config.resolve_move(0., 120.), (160., false));
    }

    fn region() -> ResizableProps {
        ResizableProps {
            size: 100.,
            is_collapsed: false,
            min_size_px: 60.,
            max_size_px: 200.,
            snaps: vec![],
            collapsed_size: 40.,
            collapsible: true,
            on_resize_start: CallbackProp::sync(|()| {}),
            on_resize_move: CallbackProp::sync(|_| {}),
            on_resize_end: CallbackProp::sync(|()| {}),
            on_resize_cancel: None,
            direction: None,
            is_resizable_props: true,
        }
    }

    #[test]
    fn controller_keyboard_uses_snap_points_and_skips_unbounded_end() {
        let mut region = region();
        region.snaps = vec![180., 80., 120., 120., 160.];
        assert_eq!(keyboard_delta(&region, "ArrowRight", false, 1.), Some(20.));
        assert_eq!(keyboard_delta(&region, "ArrowRight", true, 1.), Some(60.));
        assert_eq!(keyboard_delta(&region, "ArrowRight", true, -1.), Some(-20.));
        region.max_size_px = f32::INFINITY;
        assert_eq!(keyboard_delta(&region, "End", false, 1.), None);
    }

    #[test]
    fn collapsed_controller_only_answers_grow_arrows_above_the_threshold() {
        let mut region = region();
        region.size = 0.;
        region.is_collapsed = true;
        region.collapsed_size = 90.;
        assert_eq!(keyboard_delta(&region, "ArrowLeft", false, 1.), None);
        assert_eq!(keyboard_delta(&region, "ArrowRight", false, 1.), Some(90.));
        assert_eq!(keyboard_delta(&region, "ArrowRight", true, 1.), Some(110.));
    }

    #[test]
    fn clamps_current_size_to_bounds() {
        assert_eq!(SizeRange::new(80., 200., 50.).current, 80.);
        assert_eq!(SizeRange::new(80., 200., 120.).current, 120.);
        assert_eq!(SizeRange::new(80., 200., 250.).current, 200.);
    }

    #[test]
    fn normalizes_invalid_sizes() {
        let bounds = SizeRange::new(-10., 100., 25.);
        assert_eq!((bounds.min, bounds.max, bounds.current), (0., 100., 25.));

        let reversed = SizeRange::new(80., 40., 100.);
        assert_eq!(
            (reversed.min, reversed.max, reversed.current),
            (80., 80., 80.)
        );

        let non_finite = SizeRange::new(f32::NAN, f32::INFINITY, f32::NEG_INFINITY);
        assert_eq!(
            (non_finite.min, non_finite.max, non_finite.current),
            (0., f32::MAX, 0.)
        );
    }
}

impl ResizeHandleElement {
    /// Append native content that replaces the default grip.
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
}
