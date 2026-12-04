#![cfg(not(target_arch = "wasm32"))]

use std::{
    cell::RefCell,
    future::poll_fn,
    rc::Rc,
    task::{Poll, Waker},
    time::Duration,
};

use astryx_nsh::{
    BannerCollapsible, BannerStatus, CallbackProp, CollapsibleConfig, NodeContent, SpacingStep,
    banner, button, resize_handle, scrollable_area,
};
use nsh_core::{
    element::Settles,
    platform::{Idiom, Os},
    prelude::*,
};
use nsh_engine::{Bundle, EngineConfig};
use nsh_testing::{DragOptions, Headless, windowed_root};

#[derive(Default)]
struct PendingAction {
    result: Option<Result<Settles, String>>,
    waker: Option<Waker>,
}

#[component]
fn AsyncButtonScene() -> impl IntoElement {
    let calls = signal(0);
    let errors = signal(0);
    let pending = stored(None::<Rc<RefCell<PendingAction>>>);
    let settle = move |reject: bool| {
        if let Some(action) = pending.get() {
            let wake = {
                let mut action = action.borrow_mut();
                action.result = Some(if reject {
                    Err("expected failure".into())
                } else {
                    Ok(Settles)
                });
                action.waker.take()
            };
            if let Some(waker) = wake {
                waker.wake();
            }
        }
    };
    view()
        .child(
            button("Async save")
                .on_click(move || calls.update(|value| *value += 1))
                .click_action(CallbackProp::new(move |_event| {
                    let action = Rc::new(RefCell::new(PendingAction::default()));
                    pending.replace(Some(action.clone()));
                    poll_fn(move |cx| {
                        let mut action = action.borrow_mut();
                        if let Some(result) = action.result.take() {
                            Poll::Ready(result)
                        } else {
                            action.waker = Some(cx.waker().clone());
                            Poll::Pending
                        }
                    })
                }))
                .on_action_error(move |_: &SharedString| errors.update(|value| *value += 1)),
        )
        .child(button("Complete").on_click(move || settle(false)))
        .child(button("Reject").on_click(move || settle(true)))
        .child(text(move || {
            format!("Calls: {} Errors: {}", calls.get(), errors.get())
        }))
}

#[test]
fn button_action_holds_busy_deduplicates_and_recovers_after_success_or_failure()
-> Result<(), String> {
    let mut app = start::<AsyncButtonScene>()?;
    app.wait_for("Async save")?;
    let selector = "role:button[Async save]";
    let before = app.screen().layout(selector)?.unwrap().bounds;
    app.press_key("tab")?;
    app.press_key("return")?;
    app.wait_for("Calls: 1 Errors: 0")?;
    wait_busy(&mut app, true)?;
    assert_eq!(app.screen().layout(selector)?.unwrap().bounds, before);
    assert!(
        !app.screen()
            .accessibility(Some(selector))?
            .unwrap()
            .disabled
    );
    app.press_key("return")?;
    app.press("Async save")?;
    assert!(app.screen().shows("Calls: 1 Errors: 0"));
    app.press("Complete")?;
    wait_busy(&mut app, false)?;
    app.press("Async save")?;
    app.wait_for("Calls: 2 Errors: 0")?;
    app.press("Reject")?;
    app.wait_for("Calls: 2 Errors: 1")?;
    wait_busy(&mut app, false)?;
    app.press("Async save")?;
    app.wait_for("Calls: 3 Errors: 1")?;
    wait_busy(&mut app, true)
}

fn wait_busy(app: &mut Headless, busy: bool) -> Result<(), String> {
    app.wait_until("button busy state", Duration::from_secs(2), move |screen| {
        screen
            .accessibility(Some("role:button[Async save]"))
            .ok()
            .flatten()
            .is_some_and(|node| node.busy == busy)
    })
}

#[component]
fn BannerConfigScene() -> impl IntoElement {
    let open = signal(false);
    let requested = signal(false);
    let on_change = CallbackProp::sync(move |next: bool| requested.set(next));
    view()
        .child(
            banner("Legacy title", BannerStatus::Info)
                .title(NodeContent::element(view().child(text("Rich notice"))))
                .description(NodeContent::element(text("Rich description")))
                .open(Some(true))
                .collapsible(move || {
                    BannerCollapsible::Config(CollapsibleConfig {
                        is_open: Some(open.get()),
                        on_open_change: Some(on_change.clone()),
                        ..Default::default()
                    })
                })
                .expand_label("Expand details")
                .collapse_label("Collapse details")
                .child(text("Controlled details"))
                .child(text("Second controlled detail")),
        )
        .child(button("Apply request").on_click(move || open.set(requested.get())))
        .child(text(move || format!("Requested: {}", requested.get())))
        .child(
            banner("Starts expanded", BannerStatus::Info)
                .collapsible(CollapsibleConfig {
                    default_is_open: Some(true),
                    ..Default::default()
                })
                .child(text("Initially visible")),
        )
        .child(
            banner("Always expanded", BannerStatus::Info)
                .collapsible(false)
                .child(text("Always visible")),
        )
}

#[test]
fn banner_config_keeps_controlled_state_and_renders_rich_slots() -> Result<(), String> {
    let mut app = start::<BannerConfigScene>()?;
    app.wait_for("Rich notice")?;
    app.wait_for("Rich description")?;
    assert!(app.screen().shows("Initially visible"));
    assert!(app.screen().shows("Always visible"));
    assert!(
        !app.screen().shows("Controlled details"),
        "config isOpen overrides legacy open"
    );
    app.press("Expand details")?;
    app.wait_for("Requested: true")?;
    assert!(
        !app.screen().shows("Controlled details"),
        "controlled callback does not mutate local state"
    );
    app.press("Apply request")?;
    app.wait_for("Controlled details")?;
    app.wait_for("Second controlled detail")?;
    app.press("Collapse details")?;
    app.wait_for("Requested: false")?;
    assert!(app.screen().shows("Controlled details"));
    app.press("Apply request")?;
    app.wait_for_gone("Controlled details", Duration::from_secs(2))
}

#[component]
fn PaddingScene() -> impl IntoElement {
    scrollable_area("Outer")
        .test_id("outer")
        .width(Some(DefiniteLength::from(px(240.))))
        .height(Some(DefiniteLength::from(px(100.))))
        .padding(SpacingStep::from(4.))
        .child(
            scrollable_area("Inner")
                .test_id("inner")
                .height(Some(DefiniteLength::from(px(80.))))
                .is_full_bleed(true)
                .padding(SpacingStep::from(2.))
                .padding_inline(SpacingStep::from(3.))
                .padding_inline_start(SpacingStep::from(1.))
                .child(view().test_id("marker").size(px(10.))),
        )
}

#[test]
fn scrollable_area_resolves_spacing_edges_and_escapes_inherited_padding() -> Result<(), String> {
    let mut app = start::<PaddingScene>()?;
    app.wait_for("id:marker")?;
    let outer = app.screen().layout("id:outer")?.unwrap().bounds;
    let inner = app.screen().layout("id:inner")?.unwrap().bounds;
    let marker = app.screen().layout("id:marker")?.unwrap().bounds;
    assert_eq!(
        inner.origin, outer.origin,
        "first child's block and inline bleed"
    );
    assert_eq!(inner.size.width, outer.size.width);
    assert_eq!(
        marker.origin.x - inner.origin.x,
        px(4.),
        "edge padding wins over inline and all padding"
    );
    assert_eq!(
        marker.origin.y - inner.origin.y,
        px(8.),
        "default padding uses four-point steps"
    );
    Ok(())
}

#[component]
fn ThinHandleScene() -> impl IntoElement {
    let size = signal(120.);
    view()
        .flex_row()
        .h(px(80.))
        .child(view().test_id("before-handle").w(px(100.)))
        .child(
            resize_handle("Thin handle")
                .test_id("thin-seam")
                .size(size)
                .min_size(80.)
                .max_size(180.)
                .on_resize(move |value: &f32| size.set(*value)),
        )
        .child(
            view()
                .test_id("after-handle")
                .child(text(move || format!("Pane: {}", size.get()))),
        )
}

#[test]
fn zero_width_handle_keeps_a_keyboard_target_without_consuming_layout_space() -> Result<(), String>
{
    // The headless driver's raw key notifications currently model Linux.
    let mut config = EngineConfig::new(windowed_root::<ThinHandleScene>());
    config.environment.os = Os::Linux;
    config.environment.idiom = Idiom::Desktop;
    let mut app = Headless::start(config).map_err(|error| error.to_string())?;
    app.wait_for("Pane: 120")?;
    app.wait_for("role:adjustable[Thin handle]")?;
    let before = app.screen().layout("id:before-handle")?.unwrap().bounds;
    let after = app.screen().layout("id:after-handle")?.unwrap().bounds;
    assert_eq!(
        after.origin.x,
        before.origin.x + before.size.width,
        "the handle takes no space between adjacent panes"
    );
    assert_eq!(
        app.screen()
            .layout("role:adjustable[Thin handle]")?
            .unwrap()
            .bounds
            .size
            .width,
        px(16.)
    );
    app.press_key("tab")?;
    app.press_key("right")?;
    app.wait_for("Pane: 130")
}

fn start<C: Component>() -> Result<Headless, String>
where
    C::Props: Default,
{
    let mut config = EngineConfig::new(windowed_root::<C>());
    config.environment.os = Os::MacOs;
    config.environment.idiom = Idiom::Desktop;
    Headless::start(config).map_err(|error| format!("start controls: {error}"))
}

fn start_js_controls(source: &str) -> Result<Headless, String> {
    let mut config = EngineConfig::new(Bundle::source(source.to_owned()));
    config.ui_sets = vec![astryx_nsh::registry()];
    config.environment.os = Os::Android;
    config.environment.idiom = Idiom::Phone;
    Headless::start(config).map_err(|error| error.to_string())
}

#[test]
fn javascript_control_content_primitives_paint_and_children_use_nullish_fallback()
-> Result<(), String> {
    let mut app = start_js_controls(
        r#"
import {mount, signal, View} from 'nsh';
import {Banner, Button} from 'astryx-nsh/native';
mount(() => {
  const fallback = signal(false);
  return View({children: [
    Banner({status: 'info', title: 'Plain title', description: 'Plain description',
      icon: 'I', endContent: 'Plain action', collapsible: false, children: 'Plain details'}),
    Button({label: 'Primitive button', icon: '+', endContent: 'After',
      get children() { return fallback() ? null : 'Custom button text'; }}),
    Button({label: 'Empty override label', children: ''}),
    Button({label: 'Boolean override label', children: false}),
    Button({label: 'Numeric override label', children: 0}),
    Button({label: 'No adornments', children: 'Same content'}),
    Button({label: 'Empty adornments', children: 'Same content',
      get icon() { return fallback() ? '' : false; },
      get endContent() { return fallback() ? false : ''; }}),
    Banner({status: 'info', title: 'Fallback icon', icon: false, endContent: '', description: false}),
    Button({label: 'Restore default label', onClick: () => fallback.set(true)})
  ]});
});
"#,
    )?;
    for expected in [
        "Plain title",
        "Plain description",
        "I",
        "Plain action",
        "Plain details",
        "+",
        "After",
        "Custom button text",
        "0",
    ] {
        let selector = format!("text:{expected}");
        app.wait_for(&selector)?;
        let layout = app.screen().layout(&selector)?.expect("painted primitive");
        assert!(
            layout.bounds.size.width > px(0.) && layout.bounds.size.height > px(0.),
            "{expected:?} must have visible text layout rather than a raw text child under View"
        );
    }
    for label in [
        "Primitive button",
        "Empty override label",
        "Boolean override label",
        "Numeric override label",
    ] {
        assert!(
            app.screen().layout(&format!("text:{label}"))?.is_none(),
            "an explicit child must replace the visible label while retaining its accessible name"
        );
    }
    assert!(
        app.screen()
            .layout_nodes()
            .iter()
            .any(|node| node.kind == nsh_core::ViewKind::Canvas
                && node.bounds.size == size(px(20.), px(20.))),
        "an empty Banner icon slot renders the default status SVG"
    );
    let baseline = app
        .screen()
        .layout("role:button[No adornments]")?
        .unwrap()
        .bounds
        .size
        .width;
    assert_eq!(
        app.screen()
            .layout("role:button[Empty adornments]")?
            .unwrap()
            .bounds
            .size
            .width,
        baseline,
        "false and empty-string adornments must not reserve icon width or a gap"
    );
    app.press("Restore default label")?;
    app.wait_for("text:Primitive button")?;
    assert_eq!(
        app.screen()
            .layout("role:button[Empty adornments]")?
            .unwrap()
            .bounds
            .size
            .width,
        baseline,
        "switching empty adornment values must keep the unadorned width"
    );
    assert!(app.screen().layout("text:Custom button text")?.is_none());
    Ok(())
}

#[test]
fn javascript_control_rich_content_retains_state_and_events_across_prop_updates()
-> Result<(), String> {
    let mut app = start_js_controls(
        r#"
import {mount, signal, cleanup, View, Text} from 'nsh';
import {Banner, Button} from 'astryx-nsh/native';
mount(() => {
  const count = signal(0), refresh = signal(0), made = signal(0), disposed = signal(0);
  const add = () => count.update(n => n + 1);
  function rich(name) {
    return () => {
      made.update(n => n + 1);
      cleanup(() => disposed.update(n => n + 1));
      return Text({get children() { return `${name}:${count()}`; }});
    };
  }
  const title = rich('Title'), description = rich('Description'), icon = rich('Icon');
  const buttonIcon = rich('Leading'), buttonEnd = rich('Trailing'), buttonBody = rich('Body');
  const end = () => {
    made.update(n => n + 1); cleanup(() => disposed.update(n => n + 1));
    return Button({label: 'Rich action', onClick: add});
  };
  const details = () => {
    made.update(n => n + 1); cleanup(() => disposed.update(n => n + 1));
    return View({children: [Button({label: 'Detail action', onClick: add}),
      Text({get children() { return `Details:${count()}`; }})]});
  };
  return View({children: [
    Banner({status: 'info', get title() { refresh(); return title; }, description, icon,
      endContent: end, collapsible: false, children: details}),
    Button({label: 'Rich button', icon: buttonIcon, endContent: buttonEnd,
      get children() { refresh(); return buttonBody; }, onClick: add}),
    Button({label: 'Refresh content props', onClick: () => refresh.update(n => n + 1)}),
    Text({get children() { return `Made:${made()} Disposed:${disposed()}`; }})
  ]});
});
"#,
    )?;
    app.wait_for("text:Made:8 Disposed:0")?;
    app.press("Rich action")?;
    app.press("Detail action")?;
    app.press("Rich button")?;
    for name in [
        "Title",
        "Description",
        "Icon",
        "Details",
        "Leading",
        "Trailing",
        "Body",
    ] {
        app.wait_for(&format!("text:{name}:3"))?;
    }
    app.press("Refresh content props")?;
    app.wait_for("text:Body:3")?;
    assert!(
        app.screen().shows("Made:8 Disposed:0"),
        "refreshing the same JSX content must preserve its mounted state and event handlers"
    );
    Ok(())
}

#[test]
fn javascript_scroll_and_resize_children_render_primitives_and_preserve_interaction()
-> Result<(), String> {
    let mut app = start_js_controls(
        r#"
import {mount, signal, View, Text} from 'nsh';
import {Button, ScrollableArea, ResizeHandle} from 'astryx-nsh/native';
mount(() => {
  const size = signal(120), richGrip = signal(false), changed = signal(false), calls = signal(0);
  const replacement = Text({children: 'Rich grip'});
  return View({class: 'gap-4', children: [
    ScrollableArea({label: 'Content viewport', width: 250, height: 90, children: [
      'Scroll primitive',
      Button({label: 'Scroll content action', onClick: () => calls.update(n => n + 1)}),
      View({style: {height: 220}, children: Text({children: 'Rich scroll content'})}),
      Text({children: 'Scroll end'})
    ]}),
    View({class: 'flex-row', style: {height: 80, width: 300}, children: [
      View({get style() { return {width: size()}; }, children: Text({children: 'Pane'})}),
      ResizeHandle({label: 'Custom grip', get size() { return size(); }, minSize: 80, maxSize: 180,
        get children() { return richGrip() ? replacement : 'R'; },
        onResize: ({size: next}) => { size.set(next); changed.set(true); }}),
      View({class: 'flex-1', children: Text({children: 'Remaining pane'})})
    ]}),
    Button({label: 'Use rich grip', onClick: () => richGrip.set(true)}),
    Text({get children() { return `Scroll calls:${calls()} Changed:${changed()}`; }})
  ]});
});
"#,
    )?;
    for primitive in ["Scroll primitive", "R"] {
        let selector = format!("text:{primitive}");
        app.wait_for(&selector)?;
        let bounds = app.screen().layout(&selector)?.unwrap().bounds;
        assert!(bounds.size.width > px(0.) && bounds.size.height > px(0.));
    }
    app.wait_for("Rich scroll content")?;
    app.press("Scroll content action")?;
    app.wait_for("text:Scroll calls:1 Changed:false")?;
    let before = app
        .screen()
        .layout("text:Scroll primitive")?
        .unwrap()
        .bounds
        .origin
        .y;
    app.scroll("Content viewport", px(60.))?;
    let after = app
        .screen()
        .layout("text:Scroll primitive")?
        .unwrap()
        .bounds
        .origin
        .y;
    assert!(
        after < before,
        "projected content must remain inside the scrolling viewport"
    );
    app.press("Use rich grip")?;
    app.wait_for("Rich grip")?;
    app.drag(
        "role:adjustable[Custom grip]",
        point(px(40.), px(0.)),
        DragOptions::default(),
    )?;
    app.wait_for("text:Scroll calls:1 Changed:true")
}
