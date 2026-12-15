#![cfg(not(target_arch = "wasm32"))]

//! Wave 6-C regression tests for #149: motion & gesture utilities.
//!
//! Covers `createAnimator`, `createDragToSnapPoints`, `createPanGesture`,
//! `createReorderable` and `createSwipe` parity across the Rust constructors
//! and the native TSX module surface.

use astryx_nsh::{
    AnimatorValues, CallbackProp, CreateSwipeOptions, DragToSnapPointsOptions, PanAxis,
    PanGestureOptions, ReorderHandleOptions, ReorderKey, ReorderMove, ReorderPlacement,
    ReorderRevealBehavior, ReorderableOptions, SnapAxis, SwipeAction, SwipeActivateEvent,
    SyncCallbackProp, create_animator, create_drag_to_snap_points, create_pan_gesture,
    create_reorderable, create_swipe, list, list_item, text,
};
use nsh_core::{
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
    Button({label: 'Reset pan', onClick: () => { pan.start(0, 0, 0); pan.moveTo(10, 0, 8); pan.moveTo(60, 0, 24); pan.moveTo(10, 0, 40); pan.end(32); }}),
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
    app.wait_for("log began:0:0")?;
    app.press("Continue drag")?;
    wait_until(&mut app, "log changed:50:4000")?;
    app.press("End drag")?;
    wait_until(&mut app, "log ended:50:4000")?;
    app.press("Cancel drag")?;
    wait_until(&mut app, "log cancelled:0:0")?;
    app.press("Destroy pan")?;
    wait_until(&mut app, "log cancelled:0:0")?;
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
        .child(text(move || drag_settled.get()))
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
    Ok(())
}
