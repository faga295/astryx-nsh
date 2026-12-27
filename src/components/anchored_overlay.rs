use std::rc::Rc;

use nsh_core::element::{
    Accessible, Align, AnyElement, Bounds, ElementRef, Interactive, IntoElement, IntoReactive,
    ModalAnimation, ModalPresentation, Overlay, OverlayPosition, ParentElement, Placement, Point,
    PointerEvents, Points, Reactive, Signal, Size, StyleRefinement, Styled, cleanup, is_desktop,
    modal, overlay, px, reduce_motion, signal, untracked, when,
};
use nsh_core::overlay::OverlayAnchor;

use crate::theme::{self, LayerMotionPlacement, LayerPresence};

/// Converts an overlay's last positioned frame `(x, y, w, h)` into a synthetic
/// `OverlayAnchor::Bounds` placed with `Placement::Bottom`, `Align::Start`,
/// `offset = 0`, and `margin = 0`.
///
/// Extending the anchor rectangle upward from `bottom = y` by `16_384.0` pt
/// guarantees `room(Top) <= 0 <= room(Bottom)` even when `overlays: "viewport"`
/// reports a negative `area.origin.y` on scrolled pages, so neither `place` nor
/// `place_fitted` can flip sides even when natural scroll content exceeds the
/// available viewport height. Keeping `anchor.width == bounds.size.width`
/// guarantees `x` is invariant across `Align` and RTL/LTR. Keeping
/// `OverlayAnchor::Bounds` (rather than `OverlayAnchor::None`) preserves
/// `PlacedAnchor` (`native_anchor = Some(...)`) so `nsh-platform-web`'s
/// `syncFloats()` never demotes a closing `.nsh-float` out of the browser top
/// layer.
pub(crate) fn frozen_anchor_rect(bounds: Bounds<Points>) -> Bounds<Points> {
    const FROZEN_ANCHOR_SPAN: f32 = 16_384.0;
    Bounds {
        origin: Point {
            x: bounds.origin.x,
            y: Points(bounds.origin.y.0 - FROZEN_ANCHOR_SPAN),
        },
        size: Size {
            width: bounds.size.width,
            height: Points(FROZEN_ANCHOR_SPAN),
        },
    }
}

/// Source of the live anchor for an [`AnchoredOverlay`].
#[derive(Clone)]
pub(crate) enum AnchorSource {
    /// Anchor against an element's layout frame (`OverlayAnchor::Node`).
    Node(ElementRef),
    /// Anchor against what an element draws (`OverlayAnchor::Content`).
    Content(ElementRef),
    /// Anchor beside `anchor` outside `edges` (`OverlayAnchor::Beside`).
    Beside {
        anchor: ElementRef,
        edges: ElementRef,
    },
    /// Dynamically resolved anchor (external `NodeRef` + fallback, caret bounds,
    /// custom positioning, etc.).
    Dynamic(Rc<dyn Fn() -> OverlayAnchor>),
}

impl AnchorSource {
    pub(crate) fn dynamic(resolver: impl Fn() -> OverlayAnchor + 'static) -> Self {
        Self::Dynamic(Rc::new(resolver))
    }

    pub(crate) fn resolve(&self) -> OverlayAnchor {
        match self {
            Self::Node(element) => element.node().map_or(OverlayAnchor::None, OverlayAnchor::Node),
            Self::Content(element) => element
                .node()
                .map_or(OverlayAnchor::None, OverlayAnchor::Content),
            Self::Beside { anchor, edges } => match (anchor.node(), edges.node()) {
                (Some(node), Some(edges)) => OverlayAnchor::Beside { node, edges },
                (Some(id), None) => OverlayAnchor::Node(id),
                _ => OverlayAnchor::None,
            },
            Self::Dynamic(resolver) => resolver(),
        }
    }
}

/// Returns whether a [`LayerPresence`]-managed overlay is currently in its exit
/// transition window (`rendered && !is_open`).
pub(crate) fn presence_closing(
    presence: LayerPresence,
    is_open: impl Fn() -> bool + Copy + 'static,
) -> impl Fn() -> bool + Copy + 'static {
    move || presence.rendered.get() && !is_open()
}

/// Preserves the tooltip/hover-card reduced-motion enter/exit style used by
/// `HoverLayer` (`Tooltip`, `HoverCard`) and `InfoTip`.
pub(crate) fn tooltip_enter_style(
    style: StyleRefinement,
    entered: bool,
    placement: LayerMotionPlacement,
    rtl: bool,
) -> StyleRefinement {
    if reduce_motion() {
        if is_desktop() {
            style.transition_none().opacity(1.0)
        } else {
            theme::transition_opacity(style, theme::MotionSpec::REDUCED_FADE)
                .opacity(if entered { 1.0 } else { 0.0 })
        }
    } else {
        theme::layer_enter_style(style, entered, placement, rtl)
    }
}

/// Returns a signal that starts `true` and flips to `false` on the next animation
/// frame, driving the exit transition for an overlay remounted outside a `modal()`.
pub(crate) fn exiting_entered() -> Signal<bool> {
    let entered = signal(true);
    let task = theme::schedule_enter_frame(move || {
        entered.try_set(false);
    });
    cleanup(move || {
        if let Some(t) = task {
            t.cancel();
        }
    });
    entered
}

/// Wraps an anchored overlay in a transparent full-window `modal()` while `open()`
/// is `true`, and unmounts the modal immediately on close while rendering the
/// exiting overlay outside `modal()` so the page becomes interactive at once.
pub(crate) fn anchored_modal<B: IntoElement + 'static>(
    open: impl Fn() -> bool + Copy + 'static,
    presentation: Option<ModalPresentation>,
    on_cancel: impl Fn() + 'static,
    make_backdrop: impl Fn() -> B + 'static,
    make_layer: impl Fn(bool) -> Overlay + 'static,
) -> AnyElement {
    let on_cancel = Rc::new(on_cancel);
    let make_backdrop = Rc::new(make_backdrop);
    let make_layer = Rc::new(make_layer);
    let make_layer_exit = Rc::clone(&make_layer);
    when(open, move || {
        let on_cancel = Rc::clone(&on_cancel);
        let mut dialog = modal()
            .animation(ModalAnimation::None)
            .close_on_escape(false)
            .close_on_backdrop_press(false)
            .close_on_swipe(false)
            .on_cancel(move || {
                if untracked(open) {
                    on_cancel();
                }
            });
        if let Some(presentation) = presentation {
            dialog = dialog.presentation(presentation);
        }
        dialog
            .child(make_backdrop())
            .child(make_layer(false))
            .into_element()
    })
    .otherwise(move || make_layer_exit(true).disabled(true).into_element())
    .into_element()
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum PointerA11yPolicy {
    InteractiveUnlessClosing,
    NonInteractive,
    Custom,
}

/// Builder for anchored floating overlays with exit-position freezing.
///
/// Tracks the last positioned `Bounds<Points>` reported by `on_position` while
/// open and switches to a synthetic frozen `OverlayAnchor::Bounds` during
/// `closing`, preventing closing overlays from jumping to `(0, 0)` if their
/// trigger unmounts, remounts with a new `NodeId`, or clears an external
/// `anchor_ref`.
pub(crate) struct AnchoredOverlay {
    anchor: AnchorSource,
    placement: Reactive<Placement>,
    align: Reactive<Align>,
    offset: Reactive<Points>,
    margin: Option<Reactive<Points>>,
    closing: Rc<dyn Fn() -> bool>,
    pointer_a11y: PointerA11yPolicy,
    cover: Option<(ElementRef, Rc<dyn Fn() -> bool>)>,
    on_position: Option<Rc<dyn Fn(&OverlayPosition)>>,
    frozen_bounds: Option<Signal<Option<Bounds<Points>>>>,
    freeze_enabled: Reactive<bool>,
}

impl AnchoredOverlay {
    pub(crate) fn new(anchor: AnchorSource, closing: impl Fn() -> bool + 'static) -> Self {
        Self {
            anchor,
            placement: Placement::Bottom.into_reactive(),
            align: Align::Center.into_reactive(),
            offset: px(0.).into_reactive(),
            margin: None,
            closing: Rc::new(closing),
            pointer_a11y: PointerA11yPolicy::InteractiveUnlessClosing,
            cover: None,
            on_position: None,
            frozen_bounds: None,
            freeze_enabled: true.into_reactive(),
        }
    }

    pub(crate) fn placement(mut self, placement: impl IntoReactive<Placement>) -> Self {
        self.placement = placement.into_reactive();
        self
    }

    pub(crate) fn align(mut self, align: impl IntoReactive<Align>) -> Self {
        self.align = align.into_reactive();
        self
    }

    pub(crate) fn offset(mut self, offset: impl IntoReactive<Points>) -> Self {
        self.offset = offset.into_reactive();
        self
    }

    pub(crate) fn margin(mut self, margin: impl IntoReactive<Points>) -> Self {
        self.margin = Some(margin.into_reactive());
        self
    }

    pub(crate) fn optional_margin(mut self, margin: Option<Points>) -> Self {
        if let Some(margin) = margin {
            self.margin = Some(margin.into_reactive());
        }
        self
    }

    pub(crate) fn cover(
        mut self,
        cover_ref: &ElementRef,
        shown: impl Fn() -> bool + 'static,
    ) -> Self {
        self.cover = Some((*cover_ref, Rc::new(shown)));
        self
    }

    pub(crate) fn on_position(mut self, listener: impl Fn(&OverlayPosition) + 'static) -> Self {
        self.on_position = Some(Rc::new(listener));
        self
    }

    pub(crate) fn non_interactive(mut self) -> Self {
        self.pointer_a11y = PointerA11yPolicy::NonInteractive;
        self
    }

    pub(crate) fn custom_pointer_a11y(mut self) -> Self {
        self.pointer_a11y = PointerA11yPolicy::Custom;
        self
    }

    pub(crate) fn frozen_bounds(mut self, frozen: Signal<Option<Bounds<Points>>>) -> Self {
        self.frozen_bounds = Some(frozen);
        self
    }

    pub(crate) fn freeze_enabled(mut self, enabled: impl IntoReactive<bool>) -> Self {
        self.freeze_enabled = enabled.into_reactive();
        self
    }

    pub(crate) fn build(self) -> Overlay {
        let frozen_bounds = self
            .frozen_bounds
            .unwrap_or_else(|| signal(None::<Bounds<Points>>));
        let freeze_enabled = self.freeze_enabled;
        let freeze_for_anchor = freeze_enabled.clone();
        let freeze_for_placement = freeze_enabled.clone();
        let freeze_for_align = freeze_enabled.clone();
        let freeze_for_offset = freeze_enabled.clone();
        let freeze_for_position = freeze_enabled.clone();
        let closing_for_overlay = Rc::clone(&self.closing);
        let closing_for_anchor = Rc::clone(&self.closing);
        let closing_for_placement = Rc::clone(&self.closing);
        let closing_for_align = Rc::clone(&self.closing);
        let closing_for_offset = Rc::clone(&self.closing);
        let closing_for_position = Rc::clone(&self.closing);
        let anchor_source = self.anchor;
        let placement = self.placement;
        let align = self.align;
        let offset = self.offset;
        let margin = self.margin;
        let on_position = self.on_position;

        let mut layer = overlay()
            .closing(move || closing_for_overlay())
            .anchor_to(move || {
                if closing_for_anchor() && freeze_for_anchor.get() {
                    if let Some(bounds) = frozen_bounds.get() {
                        return OverlayAnchor::Bounds(frozen_anchor_rect(bounds));
                    }
                }
                anchor_source.resolve()
            })
            .placement(move || {
                if closing_for_placement()
                    && freeze_for_placement.get()
                    && frozen_bounds.get().is_some()
                {
                    Placement::Bottom
                } else {
                    placement.get()
                }
            })
            .align(move || {
                if closing_for_align()
                    && freeze_for_align.get()
                    && frozen_bounds.get().is_some()
                {
                    Align::Start
                } else {
                    align.get()
                }
            })
            .offset(move || {
                if closing_for_offset()
                    && freeze_for_offset.get()
                    && frozen_bounds.get().is_some()
                {
                    px(0.)
                } else {
                    offset.get()
                }
            })
            .on_position(move |position: &OverlayPosition| {
                if !untracked(|| closing_for_position()) {
                    if untracked(|| freeze_for_position.get()) {
                        frozen_bounds.set(Some(position.bounds));
                    } else {
                        frozen_bounds.set(None);
                    }
                    if let Some(listener) = &on_position {
                        listener(position);
                    }
                }
            });

        if let Some(margin) = margin {
            let closing_for_margin = Rc::clone(&self.closing);
            let freeze_for_margin = freeze_enabled.clone();
            layer = layer.margin(move || {
                if closing_for_margin()
                    && freeze_for_margin.get()
                    && frozen_bounds.get().is_some()
                {
                    px(0.)
                } else {
                    margin.get()
                }
            });
        }

        if let Some((cover_ref, shown)) = self.cover {
            let closing_for_cover = Rc::clone(&self.closing);
            let freeze_for_cover = freeze_enabled;
            layer = layer.cover(&cover_ref, move || {
                !(closing_for_cover() && freeze_for_cover.get() && frozen_bounds.get().is_some())
                    && shown()
            });
        }

        match self.pointer_a11y {
            PointerA11yPolicy::InteractiveUnlessClosing => {
                let closing_for_pointer = Rc::clone(&self.closing);
                let closing_for_a11y = Rc::clone(&self.closing);
                let closing_for_disabled = Rc::clone(&self.closing);
                layer = layer
                    .pointer_events(move || {
                        if closing_for_pointer() {
                            PointerEvents::None
                        } else {
                            PointerEvents::Auto
                        }
                    })
                    .accessibility_elements_hidden(move || closing_for_a11y())
                    .disabled(move || closing_for_disabled());
            }
            PointerA11yPolicy::NonInteractive => {
                layer = layer
                    .pointer_events(PointerEvents::None)
                    .accessibility_elements_hidden(true)
                    .disabled(true);
            }
            PointerA11yPolicy::Custom => {}
        }

        layer
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nsh_core::geometry::{point, size};
    use nsh_core::overlay::{OverlayConfig, place, place_fitted};

    fn make_rect(x: f32, y: f32, width: f32, height: f32) -> Bounds<Points> {
        Bounds {
            origin: point(px(x), px(y)),
            size: size(px(width), px(height)),
        }
    }

    fn frozen_config() -> OverlayConfig {
        let mut config = OverlayConfig::default();
        config.placement = Placement::Bottom;
        config.align = Align::Start;
        config.offset = px(0.0);
        config.margin = px(0.0);
        config
    }

    #[test]
    fn frozen_anchor_preserves_exact_origin_for_place_and_place_fitted() {
        let areas = [
            make_rect(0.0, 0.0, 1280.0, 800.0),
            make_rect(0.0, 44.0, 390.0, 766.0),
            make_rect(8.0, 8.0, 784.0, 584.0),
        ];
        let boxes = [
            make_rect(8.0, 8.0, 160.0, 180.0),
            make_rect(180.0, 52.0, 220.0, 240.0),
            make_rect(1100.0, 500.0, 170.0, 290.0),
            make_rect(40.0, 620.0, 240.0, 170.0),
            make_rect(200.0, 300.0, 180.0, 40.0),
            make_rect(16.0, 44.0, 350.0, 720.0),
        ];
        let frozen_config = frozen_config();

        for area in areas {
            for bounds in boxes {
                if bounds.origin.x.0 < area.origin.x.0
                    || bounds.origin.y.0 < area.origin.y.0
                    || bounds.right().0 > area.right().0
                    || bounds.bottom().0 > area.bottom().0
                {
                    continue;
                }
                let anchor = frozen_anchor_rect(bounds);
                for rtl in [false, true] {
                    let placed = place(anchor, bounds.size, area, &frozen_config, rtl);
                    assert_eq!(
                        placed.origin, bounds.origin,
                        "place drifted for area={area:?} bounds={bounds:?} rtl={rtl}"
                    );
                    assert_eq!(placed.placement, Placement::Bottom);

                    let natural = size(bounds.size.width, Points(bounds.size.height.0 + 400.0));
                    let fitted = place_fitted(anchor, natural, area, &frozen_config, rtl);
                    assert_eq!(
                        fitted.origin, bounds.origin,
                        "place_fitted drifted for area={area:?} bounds={bounds:?} rtl={rtl}"
                    );
                    assert_eq!(fitted.placement, Placement::Bottom);
                }
            }
        }
    }

    #[test]
    fn frozen_anchor_handles_zero_and_negative_top_origin() {
        let area = make_rect(0.0, 0.0, 800.0, 600.0);
        let config = frozen_config();

        let at_top = make_rect(120.0, 0.0, 160.0, 200.0);
        let placed = place(frozen_anchor_rect(at_top), at_top.size, area, &config, false);
        assert_eq!(placed.origin, point(px(120.0), px(0.0)));

        // Embedded `overlays: "viewport"` container scrolled down a page: the
        // browser viewport top lies above the container (`area.origin.y < 0`)
        // and an overlay placed above the trigger can have `bounds.origin.y < 0`.
        let scrolled_area = make_rect(-200.0, -400.0, 1280.0, 800.0);
        let negative = make_rect(50.0, -120.0, 160.0, 200.0);
        let placed_neg = place(
            frozen_anchor_rect(negative),
            negative.size,
            scrolled_area,
            &config,
            false,
        );
        assert_eq!(placed_neg.origin, negative.origin);
        assert_eq!(placed_neg.placement, Placement::Bottom);

        let fitted_neg = place_fitted(
            frozen_anchor_rect(negative),
            size(negative.size.width, px(700.0)),
            scrolled_area,
            &config,
            false,
        );
        assert_eq!(fitted_neg.origin, negative.origin);
        assert_eq!(fitted_neg.placement, Placement::Bottom);
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn closing_overlay_keeps_position_when_anchor_unmounts() -> Result<(), String> {
        use nsh_core::prelude::*;
        use nsh_engine::EngineConfig;
        use nsh_testing::{Headless, windowed_root};

        #[component]
        fn ClosingFreezeScene() -> impl IntoElement {
            let anchor = element_ref();
            let open = signal(false);
            let rendered = signal(false);
            let mount_anchor = signal(true);
            let closing = move || rendered.get() && !open.get();

            view()
                .w_full()
                .h_full()
                .child(
                    view()
                        .flex_row()
                        .gap(px(8.))
                        .child(
                            view()
                                .role(AccessibilityRole::Button)
                                .label("Open")
                                .on_press(move || {
                                    mount_anchor.set(true);
                                    open.set(true);
                                    rendered.set(true);
                                })
                                .child(text("Open")),
                        )
                        .child(
                            view()
                                .role(AccessibilityRole::Button)
                                .label("CloseAndUnmountAnchor")
                                .on_press(move || {
                                    open.set(false);
                                    mount_anchor.set(false);
                                })
                                .child(text("CloseAndUnmountAnchor")),
                        ),
                )
                .child(when(
                    move || mount_anchor.get(),
                    move || {
                        view()
                            .element_ref(&anchor)
                            .absolute()
                            .left(px(120.))
                            .top(px(140.))
                            .w(px(100.))
                            .h(px(32.))
                            .test_id("anchor-box")
                            .child(text("Trigger"))
                    },
                ))
                .child(when(
                    move || rendered.get(),
                    move || {
                        AnchoredOverlay::new(AnchorSource::Content(anchor), closing)
                            .placement(Placement::Bottom)
                            .align(Align::Start)
                            .offset(px(6.))
                            .margin(px(8.))
                            .build()
                            .test_id("frozen-popup")
                            .w(px(160.))
                            .h(px(120.))
                            .child(text("Popup body"))
                    },
                ))
        }

        let mut config = EngineConfig::new(windowed_root::<ClosingFreezeScene>());
        config.environment.os = nsh_core::platform::Os::MacOs;
        config.environment.idiom = nsh_core::platform::Idiom::Desktop;
        let mut app = Headless::start(config).map_err(|e| e.to_string())?;

        app.wait_for("Open")?;
        app.press("Open")?;
        app.wait_for("Popup body")?;
        let open_layout = app
            .screen()
            .layout("id:frozen-popup")?
            .ok_or_else(|| "missing open popup layout".to_owned())?;
        assert!(
            (open_layout.bounds.origin.x.0 - 120.0).abs() < 2.0,
            "expected open popup x near 120, got {:?}",
            open_layout.bounds
        );
        assert!(
            (open_layout.bounds.origin.y.0 - 178.0).abs() < 2.0,
            "expected open popup y near 178 (140 + 32 + 6), got {:?}",
            open_layout.bounds
        );

        // Close the overlay AND unmount its anchor in the same press handler.
        app.press("CloseAndUnmountAnchor")?;
        let closing_layout = app
            .screen()
            .layout("id:frozen-popup")?
            .ok_or_else(|| "closing popup should remain mounted during exit".to_owned())?;
        assert!(
            (closing_layout.bounds.origin.x.0 - open_layout.bounds.origin.x.0).abs() < 1.0
                && (closing_layout.bounds.origin.y.0 - open_layout.bounds.origin.y.0).abs() < 1.0,
            "closing popup jumped from {:?} to {:?} after anchor unmount",
            open_layout.bounds,
            closing_layout.bounds
        );
        Ok(())
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn freeze_enabled_false_does_not_freeze_to_old_bounds_during_closing() -> Result<(), String> {
        use nsh_core::prelude::*;
        use nsh_engine::EngineConfig;
        use nsh_testing::{Headless, windowed_root};

        #[component]
        fn NoFreezeScene() -> impl IntoElement {
            let anchor = element_ref();
            let open = signal(false);
            let rendered = signal(false);
            let freeze = signal(true);
            let closing = move || rendered.get() && !open.get();

            view()
                .w_full()
                .h_full()
                .child(
                    view()
                        .flex_row()
                        .gap(px(8.))
                        .child(
                            view()
                                .role(AccessibilityRole::Button)
                                .label("Open")
                                .on_press(move || {
                                    freeze.set(true);
                                    open.set(true);
                                    rendered.set(true);
                                })
                                .child(text("Open")),
                        )
                        .child(
                            view()
                                .role(AccessibilityRole::Button)
                                .label("DisableFreezeAndClose")
                                .on_press(move || {
                                    freeze.set(false);
                                    open.set(false);
                                })
                                .child(text("DisableFreezeAndClose")),
                        ),
                )
                .child(
                    view()
                        .element_ref(&anchor)
                        .absolute()
                        .left(px(40.))
                        .top(px(60.))
                        .w(px(80.))
                        .h(px(30.))
                        .child(text("Anchor")),
                )
                .child(when(
                    move || rendered.get(),
                    move || {
                        AnchoredOverlay::new(
                            AnchorSource::dynamic(move || {
                                if freeze.get() {
                                    anchor.node().map_or(OverlayAnchor::None, OverlayAnchor::Node)
                                } else {
                                    OverlayAnchor::None
                                }
                            }),
                            closing,
                        )
                        .placement(Placement::Bottom)
                        .align(Align::Start)
                        .offset(px(6.))
                        .margin(px(8.))
                        .freeze_enabled(move || freeze.get())
                        .build()
                        .style_when(
                            move || !freeze.get(),
                            |s| s.left(px(260.)).top(px(200.)),
                        )
                        .test_id("nofreeze-popup")
                        .w(px(140.))
                        .h(px(80.))
                        .child(text("NoFreezeBody"))
                    },
                ))
        }

        let mut config = EngineConfig::new(windowed_root::<NoFreezeScene>());
        config.environment.os = nsh_core::platform::Os::MacOs;
        config.environment.idiom = nsh_core::platform::Idiom::Desktop;
        let mut app = Headless::start(config).map_err(|e| e.to_string())?;

        app.wait_for("Open")?;
        app.press("Open")?;
        app.wait_for("NoFreezeBody")?;
        let open_layout = app
            .screen()
            .layout("id:nofreeze-popup")?
            .ok_or_else(|| "missing open popup layout".to_owned())?;
        assert!(
            (open_layout.bounds.origin.x.0 - 40.0).abs() < 2.0,
            "expected open popup x near 40, got {:?}",
            open_layout.bounds
        );

        app.press("DisableFreezeAndClose")?;
        let closing_layout = app
            .screen()
            .layout("id:nofreeze-popup")?
            .ok_or_else(|| "missing closing popup layout".to_owned())?;
        assert!(
            (closing_layout.bounds.origin.x.0 - 260.0).abs() < 2.0
                && (closing_layout.bounds.origin.y.0 - 200.0).abs() < 2.0,
            "expected closing popup to follow live custom coords (260, 200) instead of frozen {:?}, got {:?}",
            open_layout.bounds,
            closing_layout.bounds
        );
        Ok(())
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn tab_skips_focusable_children_in_exiting_modal_and_closing_overlay() -> Result<(), String> {
        use nsh_core::prelude::*;
        use nsh_engine::EngineConfig;
        use nsh_testing::{Headless, windowed_root};

        #[component]
        fn ExitingTabOrderScene() -> impl IntoElement {
            let anchor = element_ref();
            let before_ref = element_ref();
            let open = signal(false);
            let rendered = signal(false);
            let before_focused = signal(false);
            let before_count = signal(0u32);
            let modal_exit_count = signal(0u32);
            let closing_overlay_count = signal(0u32);
            let after_count = signal(0u32);
            let closing = move || rendered.get() && !open.get();

            view()
                .w_full()
                .h_full()
                .gap(px(8.))
                .child(
                    view()
                        .flex_row()
                        .gap(px(8.))
                        .child(
                            view()
                                .role(AccessibilityRole::Button)
                                .focusable(true)
                                .label("Open")
                                .on_press(move || {
                                    open.set(true);
                                    rendered.set(true);
                                })
                                .child(text("Open")),
                        )
                        .child(
                            view()
                                .element_ref(&before_ref)
                                .role(AccessibilityRole::Button)
                                .focusable(true)
                                .label("Before")
                                .on_focus(move || before_focused.set(true))
                                .on_blur(move || before_focused.set(false))
                                .on_press(move || {
                                    before_count.update(|n| *n += 1);
                                    before_ref.focus();
                                })
                                .child(text("Before")),
                        ),
                )
                .child(
                    view()
                        .element_ref(&anchor)
                        .w(px(80.))
                        .h(px(28.))
                        .child(text("Anchor")),
                )
                .child(when(
                    move || rendered.get(),
                    move || {
                        anchored_modal(
                            move || open.get(),
                            None,
                            move || open.set(false),
                            move || view().absolute().inset_0().accessibility_elements_hidden(true),
                            move |is_exiting| {
                                overlay()
                                    .closing(move || is_exiting)
                                    .anchor_to(|| OverlayAnchor::None)
                                    .left(px(40.))
                                    .top(px(80.))
                                    .child(
                                        view()
                                            .flex_row()
                                            .gap(px(8.))
                                            .child(
                                                view()
                                                    .role(AccessibilityRole::Button)
                                                    .focusable(true)
                                                    .label("ModalClose")
                                                    .on_press(move || open.set(false))
                                                    .child(text("ModalClose")),
                                            )
                                            .child(
                                                view()
                                                    .test_id("modal-exit-btn")
                                                    .role(AccessibilityRole::Button)
                                                    .focusable(true)
                                                    .label("ModalExitBtn")
                                                    .on_press(move || {
                                                        modal_exit_count.update(|n| *n += 1);
                                                    })
                                                    .child(text("ModalExitBtn")),
                                            ),
                                    )
                            },
                        )
                    },
                ))
                .child(when(
                    move || rendered.get(),
                    move || {
                        AnchoredOverlay::new(AnchorSource::Node(anchor), closing)
                            .placement(Placement::Bottom)
                            .align(Align::Start)
                            .build()
                            .child(
                                view()
                                    .test_id("closing-overlay-btn")
                                    .role(AccessibilityRole::Button)
                                    .focusable(true)
                                    .label("ClosingOverlayBtn")
                                    .on_press(move || {
                                        closing_overlay_count.update(|n| *n += 1);
                                    })
                                    .child(text("ClosingOverlayBtn")),
                            )
                    },
                ))
                .child(
                    view()
                        .role(AccessibilityRole::Button)
                        .focusable(true)
                        .label("After")
                        .on_press(move || after_count.update(|n| *n += 1))
                        .child(text("After")),
                )
                .child(text(move || {
                    format!(
                        "open={} rendered={} bf={} bc={} me={} co={} after={}",
                        open.get(),
                        rendered.get(),
                        before_focused.get(),
                        before_count.get(),
                        modal_exit_count.get(),
                        closing_overlay_count.get(),
                        after_count.get(),
                    )
                }))
        }

        let mut config = EngineConfig::new(windowed_root::<ExitingTabOrderScene>());
        config.environment.os = nsh_core::platform::Os::MacOs;
        config.environment.idiom = nsh_core::platform::Idiom::Desktop;
        let mut app = Headless::start(config).map_err(|e| e.to_string())?;

        app.wait_for("Open")?;
        app.press("Open")?;
        app.wait_for("ModalClose")?;
        app.wait_for("ClosingOverlayBtn")?;
        app.press("ModalClose")?;
        app.wait_for("open=false rendered=true bf=false bc=0 me=0 co=0 after=0")?;
        assert!(
            app.screen().layout("id:modal-exit-btn")?.is_some(),
            "exiting modal button should stay mounted during exit"
        );
        assert!(
            app.screen().layout("id:closing-overlay-btn")?.is_some(),
            "closing anchored overlay button should stay mounted during exit"
        );

        app.press("Before")?;
        app.wait_for("open=false rendered=true bf=true bc=1 me=0 co=0 after=0")?;
        app.press_key("tab")?;
        app.press_key("enter")?;
        app.wait_for("open=false rendered=true bf=false bc=1 me=0 co=0 after=1")?;
        Ok(())
    }
}
