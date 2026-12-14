#![cfg(not(target_arch = "wasm32"))]

use nsh_core::platform::{Idiom, Os};
use nsh_engine::{Bundle, EngineConfig};
use nsh_testing::Headless;
use std::time::Duration;

fn start(source: &str, phone: bool) -> Result<Headless, String> {
    let mut config = EngineConfig::new(Bundle::source(source.to_owned()));
    config.environment.os = if phone { Os::Ios } else { Os::MacOs };
    config.environment.idiom = if phone { Idiom::Phone } else { Idiom::Desktop };
    config.ui_sets = vec![astryx_nsh::registry()];
    Headless::start(config).map_err(|error| error.to_string())
}

#[test]
fn number_input_steps_with_arrows_shows_errors_and_hides_steppers_on_touch() -> Result<(), String> {
    let source = r#"
import {mount, View, Text, signal} from 'nsh';
import {Button, NumberInput} from 'astryx-nsh/native';
mount(() => {
  const val = signal(2);
  return View({style: {padding: 20}, children: [
    NumberInput({
      label: 'Retries',
      get value() { return val(); },
      onChange: v => val.set(v),
      step: 1,
      min: 0,
      max: 10,
      hasNumberSteppers: true,
      validation: { state: 'error', message: 'Enter a number.' }
    }),
    Button({label: 'Next control'}),
    Text({get children() { return `Count ${val()}`; }})
  ]});
});
"#;
    // Desktop: steppers visible, ArrowUp/ArrowDown step, typing invalid text shows error
    let mut desktop = start(source, false)?;
    desktop.wait_for("Count 2")?;
    assert!(
        desktop.screen().layout("role:button[Increment Retries]")?.is_some(),
        "desktop NumberInput should render steppers"
    );
    desktop.press_key("tab")?;
    desktop.press_key("up")?;
    desktop.wait_for("Count 3")?;
    desktop.press_key("down")?;
    desktop.wait_for("Count 2")?;
    desktop.type_text("role:spinbutton", "abc")?;
    desktop.press_key("tab")?;
    desktop.wait_for("Enter a number.")?;

    // Touch (Phone): coarse-pointer idiom hides desktop steppers
    let mut phone = start(source, true)?;
    phone.wait_for("Count 2")?;
    assert!(
        phone.screen().layout("role:button[Increment Retries]")?.is_none(),
        "phone NumberInput should hide desktop steppers"
    );
    Ok(())
}

#[test]
fn input_group_keeps_button_width_uncompressed() -> Result<(), String> {
    let source = r#"
import {mount, View} from 'nsh';
import {InputGroup, TextInput, Button} from 'astryx-nsh/native';
mount(() => View({style: {width: 360, padding: 16}, children: [
  InputGroup({children: [
    TextInput({label: 'Workspace', value: 'astryx'}),
    Button({label: 'Save'})
  ]})
]}));
"#;
    let mut app = start(source, false)?;
    app.wait_for("Save")?;
    let save = app
        .screen()
        .layout("role:button[Save]")?
        .expect("Save button layout");
    assert!(
        save.bounds.size.width.0 >= 44.0,
        "Save button in InputGroup should not collapse below 44pt; got {}",
        save.bounds.size.width.0
    );
    Ok(())
}

#[test]
fn badge_and_token_truncate_within_narrow_container() -> Result<(), String> {
    let source = r#"
import {mount, View} from 'nsh';
import {Badge, Token} from 'astryx-nsh/native';
const LONG = 'Supercalifragilisticexpialidocious_VeryLongUnbrokenIdentifier_2026';
mount(() => View({style: {width: 240, padding: 12, gap: 8}, children: [
  Badge({label: LONG}),
  Token({label: LONG, onRemove: () => {}})
]}));
"#;
    let mut app = start(source, false)?;
    app.wait_for("role:button[Remove Supercalifragilisticexpialidocious_VeryLongUnbrokenIdentifier_2026]")?;
    let remove = app
        .screen()
        .layout("role:button[Remove Supercalifragilisticexpialidocious_VeryLongUnbrokenIdentifier_2026]")?
        .expect("Token remove button layout");
    assert!(
        remove.bounds.origin.x.0 + remove.bounds.size.width.0 <= 240.0,
        "Token Remove button overflowed 240pt container: {:?}",
        remove.bounds
    );
    Ok(())
}

#[test]
fn toast_keeps_compact_card_width_on_desktop() -> Result<(), String> {
    let source = r#"
import {mount, View} from 'nsh';
import {Toast} from 'astryx-nsh/native';
mount(() => View({style: {width: 900, padding: 20}, children: [
  Toast({testID: 'toast-card', type: 'info', body: 'Changes saved'})
]}));
"#;
    let mut app = start(source, false)?;
    app.wait_for("Changes saved")?;
    let toast = app
        .screen()
        .layout("id:toast-card")?
        .expect("Toast card layout");
    assert!(
        (toast.bounds.size.width.0 - 400.0).abs() <= 1.0,
        "Toast should render as a 400pt card on desktop, got {}pt",
        toast.bounds.size.width.0
    );
    Ok(())
}

#[test]
fn top_nav_menu_opens_on_hover_and_stays_open() -> Result<(), String> {
    let source = r#"
import {mount, View} from 'nsh';
import {TopNav, TopNavMenu} from 'astryx-nsh/native';
mount(() => View({style: {width: 700, padding: 20}, children: [
  TopNav({children: [
    TopNavMenu({
      label: 'Resources',
      delay: 100,
      hideDelay: 200,
      items: [
        {title: 'Documentation', description: 'Guides'},
        {title: 'Changelog', description: 'History'}
      ]
    })
  ]})
]}));
"#;
    let mut app = start(source, false)?;
    app.wait_for("Resources")?;
    app.hover("role:button[Resources]")?;
    app.wait_for("Documentation")?;
    app.wait(Duration::from_millis(350))?;
    assert!(
        app.screen().shows("Documentation"),
        "TopNavMenu popover must remain open while pointer stays on trigger"
    );
    Ok(())
}
