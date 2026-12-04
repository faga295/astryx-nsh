#![cfg(not(target_arch = "wasm32"))]

use nsh_core::platform::{Idiom, Os};
use nsh_engine::{Bundle, EngineConfig};
use nsh_testing::Headless;
use std::time::Duration;

#[test]
fn dialog_and_popover_keep_primitive_and_custom_content() -> Result<(), String> {
    let source = r#"
import {mount, View, Text, signal} from 'nsh';
import {Button, Dialog, DialogHeader, Popover} from 'astryx-nsh/native';
mount(() => {
  const shown=signal(false), count=signal(0);
  return View({children:[
    Button({label:'Show content dialog', onClick:()=>shown.set(true)}),
    Dialog({get isOpen(){return shown();}, onOpenChange:value=>shown.set(value), children:[
      DialogHeader({title:'Plain dialog title', subtitle:'Plain subtitle', startContent:'Start badge', endContent:Text({children:'Rich header action'})}),
      'Plain dialog body', 42,
      Button({label:'Close content dialog', onClick:()=>shown.set(false)})
    ]}),
    Popover({children:'Open plain popover', content:['Plain popover body', Text({children:'Rich popover body'}), Button({label:'Content action', onClick:()=>count.set(count()+1)})]}),
    Text({get children(){return `Content clicks ${count()}`;}})
  ]});
});
"#;
    let mut config = EngineConfig::new(Bundle::source(source.to_owned()));
    config.environment.os = Os::MacOs;
    config.environment.idiom = Idiom::Desktop;
    config.ui_sets = vec![astryx_nsh::registry()];
    let mut app = Headless::start(config).map_err(|e| e.to_string())?;
    app.wait_for("Show content dialog")?;
    app.press("Show content dialog")?;
    for text in [
        "Plain dialog title",
        "Plain subtitle",
        "Start badge",
        "Rich header action",
        "Plain dialog body",
        "42",
    ] {
        app.wait_for(text)?;
    }
    app.press("Close content dialog")?;
    app.wait_for_gone("Plain dialog body", Duration::from_secs(2))?;
    app.press("Open plain popover")?;
    app.wait_for("Plain popover body")?;
    app.wait_for("Rich popover body")?;
    app.press("Content action")?;
    app.wait_for("Content clicks 1")?;
    app.press_key("escape")?;
    app.wait_for_gone("Plain popover body", Duration::from_secs(2))
}
