#![cfg(not(target_arch = "wasm32"))]
use nsh_core::platform::{Idiom, Os};
use nsh_engine::{Bundle, EngineConfig};
use nsh_testing::Headless;
use std::time::Duration;

#[test]
fn popover_function_children_receive_trigger_wiring_and_restore_focus() -> Result<(), String> {
    let mut config = EngineConfig::new(Bundle::source(
        r#"
import {mount, View, Text, signal} from 'nsh';
import {Button, Popover} from 'astryx-nsh/native';
mount(() => {
  const open = signal(false), clicks = signal(0);
  return View({children: [
    Popover({get isOpen(){return open();}, onOpenChange: value => open.set(value),
      content: 'Function panel', children: props => Button({...props, label: 'Function trigger',
        onClick: event => { clicks.set(clicks()+1); props.onClick(event); }
      })
    }),
    Text({get children(){return `Function clicks ${clicks()}`;}}),
    Text({get children(){return `Function open ${open()}`;}})
  ]});
});
"#
        .to_owned(),
    ));
    config.environment.os = Os::MacOs;
    config.environment.idiom = Idiom::Desktop;
    config.ui_sets = vec![astryx_nsh::registry()];
    let mut app = Headless::start(config).map_err(|error| error.to_string())?;
    app.wait_for("Function trigger")?;
    app.press("Function trigger")?;
    app.wait_for("Function panel")
        .map_err(|error| format!("first pointer opening: {error}"))?;
    app.wait_for("Function clicks 1")?;
    app.press_key("escape")?;
    app.wait_for_gone("Function panel", Duration::from_secs(2))?;
    app.press_key("return")?;
    app.wait_for("Function panel")
        .map_err(|error| format!("keyboard reopening after Escape: {error}"))?;
    app.wait_for("Function clicks 2")?;
    app.press_key("escape")?;
    app.wait_for_gone("Function panel", Duration::from_secs(2))?;
    app.wait_for("Function open false")
}

#[test]
fn popover_automatic_js_button_keeps_its_click_handler_and_focus() -> Result<(), String> {
    let mut config = EngineConfig::new(Bundle::source(r#"
import {mount, View, Text, signal} from 'nsh';
import {Button, Popover} from 'astryx-nsh/native';
mount(() => {
  const clicks = signal(0);
  return View({children: [
    Popover({content: 'Automatic panel', children: Button({label: 'Automatic trigger', onClick: () => clicks.set(clicks()+1)})}),
    Text({get children(){return `Automatic clicks ${clicks()}`;}})
  ]});
});
"#.to_owned()));
    config.environment.os = Os::MacOs;
    config.environment.idiom = Idiom::Desktop;
    config.ui_sets = vec![astryx_nsh::registry()];
    let mut app = Headless::start(config).map_err(|error| error.to_string())?;
    app.wait_for("Automatic trigger")?;
    app.press("Automatic trigger")?;
    app.wait_for("Automatic panel")
        .map_err(|error| format!("first pointer opening: {error}"))?;
    app.wait_for("Automatic clicks 1")?;
    app.press_key("escape")?;
    app.wait_for_gone("Automatic panel", Duration::from_secs(2))?;
    app.press_key("return")?;
    app.wait_for("Automatic panel")
        .map_err(|error| format!("keyboard reopening after Escape: {error}"))?;
    app.wait_for("Automatic clicks 2")?;
    app.press_key("escape")?;
    app.wait_for_gone("Automatic panel", Duration::from_secs(2))
}

#[test]
fn popover_content_buttons_do_not_claim_a_plain_trigger() -> Result<(), String> {
    let mut config = EngineConfig::new(Bundle::source(
        r#"
import {mount, View, Text, signal} from 'nsh';
import {Button, Popover} from 'astryx-nsh/native';
mount(() => {
  const clicks = signal(0);
  return View({children: [
    Popover({children:'Plain control', content: [
      'Persistent panel', Button({label:'Panel action', onClick:()=>clicks.set(clicks()+1)})
    ]}),
    Text({get children(){return `Panel clicks ${clicks()}`;}})
  ]});
});
"#
        .to_owned(),
    ));
    config.environment.os = Os::MacOs;
    config.environment.idiom = Idiom::Desktop;
    config.ui_sets = vec![astryx_nsh::registry()];
    let mut app = Headless::start(config).map_err(|error| error.to_string())?;
    app.wait_for("Plain control")?;
    app.press("Plain control")?;
    app.wait_for("Panel action")?;
    app.press("Panel action")?;
    app.wait_for("Panel clicks 1")?;
    assert!(
        app.screen().shows("Persistent panel"),
        "content buttons never toggle the popover"
    );
    app.press_key("escape")?;
    app.wait_for_gone("Persistent panel", Duration::from_secs(2))
}
