#![cfg(not(target_arch = "wasm32"))]

use astryx_nsh::{
    ButtonSize, LayoutHeight, NodeContent, SliderOrientation, SliderValue, UseResizableOptions,
    alert_dialog, button, layout, layout_content, layout_panel, resize_handle, slider,
    use_resizable,
};
use nsh_core::{
    EventKind, EventPayload, Gradient, MountItem, NodeId, PointerType, ROOT_ID, ScrollBehavior,
    SnapAlignment, TouchEvent, TouchPhase, TouchPoint,
    geometry::{Axis, point, px, size},
    platform::{Idiom, Os},
    prelude::*,
};
use nsh_engine::{Bundle, EngineConfig};
use nsh_testing::{DragOptions, Headless, windowed_root};
use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
    time::Duration,
};

fn js_app(source: &str) -> Result<Headless, String> {
    let mut config = EngineConfig::new(Bundle::source(source.to_owned()));
    config.ui_sets = vec![astryx_nsh::registry()];
    config.environment.os = Os::MacOs;
    config.environment.idiom = Idiom::Desktop;
    config.viewport = size(px(900.0), px(700.0));
    Headless::start(config).map_err(|e| e.to_string())
}

fn rust_app<C: Component>() -> Result<Headless, String>
where
    C::Props: Default,
{
    let mut config = EngineConfig::new(windowed_root::<C>());
    config.environment.os = Os::Linux;
    config.environment.idiom = Idiom::Desktop;
    config.viewport = size(px(900.0), px(700.0));
    Headless::start(config).map_err(|e| e.to_string())
}

#[component]
fn OffsetSliderScene() -> impl IntoElement {
    let volume = signal(SliderValue::Single(50.));
    let vertical = signal(SliderValue::Single(50.));
    view()
        .pl(px(320.))
        .pt(px(120.))
        .gap(px(24.))
        .child(
            view().test_id("slider-box").w(px(300.)).child(
                slider()
                    .label("Volume")
                    .value(volume)
                    .width(Some(DefiniteLength::from(px(300.))))
                    .on_change(move |next: &SliderValue| volume.set(*next)),
            ),
        )
        .child(
            view().test_id("vslider-box").child(
                slider()
                    .label("Level")
                    .orientation(SliderOrientation::Vertical)
                    .value(vertical)
                    .on_change(move |next: &SliderValue| vertical.set(*next)),
            ),
        )
        .child(text(move || {
            let h = match volume.get() {
                SliderValue::Single(v) => v.round() as i64,
                SliderValue::Range([a, _]) => a.round() as i64,
            };
            let v = match vertical.get() {
                SliderValue::Single(v) => v.round() as i64,
                SliderValue::Range([a, _]) => a.round() as i64,
            };
            format!("H={h} V={v}")
        }))
}

#[test]
fn slider_pointer_clicks_and_drags_map_to_track_coordinates_when_offset() -> Result<(), String> {
    let mut app = rust_app::<OffsetSliderScene>()?;
    let touch_nodes = Arc::new(Mutex::new(Vec::<NodeId>::new()));
    {
        let touch_nodes = touch_nodes.clone();
        app.observe(move |_, batch| {
            let mut list = touch_nodes.lock().unwrap();
            for item in &batch.items {
                if let MountItem::Events { id, events } = item
                    && events.contains(EventKind::Touch)
                    && !list.contains(id)
                {
                    list.push(*id);
                }
            }
        });
    }
    app.wait_for("H=50 V=50")?;

    let find_track = |app: &Headless, expected_w: f32, expected_h: f32| -> Result<(NodeId, Bounds<Points>), String> {
        let candidates = touch_nodes.lock().unwrap().clone();
        app.screen()
            .layout_nodes()
            .into_iter()
            .find(|n| {
                candidates.contains(&n.id)
                    && (n.bounds.size.width.0 - expected_w).abs() <= 1.
                    && (n.bounds.size.height.0 - expected_h).abs() <= 1.
            })
            .map(|n| (n.id, n.bounds))
            .ok_or_else(|| format!("missing touch track with size {expected_w}x{expected_h}"))
    };

    let (track_id, track_bounds) = find_track(&app, 300., 20.)?;
    assert!(
        track_bounds.origin.x.0 >= 319.,
        "test requires non-zero root offset to reproduce #105: {track_bounds:?}"
    );

    let click_track =
        |app: &mut Headless, target: NodeId, origin: Point<Points>, local: Point<Points>| {
            let page = point(px(origin.x.0 + local.x.0), px(origin.y.0 + local.y.0));
            for (phase, path) in [
                (TouchPhase::Start, vec![target]),
                (TouchPhase::End, Vec::new()),
            ] {
                let touch = TouchEvent {
                    phase,
                    timestamp: 10.0,
                    points: vec![TouchPoint {
                        id: 1,
                        target,
                        path,
                        page,
                        location: local,
                        changed: true,
                        pointer_type: PointerType::Mouse,
                        pressure: TouchPoint::default_pressure(phase, true),
                        tilt_x: 0.0,
                        tilt_y: 0.0,
                        coalesced: Vec::new(),
                        eraser: false,
                        barrel: false,
                    }],
                    modifiers: Default::default(),
                    activated: None,
                };
                app.engine().control().dispatch_event(
                    ROOT_ID,
                    EventKind::Touch,
                    EventPayload::Touch(Box::new(touch)),
                );
            }
        };

    let slider_now = |screen: &nsh_testing::Screen, selector: &str| -> Option<f32> {
        screen
            .accessibility(Some(selector))
            .ok()
            .flatten()
            .and_then(|a| a.value)
            .and_then(|s| s.parse::<f32>().ok())
    };

    // Clicking at 75% of the 300px track must map near 75, NOT jump to 100.
    click_track(
        &mut app,
        track_id,
        track_bounds.origin,
        point(px(220.), px(track_bounds.size.height.0 / 2.)),
    );
    app.wait_until("slider click at 75%", Duration::from_secs(2), move |screen| {
        slider_now(screen, "role:adjustable[Volume]").is_some_and(|v| (70.0..=80.0).contains(&v))
    })?;

    // Clicking at 25% of the 300px track must map near 25, NOT jump to 100.
    click_track(
        &mut app,
        track_id,
        track_bounds.origin,
        point(px(80.), px(track_bounds.size.height.0 / 2.)),
    );
    app.wait_until("slider click at 25%", Duration::from_secs(2), move |screen| {
        slider_now(screen, "role:adjustable[Volume]").is_some_and(|v| (20.0..=30.0).contains(&v))
    })?;

    // Dragging the thumb +140px (half of 280px travel) should increase value by ~50.
    let before = slider_now(app.screen(), "role:adjustable[Volume]")
        .ok_or("missing Volume accessibility value")?;
    app.drag(
        "role:adjustable[Volume]",
        point(px(140.), px(0.)),
        DragOptions::default(),
    )?;
    app.wait_until(
        "slider thumb drag +50%",
        Duration::from_secs(2),
        move |screen| {
            slider_now(screen, "role:adjustable[Volume]")
                .is_some_and(|v| (v - (before + 50.)).abs() <= 5.)
        },
    )?;

    // Clicking near 75% down (25% from bottom) on the offset vertical slider must map near 25.
    let (vtrack_id, vtrack_bounds) = find_track(&app, 20., 160.)?;
    assert!(
        vtrack_bounds.origin.y.0 >= 120.,
        "vertical slider must be offset vertically: {vtrack_bounds:?}"
    );
    click_track(
        &mut app,
        vtrack_id,
        vtrack_bounds.origin,
        point(px(vtrack_bounds.size.width.0 / 2.), px(115.)),
    );
    app.wait_until(
        "vertical slider click at 25%",
        Duration::from_secs(2),
        move |screen| {
            slider_now(screen, "role:adjustable[Level]").is_some_and(|v| (20.0..=30.0).contains(&v))
        },
    )
}

#[component]
fn ResizableSidebarScene() -> impl IntoElement {
    let sidebar = use_resizable(
        UseResizableOptions::new(240.)
            .min_size(160.)
            .max_size(360.)
            .collapsible(true)
            .snaps(vec![200., 280.]),
    );
    view().w(px(640.)).h(px(280.)).child(
        layout()
            .height(LayoutHeight::Fill)
            .start(Some(NodeContent::List(vec![
                NodeContent::new(move || {
                    layout_panel()
                        .resizable(move || Some(sidebar.controller()))
                        .has_divider(false)
                        .children(Some(NodeContent::new(|| text("Sidebar"))))
                }),
                NodeContent::new(move || {
                    resize_handle("Resize sidebar")
                        .direction(Some(Axis::Horizontal))
                        .has_divider(true)
                        .resizable(move || Some(sidebar.controller()))
                }),
            ])))
            .content(Some(NodeContent::new(move || {
                layout_content().children(Some(NodeContent::new(move || {
                    view()
                        .gap(px(8.))
                        .child(text(move || {
                            format!(
                                "Size={} Collapsed={}",
                                sidebar.size().round() as i32,
                                sidebar.is_collapsed()
                            )
                        }))
                        .child(
                            button("Expand sidebar")
                                .size(ButtonSize::Sm)
                                .on_click(move || sidebar.expand()),
                        )
                        .child(
                            button("Collapse sidebar")
                                .size(ButtonSize::Sm)
                                .on_click(move || sidebar.collapse()),
                        )
                })))
            }))),
    )
}

#[test]
fn use_resizable_supports_snaps_pointer_drag_collapse_and_expand() -> Result<(), String> {
    let mut app = rust_app::<ResizableSidebarScene>()?;
    app.wait_for("Size=240 Collapsed=false")?;

    // Dragging +36px (240 -> 276, within 12px snap threshold of 280) snaps to 280.
    app.drag(
        "role:adjustable[Resize sidebar]",
        point(px(36.), px(0.)),
        DragOptions::default(),
    )?;
    app.wait_for("Size=280 Collapsed=false")?;

    // Dragging -210px past collapse threshold collapses the sidebar to 0.
    app.drag(
        "role:adjustable[Resize sidebar]",
        point(px(-210.), px(0.)),
        DragOptions::default(),
    )?;
    app.wait_for("Size=0 Collapsed=true")?;

    // Calling expand() restores the last expanded width (280).
    app.press("role:button[Expand sidebar]")?;
    app.wait_for("Size=280 Collapsed=false")?;

    // Keyboard navigation steps through snap points (280 -> 200) and bounds (Home=160, End=360).
    // Expand sidebar is focused after clicking it; Shift+Tab moves back to Resize sidebar.
    app.press_key("shift+tab")?;
    app.press_key("left")?;
    app.wait_for("Size=200 Collapsed=false")?;
    app.press_key("home")?;
    app.wait_for("Size=160 Collapsed=false")?;
    app.press_key("end")?;
    app.wait_for("Size=360 Collapsed=false")?;

    // Enter toggles collapse when collapsible is enabled.
    app.press_key("return")?;
    app.wait_for("Size=0 Collapsed=true")?;
    app.press_key("return")?;
    app.wait_for("Size=360 Collapsed=false")
}

#[test]
fn resize_handle_handles_single_step_same_timestamp_pointer_drag() -> Result<(), String> {
    let mut app = js_app(
        r#"
import {mount, signal, View, Text} from 'nsh';
import {ResizeHandle} from 'astryx-nsh/native';
mount(() => {
  const width = signal(200);
  return View({class: 'flex-row', style: {width: 600, height: 200}, children: [
    View({get style() { return {width: width()}; }, children: Text({get children() { return `Width=${Math.round(width())}`; }})}),
    ResizeHandle({
      direction: 'horizontal',
      hasDivider: true,
      get size() { return width(); },
      minSize: 120,
      maxSize: 400,
      onResize: ({size}) => width.set(size),
      label: 'Resize sidebar',
    }),
    View({class: 'flex-1'}),
  ]});
});
"#,
    )?;
    app.wait_for("Width=200")?;
    let handle_id = app.screen().id("role:adjustable[Resize sidebar]")?;
    let handle_bounds = app
        .screen()
        .layout("role:adjustable[Resize sidebar]")?
        .ok_or("missing Resize sidebar layout")?
        .bounds;
    let start = handle_bounds.center();
    let end = point(px(start.x.0 + 80.), start.y);

    // Simulate a single-step web mouse drag whose down/move/up share the exact same timestamp
    // (which PanGesture::update drops via `touch.timestamp == lt && n == ln`).
    let send = |app: &mut Headless, phase: TouchPhase, at: Point<Points>, path: Vec<NodeId>| {
        let touch = TouchEvent {
            phase,
            timestamp: 100.0,
            points: vec![TouchPoint {
                id: 1,
                target: handle_id,
                path,
                page: at,
                location: point(
                    px(at.x.0 - handle_bounds.origin.x.0),
                    px(at.y.0 - handle_bounds.origin.y.0),
                ),
                changed: true,
                pointer_type: PointerType::Mouse,
                pressure: TouchPoint::default_pressure(phase, true),
                tilt_x: 0.0,
                tilt_y: 0.0,
                coalesced: Vec::new(),
                eraser: false,
                barrel: false,
            }],
            modifiers: Default::default(),
            activated: None,
        };
        app.engine().control().dispatch_event(
            ROOT_ID,
            EventKind::Touch,
            EventPayload::Touch(Box::new(touch)),
        );
    };

    send(&mut app, TouchPhase::Start, start, vec![handle_id]);
    send(&mut app, TouchPhase::Move, end, Vec::new());
    send(&mut app, TouchPhase::End, end, Vec::new());

    app.wait_for("Width=280")
}

#[component]
fn AlertDialogEscapeScene() -> impl IntoElement {
    let open = signal(true);
    let closed_count = signal(0);
    let action_count = signal(0);
    view()
        .child(
            alert_dialog()
                .is_open(open)
                .title("Delete item?")
                .description("This action cannot be undone.")
                .action_label("Delete")
                .on_open_change(move |next: &bool| {
                    if !*next {
                        closed_count.update(|n| *n += 1);
                    }
                    open.set(*next);
                })
                .on_action(move || action_count.update(|n| *n += 1)),
        )
        .child(text(move || {
            format!(
                "Open={} Closed={} Action={}",
                open.get(),
                closed_count.get(),
                action_count.get()
            )
        }))
}

#[test]
fn modal_alert_dialog_ignores_escape_and_requires_explicit_cancel_or_action() -> Result<(), String> {
    let mut app = rust_app::<AlertDialogEscapeScene>()?;
    app.wait_for("role:alertdialog[Delete item?]")?;
    app.wait_for("Open=true Closed=0 Action=0")?;

    // Pressing Escape must NOT dismiss a modal AlertDialog (#107).
    app.press_key("escape")?;
    app.press_key("escape")?;
    assert!(app.screen().matches("role:alertdialog[Delete item?]")?);
    app.wait_for("Open=true Closed=0 Action=0")?;

    // Action button fires onAction and lets the caller decide when to close.
    app.press("role:button[Delete]")?;
    app.wait_for("Open=true Closed=0 Action=1")?;
    assert!(app.screen().matches("role:alertdialog[Delete item?]")?);

    // Explicit Cancel emits onOpenChange(false) and closes the dialog.
    app.press("role:button[Cancel]")?;
    app.wait_for_gone("role:alertdialog[Delete item?]", Duration::from_secs(2))?;
    app.wait_for("Open=false Closed=1 Action=1")
}

#[test]
fn carousel_applies_has_edge_fade_masks_and_has_snap_scroll_behavior() -> Result<(), String> {
    let mut app = js_app(
        r#"
import {mount, View, Text} from 'nsh';
import {Carousel, Card} from 'astryx-nsh/native';
const items = ['Design', 'Develop', 'Test', 'Deploy', 'Monitor'];
mount(() => View({style: {width: 500, gap: 16}, children: [
  Carousel({
    gap: 2,
    hasSnap: true,
    hasButtons: false,
    label: 'Workflow steps',
    children: items.map(title => Card({padding: 3, width: 200, children: Text({children: title})})),
  }),
  Carousel({
    gap: 2,
    hasEdgeFade: false,
    hasSnap: false,
    hasButtons: false,
    label: 'Plain strip',
    children: items.map(title => Card({padding: 3, width: 200, children: Text({children: title})})),
  }),
]}));
"#,
    )?;

    let behaviors = Arc::new(Mutex::new(HashMap::<NodeId, ScrollBehavior>::new()));
    let masks = Arc::new(Mutex::new(HashMap::<NodeId, Vec<Gradient>>::new()));
    {
        let behaviors = behaviors.clone();
        let masks = masks.clone();
        app.observe(move |_, batch| {
            let mut bmap = behaviors.lock().unwrap();
            let mut mmap = masks.lock().unwrap();
            for item in &batch.items {
                match item {
                    MountItem::ScrollBehavior { id, behavior } => {
                        bmap.insert(*id, (**behavior).clone());
                    }
                    MountItem::ViewStyle { id, style } => {
                        let list = style
                            .effects
                            .as_deref()
                            .map(|e| e.mask_images.clone())
                            .unwrap_or_default();
                        mmap.insert(*id, list);
                    }
                    _ => {}
                }
            }
        });
    }

    app.wait_for("role:group[Workflow steps]")?;
    app.wait_for("role:group[Plain strip]")?;
    app.wait_for("Design")?;

    let snap_scroller = app.screen().id("role:group[Workflow steps]")?;
    let plain_scroller = app.screen().id("role:group[Plain strip]")?;

    // Wait for layout to compute overflow and emit edge-fade mask on Workflow steps.
    app.wait_until("edge fade mask on overflowing carousel", Duration::from_secs(2), |_| {
        masks
            .lock()
            .unwrap()
            .get(&snap_scroller)
            .is_some_and(|m| !m.is_empty())
    })?;

    // hasSnap=true enables paging snap with Start alignment; hasSnap=false leaves paging off.
    let snap_behavior = behaviors
        .lock()
        .unwrap()
        .get(&snap_scroller)
        .cloned()
        .ok_or("missing ScrollBehavior for Workflow steps")?;
    assert!(snap_behavior.paging, "hasSnap=true must enable scroll snapping");
    assert_eq!(snap_behavior.snap_alignment, SnapAlignment::Start);

    let plain_paging = behaviors
        .lock()
        .unwrap()
        .get(&plain_scroller)
        .is_some_and(|b| b.paging);
    assert!(!plain_paging, "hasSnap=false must not enable scroll snapping");

    // hasEdgeFade=true (default) produces a trailing fade (3 stops) at offset 0.
    let initial_mask = masks.lock().unwrap().get(&snap_scroller).cloned().unwrap_or_default();
    assert_eq!(initial_mask.len(), 1);
    assert_eq!(initial_mask[0].stops.len(), 3);
    assert_eq!(initial_mask[0].stops[0].color, black().into());
    assert_eq!(initial_mask[0].stops[2].color, transparent_black().into());

    // hasEdgeFade=false leaves mask_images empty even when overflowing.
    let plain_mask = masks.lock().unwrap().get(&plain_scroller).cloned().unwrap_or_default();
    assert!(plain_mask.is_empty(), "hasEdgeFade=false must not apply a mask");

    // Scrolling into the middle enables fade on both leading and trailing edges (4 stops).
    app.scroll("role:group[Workflow steps]", px(200.))?;
    app.wait_until("middle both-edge fade mask", Duration::from_secs(2), |_| {
        masks
            .lock()
            .unwrap()
            .get(&snap_scroller)
            .is_some_and(|m| m.len() == 1 && m[0].stops.len() == 4)
    })?;

    // Scrolling to the end keeps only the leading fade (3 stops starting transparent).
    app.scroll("role:group[Workflow steps]", px(1200.))?;
    app.wait_until("end leading-only fade mask", Duration::from_secs(2), |_| {
        masks
            .lock()
            .unwrap()
            .get(&snap_scroller)
            .is_some_and(|m| {
                m.len() == 1
                    && m[0].stops.len() == 3
                    && m[0].stops[0].color == transparent_black().into()
                    && m[0].stops[2].color == black().into()
            })
    })
}
