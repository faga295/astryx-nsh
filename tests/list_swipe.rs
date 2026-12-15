#![cfg(not(target_arch = "wasm32"))]
use astryx_nsh::{
    CallbackProp, CreateSwipeOptions, ItemSwipeAction, ItemSwipeActionVariant, ItemSwipeActions,
    ItemSwipeBehavior, ListDensity, ListItemKey, NodeContent, SwipeAction, SwipeActivateEvent,
    create_swipe, list, list_item,
};
use nsh_core::{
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

fn action(id: &str, callback: CallbackProp<SwipeActivateEvent>) -> SwipeAction {
    SwipeAction {
        id: id.to_owned().into(),
        label: id.to_owned().into(),
        icon: Some(NodeContent::new(|| text("★"))),
        on_activate: callback,
        is_disabled: false,
        variant: ItemSwipeActionVariant::Accent,
        has_removal: false,
    }
}
#[component]
fn SwipeScene() -> impl IntoElement {
    let result = signal(SharedString::from("No swipe action"));
    let callback = CallbackProp::sync(move |event: SwipeActivateEvent| {
        let key = match event.item_key {
            Some(ListItemKey::String(key)) => key.to_string(),
            Some(ListItemKey::Number(key)) => key.to_string(),
            None => "none".into(),
        };
        result.set(format!("{} for {}", event.id, key).into());
    });
    view()
        .w(px(400.))
        .child(
            list()
                .child(
                    list_item("Canonical row")
                        .item_key(ListItemKey::from("inbox"))
                        .swipe(create_swipe(CreateSwipeOptions {
                            leading: vec![action("Archive", callback.clone())],
                            ..Default::default()
                        })),
                )
                .child(
                    list_item("Commit row")
                        .item_key(ListItemKey::Number(7.))
                        .swipe(create_swipe(CreateSwipeOptions {
                            trailing: vec![action("Delete", callback)],
                            swipe_behavior: ItemSwipeBehavior::Commit,
                            ..Default::default()
                        })),
                )
                .child(list_item("Legacy row").swipe_actions(ItemSwipeActions {
                    leading: vec![ItemSwipeAction {
                        id: None,
                        label: "Unread".into(),
                        icon: None,
                        on_activate: CallbackProp::sync(move |()| {
                            result.set("legacy selected".into())
                        }),
                        is_disabled: false,
                        variant: ItemSwipeActionVariant::Neutral,
                        has_removal: false,
                    }],
                    ..Default::default()
                })),
        )
        .child(text(result))
}
fn app() -> Result<Headless, String> {
    app_on(Os::Android, Idiom::Phone)
}
fn app_on(os: Os, idiom: Idiom) -> Result<Headless, String> {
    let mut config = EngineConfig::new(windowed_root::<SwipeScene>());
    config.environment.os = os;
    config.environment.idiom = idiom;
    Headless::start(config).map_err(|error| error.to_string())
}

#[test]
fn mouse_drags_leave_swipe_actions_closed() -> Result<(), String> {
    let mut app = app_on(Os::MacOs, Idiom::Desktop)?;
    app.wait_for("Canonical row")?;
    app.drag(
        "Canonical row",
        point(px(340.), px(0.)),
        DragOptions::default(),
    )?;
    app.wait(Duration::from_millis(1100))?;
    assert!(app.screen().shows("No swipe action"));
    assert!(!app.screen().shows("role:button[Archive]"));
    Ok(())
}

#[component]
fn CompactTargetScene() -> impl IntoElement {
    let visible = signal(false);
    view()
        .p(px(24.))
        .gap(px(24.))
        .child(astryx_nsh::button("Show compact targets").on_click(move || visible.set(true)))
        .child(when(visible, || {
            view()
                .gap(px(24.))
                .child(
                    list().density(ListDensity::Compact).child(
                        list_item("Compact action").on_click(Some(CallbackProp::sync(|()| {}))),
                    ),
                )
                .child(
                    list()
                        .density(ListDensity::Compact)
                        .child(
                            list_item("First compact action")
                                .on_click(Some(CallbackProp::sync(|()| {}))),
                        )
                        .child(
                            list_item("Last compact action")
                                .on_click(Some(CallbackProp::sync(|()| {}))),
                        ),
                )
        }))
}

#[test]
fn compact_touch_targets_grow_without_resizing_or_overlapping_adjacent_rows() -> Result<(), String>
{
    for (os, idiom, touch) in [
        (Os::Android, Idiom::Phone, true),
        (Os::MacOs, Idiom::Desktop, false),
    ] {
        let mut config = EngineConfig::new(windowed_root::<CompactTargetScene>());
        config.environment.os = os;
        config.environment.idiom = idiom;
        let mut app = Headless::start(config).map_err(|error| error.to_string())?;
        let targets = Arc::new(Mutex::new(HashMap::new()));
        let recorded = targets.clone();
        app.observe(move |_, batch| {
            for item in &batch.items {
                if let nsh_core::MountItem::ViewProps { props, .. } = item
                    && let Some(label) = &props.accessibility.label
                {
                    recorded
                        .lock()
                        .unwrap()
                        .insert(label.to_string(), props.hit_slop);
                }
            }
        });
        app.wait_for("Show compact targets")?;
        app.press("Show compact targets")?;
        app.wait_for("Compact action")?;
        app.wait(Duration::from_millis(50))?;
        let height = app
            .screen()
            .layout("role:button[Compact action]")?
            .unwrap()
            .bounds
            .size
            .height
            .0;
        assert!(height < 44., "compact rows must keep their visual density");
        let targets = targets.lock().unwrap();
        let target = targets
            .get("Compact action")
            .ok_or("No compact target mounted")?;
        if touch {
            assert!((height + target.top.0 + target.bottom.0 - 44.).abs() < 0.01);
        } else {
            assert_eq!(target.top, px(0.));
            assert_eq!(target.bottom, px(0.));
        }
        let gap_half = if touch { px(1.) } else { px(0.) };
        assert_eq!(
            targets
                .get("First compact action")
                .ok_or("No first row")?
                .bottom,
            gap_half
        );
        assert_eq!(
            targets.get("Last compact action").ok_or("No last row")?.top,
            gap_half
        );
    }
    Ok(())
}
#[test]
fn reveal_then_press_dispatches_id_and_item_key() -> Result<(), String> {
    let mut app = app()?;
    app.wait_for("Canonical row")?;
    app.drag(
        "Canonical row",
        point(px(100.), px(0.)),
        DragOptions::default(),
    )?;
    app.wait(Duration::from_millis(1100))?;
    app.press("role:button[Archive]")?;
    app.wait_for("Archive for inbox")
}
#[test]
fn commit_and_legacy_swipe_use_their_declared_callbacks() -> Result<(), String> {
    let mut app = app()?;
    app.wait_for("Commit row")?;
    app.drag(
        "Commit row",
        point(px(-340.), px(0.)),
        DragOptions::default(),
    )?;
    app.wait_for("Delete for 7")?;
    app.drag(
        "Legacy row",
        point(px(100.), px(0.)),
        DragOptions::default(),
    )?;
    app.wait(Duration::from_millis(1100))?;
    app.press("role:button[Unread]")?;
    app.wait_for("legacy selected")
}

#[test]
fn javascript_definitions_and_upstream_symbol_hosts_preserve_icons_and_callback_arguments()
-> Result<(), String> {
    let source = r#"
import {mount, signal, View, Text} from 'nsh';
import {List, ListItem, createSwipe} from 'astryx-nsh/native';
mount(() => {
  const result = signal('No JavaScript swipe');
  const action = id => ({
    id,
    label: id,
    icon: Text({children: `Icon for ${id}`}),
    onActivate: event => result.set(`${event.id}:${event.itemKey}`),
  });
  const native = createSwipe({leading: [action('Native action')]});
  const upstream = Object.freeze(Object.defineProperty({}, Symbol.for('@astryxdesign/core/swipe/host'), {
    value: {
      leading: [action('Upstream action')], trailing: [], behavior: 'reveal',
      serves: () => true,
      attach: () => { throw new Error('React runtime must not be invoked'); },
    },
  }));
  return View({width: 400, children: [
    List({children: [
      ListItem({label: 'JavaScript native row', itemKey: 'native', swipe: native}),
      ListItem({label: 'JavaScript upstream row', itemKey: 42, swipe: upstream}),
      ListItem({label: 'JavaScript unkeyed row', swipe: createSwipe({leading: [action('Unkeyed action')]})}),
    ]}),
    Text({get children() { return result(); }}),
  ]});
});
"#;
    let mut config = EngineConfig::new(Bundle::source(source.to_owned()));
    config.environment.os = Os::Android;
    config.environment.idiom = Idiom::Phone;
    config.ui_sets = vec![astryx_nsh::registry()];
    let mut app = Headless::start(config).map_err(|error| error.to_string())?;
    for (row, action, key) in [
        ("JavaScript native row", "Native action", "native"),
        ("JavaScript upstream row", "Upstream action", "42"),
        ("JavaScript unkeyed row", "Unkeyed action", "undefined"),
    ] {
        app.wait_for(row)?;
        app.drag(row, point(px(100.), px(0.)), DragOptions::default())?;
        app.wait(Duration::from_millis(1100))?;
        app.wait_for(&format!("Icon for {action}"))?;
        app.press(&format!("role:button[{action}]"))?;
        app.wait_for(&format!("text:{action}:{key}"))?;
    }
    Ok(())
}
