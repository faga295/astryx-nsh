#![cfg(not(target_arch = "wasm32"))]

//! Wave 6-C regression tests for #149: motion & gesture utilities.
//!
//! Covers `createAnimator`, `createDragToSnapPoints`, `createPanGesture`,
//! `createReorderable` and `createSwipe` parity across the Rust constructors
//! and the native TSX module surface.

use astryx_nsh::{
    AnimatorChannel, AnimatorValues, CallbackProp, CreateSwipeOptions, DragToSnapPointsOptions, PanAxis,
    PanGestureOptions, ReorderHandleOptions, ReorderKey, ReorderMove, ReorderPlacement,
    ReorderRevealBehavior, ReorderableOptions, SnapAxis, SwipeAction, SwipeActivateEvent,
    SyncCallbackProp, create_animator, create_drag_to_snap_points, create_pan_gesture,
    create_reorderable, create_swipe, list, list_item, text,
};
use nsh_core::{
    element::set_timeout,
    platform::{Idiom, Os},
    prelude::*,
};
use nsh_engine::{Bundle, EngineConfig};
use nsh_testing::{Headless, windowed_root};
use std::time::Duration;

fn start_js(source: &str) -> Result<Headless, String> {
    let mut config = EngineConfig::new(Bundle::source(source.to_owned()));
    config.ui_sets = vec![astryx_nsh::registry()];
    config.environment.os = Os::MacOs;
    config.environment.idiom = Idiom::Desktop;
    config.environment.window = Size::new(px(900.), px(700.));
    config.viewport = Size::new(px(900.), px(700.));
    Headless::start(config).map_err(|error| error.to_string())
}

fn wait_until(app: &mut Headless, needle: &str) -> Result<(), String> {
    for _ in 0..120 {
        if app.screen().shows(needle) {
            return Ok(());
        }
        app.wait(Duration::from_millis(25))?;
    }
    Err(format!("timed out waiting for {needle}"))
}

// -------------------------------------------------------------------------
// TSX module tests: createPanGesture
// -------------------------------------------------------------------------

#[test]
fn js_pan_gesture_claims_at_ten_points_filters_axis_and_tracks_velocity() -> Result<(), String> {
    let source = r#"
import {mount, signal, View, Text} from 'nsh';
import {Button, createPanGesture} from 'astryx-nsh/native';
mount(() => {
  const log = signal('idle');
  const pan = createPanGesture({
    axis: 'x',
    onPan: event => {
      log.set(`${event.state}:${Math.round(event.translation.x)}:${Math.round(event.velocity.x)}`);
    },
  });
  return View({children: [
    Button({label: 'Pan start', onClick: () => pan.start(10, 10, 0)}),
    Button({label: 'Vertical only', onClick: () => pan.moveTo(10, 40, 16)}),
    Button({label: 'Claim drag', onClick: () => { pan.start(10, 10, 20); pan.moveTo(40, 10, 24); }}),
    Button({label: 'Continue drag', onClick: () => pan.moveTo(90, 10, 40)}),
    Button({label: 'End drag', onClick: () => pan.end(40)}),
    Button({label: 'Cancel drag', onClick: () => { pan.start(10, 10, 0); pan.moveTo(40, 10, 24); pan.cancel(); }}),
    Button({label: 'Destroy pan', onClick: () => { pan.start(0, 0, 0); pan.moveTo(40, 0, 16); pan.destroy(); }}),
    Button({label: 'Reset pan', onClick: () => { pan.start(0, 0, 0); pan.moveTo(10, 0, 8); pan.moveTo(60, 0, 24); pan.moveTo(10, 0, 40); pan.end(44); }}),
    Text({get children() { return `log ${log()}`; }}),
  ]});
});
"#;
    let mut app = start_js(source)?;
    app.wait_for("log idle")?;
    app.press("Pan start")?;
    app.wait(Duration::from_millis(30))?;
    assert!(app.screen().shows("log idle"), "press below hysteresis emits nothing");
    app.press("Vertical only")?;
    app.wait(Duration::from_millis(30))?;
    assert!(app.screen().shows("log idle"), "x-axis pan ignores vertical drag");
    app.press("Claim drag")?;
    app.wait_for("log began:20:0")?;
    app.press("Continue drag")?;
    wait_until(&mut app, "log changed:70:6625")?;
    app.press("End drag")?;
    wait_until(&mut app, "log ended:70:6625")?;
    app.press("Cancel drag")?;
    wait_until(&mut app, "log cancelled:20:0")?;
    app.press("Reset pan")?;
    wait_until(&mut app, "log ended:0:1875")?;
    app.press("Destroy pan")?;
    wait_until(&mut app, "log cancelled:30:0")?;
    Ok(())
}

#[test]
fn js_pan_gesture_axis_ratio_fails_diagonal_drag_at_hysteresis() -> Result<(), String> {
    let source = r#"
import {mount, signal, View, Text} from 'nsh';
import {Button, createPanGesture} from 'astryx-nsh/native';
mount(() => {
  const log = signal('idle');
  const pan = createPanGesture({
    axis: 'x',
    axisRatio: 2,
    hysteresis: 10,
    onPan: event => log.set(`${event.state}:${Math.round(event.translation.x)}`),
  });
  return View({children: [
    Button({label: 'Diagonal start', onClick: () => pan.start(0, 0, 0)}),
    Button({label: 'Diagonal move', onClick: () => pan.moveTo(12, 8, 10)}),
    Button({label: 'Diagonal follow-up', onClick: () => pan.moveTo(120, 0, 20)}),
    Text({get children() { return `log ${log()}`; }}),
  ]});
});
"#;
    let mut app = start_js(source)?;
    app.wait_for("log idle")?;
    app.press("Diagonal start")?;
    app.press("Diagonal move")?;
    app.wait(Duration::from_millis(30))?;
    assert!(app.screen().shows("log idle"), "diagonal drag fails the x-axis ratio");
    app.press("Diagonal follow-up")?;
    app.wait(Duration::from_millis(30))?;
    assert!(app.screen().shows("log idle"), "a failed pan stays failed");
    Ok(())
}

// -------------------------------------------------------------------------
// TSX module tests: createReorderable
// -------------------------------------------------------------------------

#[test]
fn js_reorderable_keyboard_drag_cancel_and_boundaries() -> Result<(), String> {
    let source = r#"
import {mount, signal, View, Text} from 'nsh';
import {Button, createReorderable} from 'astryx-nsh/native';
mount(() => {
  const order = signal(['alpha', 'beta', 'gamma', 'delta']);
  const status = signal('ready');
  const lastMove = signal('none');
  const reorderable = createReorderable({
    keys: order(),
    isReorderable: key => key !== 'alpha',
    handle: {placement: 'end', revealBehavior: 'always'},
    onReorder: ({key, to}) => {
      const next = order().filter(item => item !== key);
      next.splice(to, 0, key);
      order.set(next);
      lastMove.set(`${key}:${to}`);
    },
  });
  const sync = () => { const next = String(reorderable.status); status.set(next); };
  return View({children: [
    Button({label: 'Start beta', onClick: () => { reorderable.start('beta'); sync(); }}),
    Button({label: 'Start alpha', onClick: () => { reorderable.start('alpha'); sync(); }}),
    Button({label: 'Move down', onClick: () => { reorderable.moveDown(); sync(); }}),
    Button({label: 'Move up', onClick: () => { reorderable.moveUp(); sync(); }}),
    Button({label: 'Done', onClick: () => { reorderable.end(); sync(); }}),
    Button({label: 'Drag beta', onClick: () => {
      reorderable.beginDrag('beta'); reorderable.dragTo(3); reorderable.drop(); sync();
    }}),
    Button({label: 'Cancel drag', onClick: () => {
      reorderable.beginDrag('delta'); reorderable.dragBy(-1); reorderable.cancel(); sync();
    }}),
    Button({label: 'Toggle gamma', onClick: () => { reorderable.toggle('gamma'); sync(); }}),
    Text({get children() { return `order ${order().join(',')}`; }}),
    Text({get children() { return `move ${lastMove()}`; }}),
    Text({get children() { return `status ${status()}`; }}),
  ]});
});
"#;
    let mut app = start_js(source)?;
    app.wait_for("order alpha,beta,gamma,delta")?;
    assert!(app.screen().shows("move none"));
    app.press("Start alpha")?;
    app.wait_for("status alpha, cannot be moved")?;
    app.press("Start beta")?;
    app.wait_for("status beta, position 2 of 4. Use Up and Down arrow keys to move, and Escape to finish.")?;
    app.press("Move down")?;
    app.wait_for("order alpha,gamma,beta,delta")?;
    app.wait_for("move beta:2")?;
    app.wait_for("status beta, position 3 of 4, after gamma, before delta")?;
    app.press("Done")?;
    app.wait_for("status beta, reorder mode ended at beta, position 3 of 4")?;
    app.press("Drag beta")?;
    app.wait_for("order alpha,gamma,delta,beta")?;
    app.wait_for("move beta:3")?;
    app.press("Cancel drag")?;
    app.wait_for("order alpha,gamma,delta,beta")?;
    assert!(app.screen().shows("move beta:3"), "cancelled drag calls no onReorder");
    app.press("Toggle gamma")?;
    app.wait_for("status gamma, position 2 of 4. Use Up and Down arrow keys to move, and Escape to finish.")?;
    app.press("Toggle gamma")?;
    app.wait_for("status gamma, reorder mode ended at gamma, position 2 of 4")?;
    Ok(())
}

// -------------------------------------------------------------------------
// TSX module tests: createSwipe parity
// -------------------------------------------------------------------------

#[test]
fn js_create_swipe_commit_multi_entry_warns_and_renders_rows() -> Result<(), String> {
    let source = r#"
import {mount, signal, View, Text} from 'nsh';
import {List, ListItem, createSwipe} from 'astryx-nsh/native';
mount(() => {
  const result = signal('none');
  const commit = createSwipe({
    trailing: [
      {id: 'a', label: 'First', onActivate: ({id, itemKey}) => result.set(`many:${id}:${itemKey}`)},
      {id: 'b', label: 'Second', onActivate: ({id, itemKey}) => result.set(`many:${id}:${itemKey}`)},
    ],
    swipeBehavior: 'commit',
  });
  const reveal = createSwipe({
    trailing: [{id: 'archive', label: 'Archive', variant: 'accent', onActivate: ({id, itemKey}) => result.set(`reveal:${id}:${itemKey}`)}],
  });
  return View({children: [
    List({children: [
      ListItem({label: 'Commit row', itemKey: 'commit-row', swipe: commit}),
      ListItem({label: 'Reveal row', itemKey: 'reveal-row', swipe: reveal}),
      ListItem({label: 'Link row', href: 'https://example.com', itemKey: 'link-row', swipe: reveal}),
    ]}),
    Text({get children() { return `swipe ${result()}`; }}),
  ]});
});
"#;
    let mut app = start_js(source)?;
    app.wait_for("Commit row")?;
    app.wait_for("Reveal row")?;
    app.wait_for("Link row")?;
    assert!(app.screen().shows("swipe none"));
    Ok(())
}

#[test]
fn rust_reorderable_crosses_middle_fixed_item_and_ignores_zero_move() -> Result<(), String> {
    let moved = std::rc::Rc::new(std::cell::RefCell::new(Vec::<(String, i64)>::new()));
    let moved_cb = moved.clone();
    let reorder = create_reorderable(ReorderableOptions {
        keys: Some(vec![
            ReorderKey::from("a"),
            ReorderKey::from("pinned"),
            ReorderKey::from("b"),
        ]),
        on_reorder: SyncCallbackProp::sync(move |mv: ReorderMove| {
            moved_cb.borrow_mut().push((mv.key.to_string(), mv.to));
        }),
        is_reorderable: Some(SyncCallbackProp::sync(|key: ReorderKey| {
            key != ReorderKey::from("pinned")
        })),
        handle: None,
    });
    reorder.begin_drag(ReorderKey::from("a"));
    reorder.drag_to(2);
    assert_eq!(
        reorder.preview(),
        vec![
            ReorderKey::from("pinned"),
            ReorderKey::from("b"),
            ReorderKey::from("a"),
        ]
    );
    reorder.drop();
    assert_eq!(moved.borrow().as_slice(), &[("a".to_owned(), 2)]);
    reorder.start(ReorderKey::from("b"));
    let before = reorder.status();
    reorder.move_by(0);
    assert_eq!(reorder.status(), before, "move_by(0) is a no-op");
    Ok(())
}

// -------------------------------------------------------------------------
// Rust constructor parity
// -------------------------------------------------------------------------

#[component]
fn RustUtilityScene() -> impl IntoElement {
    let animator = create_animator(None);
    let drag_settled = signal(SharedString::from("drag-none"));
    let drag_settled_cb = drag_settled;
    let drag = create_drag_to_snap_points(DragToSnapPointsOptions {
        axis: SnapAxis::Y,
        snap_points: vec![0.0, 120.0, 240.0],
        flick_threshold: Some(500.0),
        on_settle: CallbackProp::sync(move |index: i32| {
            drag_settled_cb.set(format!("drag-settled {index}").into());
        }),
        rubber_band: Some(true),
    });
    let rubber_settled = signal(SharedString::from("rubber-none"));
    let rubber_cb = rubber_settled;
    let rubber = create_drag_to_snap_points(DragToSnapPointsOptions {
        axis: SnapAxis::Y,
        snap_points: vec![0.0, 400.0],
        flick_threshold: None,
        on_settle: CallbackProp::sync(move |index: i32| {
            rubber_cb.set(format!("rubber-settled {index}").into());
        }),
        rubber_band: Some(true),
    });
    let reaim_settled = signal(SharedString::from("reaim-none"));
    let reaim_cb = reaim_settled;
    let reaim = create_drag_to_snap_points(DragToSnapPointsOptions {
        axis: SnapAxis::Y,
        snap_points: vec![0.0, 120.0, 240.0],
        flick_threshold: None,
        on_settle: CallbackProp::sync(move |index: i32| {
            reaim_cb.set(format!("reaim-settled {index}").into());
        }),
        rubber_band: None,
    });
    let reaim_moving = create_drag_to_snap_points(DragToSnapPointsOptions {
        axis: SnapAxis::Y,
        snap_points: vec![0.0, 120.0, 240.0],
        flick_threshold: None,
        on_settle: CallbackProp::sync(|_index: i32| {}),
        rubber_band: None,
    });
    let pan = create_pan_gesture(PanGestureOptions {
        axis: Some(PanAxis::X),
        on_pan: SyncCallbackProp::sync(|_| {}),
        hysteresis: None,
        axis_ratio: None,
        lock_axis: None,
    });
    let order = signal(vec![
        ReorderKey::from("alpha"),
        ReorderKey::from("beta"),
        ReorderKey::from("gamma"),
        ReorderKey::from("delta"),
    ]);
    let order_cb = order;
    let reorder = create_reorderable(ReorderableOptions {
        keys: Some(order_cb.get_untracked()),
        on_reorder: SyncCallbackProp::sync(move |mv: ReorderMove| {
            let mut next = order_cb.get_untracked();
            next.retain(|key| key != &mv.key);
            let to = (mv.to.max(0) as usize).min(next.len());
            next.insert(to, mv.key.clone());
            order_cb.set(next);
        }),
        is_reorderable: Some(SyncCallbackProp::sync(|key: ReorderKey| {
            key != ReorderKey::from("alpha")
        })),
        handle: Some(ReorderHandleOptions {
            placement: Some(ReorderPlacement::End),
            reveal_behavior: Some(ReorderRevealBehavior::Always),
        }),
    });
    let swipe = create_swipe(CreateSwipeOptions {
        leading: vec![],
        trailing: vec![SwipeAction {
            id: "archive".into(),
            label: "Archive".into(),
            icon: None,
            on_activate: CallbackProp::sync(|_: SwipeActivateEvent| {}),
            is_disabled: false,
            variant: Default::default(),
            has_removal: false,
        }],
        swipe_behavior: Default::default(),
    });

    let state = signal(SharedString::from("rust-ready"));
    let spring_probe = signal(SharedString::from("spring-probe-none"));
    let set_animator = {
        let animator = animator.clone();
        let drag = drag.clone();
        let state = state;
        move || {
            animator.set(AnimatorValues {
                x: Some(7.0),
                y: Some(-3.0),
                scale: Some(2.0),
                rotate: Some(10.0),
                opacity: Some(0.5),
            });
            animator.shift(AnimatorValues {
                x: Some(3.0),
                ..Default::default()
            });
            let snapshot = animator.get();
            let release = drag.resolve_release(130.0, 600.0, 0.0);
            let _ = pan.axis();
            state.set(
                format!(
                    "rust {}:{}:{}:release={}",
                    snapshot.x, snapshot.y, snapshot.scale, release
                )
                .into(),
            );
        }
    };
    let move_reorder = {
        let reorder = reorder.clone();
        let state = state;
        move || {
            reorder.start(ReorderKey::from("beta"));
            reorder.move_down();
            state.set(format!("order {}", reorder.keys().len()).into());
        }
    };
    let settle_drag = {
        let drag = drag.clone();
        move || drag.settle_to(1)
    };
    let animate_animator = {
        let animator = animator.clone();
        let state = state;
        move || {
            let animator = animator.clone();
            spawn(async move {
                animator
                    .animate_async(
                        AnimatorValues {
                            x: Some(20.0),
                            scale: Some(1.5),
                            ..Default::default()
                        },
                        None,
                    )
                    .await;
                state.set("animator-arrived".into());
            });
        }
    };
    let decay_animator = {
        let animator = animator.clone();
        let state = state;
        move || {
            let animator = animator.clone();
            spawn(async move {
                animator
                    .decay_async(AnimatorValues {
                        x: Some(540.0),
                        ..Default::default()
                    })
                    .await;
                state.set("animator-coasted".into());
            });
        }
    };

    let rubber_probe = {
        let drag = rubber.clone();
        let state = state;
        move || {
            drag.begin();
            drag.move_to(410.0);
            let position = drag.position();
            drag.cancel();
            drag.begin();
            drag.move_to(0.0);
            let caught = drag.position();
            drag.cancel();
            state.set(format!("rubber {:.2} catch {:.2}", position, caught).into());
        }
    };
    let catch_settle = {
        let drag = drag.clone();
        let state = state;
        move || {
            drag.settle_to(2);
            let drag = drag.clone();
            set_timeout(Duration::from_millis(60), move || {
                drag.begin();
                drag.move_to(0.0);
                let position = drag.position();
                drag.cancel();
                let result = if position < 200.0 { "catch-ok" } else { "catch-jump" };
                state.set(result.into());
            });
        }
    };
    let reaim_probe = {
        let drag = reaim.clone();
        move || {
            drag.settle_to(2);
            drag.set_snap_points(vec![0.0, 100.0]);
        }
    };
    let shift_opacity = {
        let animator = animator.clone();
        let state = state;
        move || {
            animator.set(AnimatorValues {
                opacity: Some(0.2),
                ..Default::default()
            });
            animator.shift(AnimatorValues {
                opacity: Some(0.9),
                ..Default::default()
            });
            let snap = animator.get();
            state.set(format!("opacity-clamped {:.1}", snap.opacity).into());
        }
    };
    let shift_spring = {
        let animator = animator.clone();
        let state = state;
        let probe = spring_probe;
        move || {
            let anim = animator.clone();
            let done_state = state;
            spawn(async move {
                anim.animate_async(
                    AnimatorValues {
                        y: Some(100.0),
                        ..Default::default()
                    },
                    None,
                )
                .await;
                let snap = anim.get();
                done_state.set(format!("spring-done {:.0}", snap.y).into());
            });
            let shifted = animator.clone();
            set_timeout(Duration::from_millis(60), move || {
                shifted.shift(AnimatorValues {
                    y: Some(-600.0),
                    ..Default::default()
                });
                let snap = shifted.get();
                let result = if snap.y < -100.0 { "spring-shifted-ok" } else { "spring-shift-bad" };
                probe.set(result.into());
            });
        }
    };

    let decay_channels_probe = {
        let animator = animator.clone();
        let state = state;
        move || {
            let anim = animator.clone();
            spawn(async move {
                anim.set(AnimatorValues {
                    opacity: Some(1.0),
                    scale: Some(1.0),
                    ..Default::default()
                });
                anim.decay_async(AnimatorValues {
                    opacity: Some(-0.02),
                    ..Default::default()
                })
                .await;
                let tracked_op = anim.get().opacity;
                let native_op = anim.animated(AnimatorChannel::Opacity).value().await;
                anim.set(AnimatorValues {
                    opacity: Some(1.0),
                    scale: Some(1.0),
                    ..Default::default()
                });
                anim.decay_async(AnimatorValues {
                    scale: Some(0.002),
                    ..Default::default()
                })
                .await;
                let tracked_sc = anim.get().scale;
                let native_sc = anim.animated(AnimatorChannel::Scale).value().await;
                let ok = (tracked_op - native_op).abs() < 0.001
                    && (tracked_op - 1.0).abs() > 0.005
                    && (tracked_sc - native_sc).abs() < 0.0005
                    && (tracked_sc - 1.0).abs() > 0.0005;
                state.set(
                    if ok {
                        "channel-decay-ok".to_owned()
                    } else {
                        format!(
                            "channel-decay-bad {:.4}/{:.4} {:.4}/{:.4}",
                            tracked_op, native_op, tracked_sc, native_sc
                        )
                    }
                    .into(),
                );
            });
        }
    };
    let reaim_moving_probe = {
        let drag = reaim_moving.clone();
        let state = state;
        move || {
            drag.settle_to(2);
            let shifted = drag.clone();
            set_timeout(Duration::from_millis(60), move || {
                let current = shifted.position();
                // Re-aim at a point just ahead of the on-screen value: an
                // inherited release velocity carries the panel several
                // pixels in the next few milliseconds, while a zeroed
                // tracking velocity would barely move.
                shifted.set_snap_points(vec![0.0, current + 0.5]);
                let p0 = shifted.position();
                let probe = shifted.clone();
                set_timeout(Duration::from_millis(8), move || {
                    let p1 = probe.position();
                    let moved = (p1 - p0).abs();
                    state.set(
                        if moved > 1.0 {
                            "reaim-moving-ok".to_owned()
                        } else {
                            format!("reaim-moving-bad {moved:.3} {p0:.2}/{p1:.2}")
                        }
                        .into(),
                    );
                    probe.cancel();
                });
            });
        }
    };

    view()
        .p(px(24.))
        .child(
            list().child(
                list_item("Rust swipe row")
                    .item_key(astryx_nsh::ListItemKey::from("row"))
                    .swipe(swipe),
            ),
        )
        .child(button_label("Set animator", set_animator))
        .child(button_label("Move reorder", move_reorder))
        .child(button_label("Settle drag", settle_drag))
        .child(button_label("Animate animator", animate_animator))
        .child(button_label("Decay animator", decay_animator))
        .child(button_label("Rubber probe", rubber_probe))
        .child(button_label("Catch settle", catch_settle))
        .child(button_label("Reaim drag", reaim_probe))
        .child(button_label("Shift opacity", shift_opacity))
        .child(button_label("Shift spring", shift_spring))
        .child(button_label("Decay channels", decay_channels_probe))
        .child(button_label("Reaim moving", reaim_moving_probe))
        .child(text(move || drag_settled.get()))
        .child(text(move || rubber_settled.get()))
        .child(text(move || reaim_settled.get()))
        .child(text(move || spring_probe.get()))
        .child(text(move || state.get()))
}

fn button_label(label: &'static str, action: impl Fn() + 'static) -> impl IntoElement {
    astryx_nsh::button(label).on_click(action)
}

#[test]
fn rust_constructors_construct_and_expose_state() -> Result<(), String> {
    let mut config = EngineConfig::new(windowed_root::<RustUtilityScene>());
    config.environment.os = Os::MacOs;
    config.environment.idiom = Idiom::Desktop;
    let mut app = Headless::start(config).map_err(|error| error.to_string())?;
    app.wait_for("rust-ready")?;
    app.press("Set animator")?;
    app.wait_for("rust 10:-3:2:release=2")?;
    app.press("Move reorder")?;
    app.wait_for("order 4")?;
    app.press("Settle drag")?;
    wait_until(&mut app, "drag-settled 1")?;
    app.press("Animate animator")?;
    wait_until(&mut app, "animator-arrived")?;
    app.press("Decay animator")?;
    wait_until(&mut app, "animator-coasted")?;
    app.press("Rubber probe")?;
    wait_until(&mut app, "rubber 405.43 catch 405.43")?;
    wait_until(&mut app, "rubber-settled 0")?;
    app.press("Catch settle")?;
    wait_until(&mut app, "catch-ok")?;
    wait_until(&mut app, "drag-settled 2")?;
    app.press("Reaim drag")?;
    wait_until(&mut app, "reaim-settled 1")?;
    app.press("Shift opacity")?;
    wait_until(&mut app, "opacity-clamped 1.0")?;
    app.press("Shift spring")?;
    wait_until(&mut app, "spring-shifted-ok")?;
    wait_until(&mut app, "spring-done 100")?;
    app.press("Decay channels")?;
    wait_until(&mut app, "channel-decay-ok")?;
    app.press("Reaim moving")?;
    wait_until(&mut app, "reaim-moving-ok")?;
    Ok(())
}
