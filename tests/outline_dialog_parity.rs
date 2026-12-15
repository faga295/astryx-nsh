#![cfg(not(target_arch = "wasm32"))]

use nsh_core::{
    AccessibilityCurrent, MountItem, NodeId, ViewStyle,
    platform::{Idiom, Os},
};
use nsh_engine::{Bundle, EngineConfig};
use nsh_testing::Headless;
use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
    time::Duration,
};

fn start_js(source: &str) -> Result<Headless, String> {
    let mut config = EngineConfig::new(Bundle::source(source.to_owned()));
    config.environment.os = Os::MacOs;
    config.environment.idiom = Idiom::Desktop;
    config.ui_sets = vec![astryx_nsh::registry()];
    Headless::start(config).map_err(|error| error.to_string())
}

fn record_view_styles(app: &mut Headless) -> Arc<Mutex<HashMap<NodeId, ViewStyle>>> {
    let styles = Arc::new(Mutex::new(HashMap::new()));
    let captured = styles.clone();
    app.observe(move |_, batch| {
        let mut map = captured.lock().unwrap();
        for item in &batch.items {
            if let MountItem::ViewStyle { id, style } = item {
                map.insert(*id, (**style).clone());
            }
        }
    });
    styles
}

fn has_elevation_shadow(style: &ViewStyle) -> bool {
    style
        .effects
        .as_ref()
        .is_some_and(|effects| !effects.box_shadows.is_empty())
}

#[test]
fn standalone_outline_updates_uncontrolled_active_item_and_notifies_without_mounted_targets()
-> Result<(), String> {
    let mut app = start_js(
        r#"
import {mount, View, Text, signal} from 'nsh';
import {Heading, Outline} from 'astryx-nsh/native';

const items = [
  {id: 'overview', label: 'Overview', level: 2},
  {id: 'installation', label: 'Installation', level: 2},
  {id: 'configuration', label: 'Configuration', level: 3},
];

mount(() => {
  const changes = signal('none');
  return View({
    children: [
      Heading({id: 'unrelated-page-heading', children: 'Docs page'}),
      Outline({
        items,
        onActiveIdChange: id => changes.set(changes() === 'none' ? id : `${changes()},${id}`),
      }),
      Text({get children() { return `Changes:${changes()}`; }}),
    ],
  });
});
"#,
    )?;

    app.wait_for("role:link[Overview]")?;
    app.wait_for("role:link[Installation]")?;
    assert_eq!(
        app.screen()
            .accessibility_state("role:link[Overview]")?
            .current,
        Some(AccessibilityCurrent::Location)
    );
    assert_eq!(
        app.screen()
            .accessibility_state("role:link[Installation]")?
            .current,
        None
    );

    app.press("role:link[Installation]")?;
    app.wait_for("Changes:installation")?;
    assert_eq!(
        app.screen()
            .accessibility_state("role:link[Installation]")?
            .current,
        Some(AccessibilityCurrent::Location)
    );
    assert_eq!(
        app.screen()
            .accessibility_state("role:link[Overview]")?
            .current,
        None
    );

    app.press("role:link[Configuration]")?;
    app.wait_for("Changes:installation,configuration")?;
    assert_eq!(
        app.screen()
            .accessibility_state("role:link[Configuration]")?
            .current,
        Some(AccessibilityCurrent::Location)
    );
    assert_eq!(
        app.screen()
            .accessibility_state("role:link[Installation]")?
            .current,
        None
    );
    Ok(())
}

#[test]
fn standalone_outline_controlled_active_id_fires_callback_without_clobbering_control()
-> Result<(), String> {
    let mut app = start_js(
        r#"
import {mount, View, Text, signal} from 'nsh';
import {Button, Outline} from 'astryx-nsh/native';

const items = [
  {id: 'overview', label: 'Overview', level: 2},
  {id: 'installation', label: 'Installation', level: 2},
  {id: 'configuration', label: 'Configuration', level: 3},
];

mount(() => {
  const active = signal('overview');
  const requested = signal('none');
  return View({
    children: [
      Outline({
        items,
        get activeId() { return active(); },
        onActiveIdChange: id => requested.set(id),
      }),
      Button({label: 'Apply requested', onClick: () => active.set(requested())}),
      Text({get children() { return `Requested:${requested()}`; }}),
    ],
  });
});
"#,
    )?;

    app.wait_for("role:link[Installation]")?;
    app.press("role:link[Installation]")?;
    app.wait_for("Requested:installation")?;
    assert_eq!(
        app.screen()
            .accessibility_state("role:link[Overview]")?
            .current,
        Some(AccessibilityCurrent::Location)
    );
    assert_eq!(
        app.screen()
            .accessibility_state("role:link[Installation]")?
            .current,
        None
    );

    app.press("role:button[Apply requested]")?;
    app.wait(Duration::from_millis(50))?;
    assert_eq!(
        app.screen()
            .accessibility_state("role:link[Installation]")?
            .current,
        Some(AccessibilityCurrent::Location)
    );
    assert_eq!(
        app.screen()
            .accessibility_state("role:link[Overview]")?
            .current,
        None
    );
    Ok(())
}

#[test]
fn inline_and_modal_standard_dialog_render_card_border_and_shadow_while_fullscreen_stays_flat()
-> Result<(), String> {
    let mut app = start_js(
        r#"
import {mount, View, Text, signal} from 'nsh';
import {Button, Dialog} from 'astryx-nsh/native';

mount(() => {
  const mode = signal('closed');
  return View({
    children: [
      Button({label: 'Show inline', onClick: () => mode.set('inline')}),
      Button({label: 'Show fullscreen', onClick: () => mode.set('fullscreen')}),
      Button({label: 'Show modal', onClick: () => mode.set('modal')}),
      Dialog({
        get isOpen() { return mode() === 'inline'; },
        isInline: true,
        label: 'Inline dialog',
        children: Text({children: 'Inline body'}),
      }),
      Dialog({
        get isOpen() { return mode() === 'fullscreen'; },
        isInline: true,
        variant: 'fullscreen',
        label: 'Fullscreen dialog',
        children: Text({children: 'Fullscreen body'}),
      }),
      Dialog({
        get isOpen() { return mode() === 'modal'; },
        isInline: false,
        label: 'Modal dialog',
        children: Text({children: 'Modal body'}),
      }),
    ],
  });
});
"#,
    )?;

    let styles = record_view_styles(&mut app);
    app.wait_for("role:button[Show inline]")?;

    app.press("role:button[Show inline]")?;
    app.wait_for("Inline body")?;
    let inline_id = app.screen().id("role:group[Inline dialog]")?;
    let inline_style = styles
        .lock()
        .unwrap()
        .get(&inline_id)
        .cloned()
        .ok_or("missing ViewStyle for inline Dialog card")?;
    assert!(
        !inline_style.borders.is_visible(),
        "inline Dialog card must render borderless in normal mode (shadow-only), got {:?}",
        inline_style.borders
    );
    assert!(
        has_elevation_shadow(&inline_style),
        "inline Dialog card must render an elevation shadow, got {:?}",
        inline_style.effects
    );

    app.press("role:button[Show fullscreen]")?;
    app.wait_for("Fullscreen body")?;
    let fullscreen_id = app.screen().id("role:group[Fullscreen dialog]")?;
    let fullscreen_style = styles
        .lock()
        .unwrap()
        .get(&fullscreen_id)
        .cloned()
        .ok_or("missing ViewStyle for fullscreen Dialog card")?;
    assert!(
        !fullscreen_style.borders.is_visible(),
        "fullscreen Dialog must stay borderless, got {:?}",
        fullscreen_style.borders
    );
    assert!(
        !has_elevation_shadow(&fullscreen_style),
        "fullscreen Dialog must stay flat without shadow, got {:?}",
        fullscreen_style.effects
    );

    app.press("role:button[Show modal]")?;
    app.wait_for("Modal body")?;
    let modal_card_id = app.screen().id("role:group")?;
    let modal_card_style = styles
        .lock()
        .unwrap()
        .get(&modal_card_id)
        .cloned()
        .ok_or("missing ViewStyle for modal Dialog card")?;
    assert!(
        !modal_card_style.borders.is_visible(),
        "modal standard Dialog card must render borderless in normal mode (shadow-only), got {:?}",
        modal_card_style.borders
    );
    assert!(
        has_elevation_shadow(&modal_card_style),
        "modal standard Dialog card must render an elevation shadow, got {:?}",
        modal_card_style.effects
    );
    Ok(())
}

#[test]
fn inline_alert_dialog_inherits_card_border_and_elevation_shadow() -> Result<(), String> {
    let mut app = start_js(
        r#"
import {mount, View, signal} from 'nsh';
import {AlertDialog, Button} from 'astryx-nsh/native';

mount(() => {
  const open = signal(false);
  return View({
    children: [
      Button({label: 'Show inline alert', onClick: () => open.set(true)}),
      AlertDialog({
        get isOpen() { return open(); },
        isInline: true,
        title: 'Delete item?',
        description: 'This action cannot be undone.',
        actionLabel: 'Delete',
        onOpenChange: () => open.set(false),
        onAction: () => open.set(false),
      }),
    ],
  });
});
"#,
    )?;

    let styles = record_view_styles(&mut app);
    app.wait_for("role:button[Show inline alert]")?;
    app.press("role:button[Show inline alert]")?;
    app.wait_for("role:button[Delete]")?;

    let card_id = app.screen().id("role:group[Delete item?]")?;
    let card_style = styles
        .lock()
        .unwrap()
        .get(&card_id)
        .cloned()
        .ok_or("missing ViewStyle for inline AlertDialog card")?;
    assert!(
        !card_style.borders.is_visible(),
        "inline AlertDialog card must render borderless in normal mode (shadow-only), got {:?}",
        card_style.borders
    );
    assert!(
        has_elevation_shadow(&card_style),
        "inline AlertDialog card must render an elevation shadow, got {:?}",
        card_style.effects
    );
    Ok(())
}
