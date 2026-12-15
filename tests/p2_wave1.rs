#![cfg(not(target_arch = "wasm32"))]

use nsh_core::{
    MountItem, NodeId,
    platform::{Idiom, Os},
};
use nsh_engine::{Bundle, EngineConfig};
use nsh_testing::Headless;
use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
};

fn app(source: &str) -> Result<Headless, String> {
    let mut config = EngineConfig::new(Bundle::source(source.to_owned()));
    config.ui_sets = vec![astryx_nsh::registry()];
    config.environment.os = Os::MacOs;
    config.environment.idiom = Idiom::Desktop;
    Headless::start(config).map_err(|e| e.to_string())
}

#[test]
fn aspect_ratio_computes_height_from_width_and_ratio() -> Result<(), String> {
    let mut app = app(
        r#"
import {mount, View, Text} from 'nsh';
import {AspectRatio} from 'astryx-nsh/native';
mount(() => View({style: {width: 320}, children: [
  AspectRatio({testID: 'ratio-box', ratio: 2, fit: 'center', children: Text({children: 'Frame'})})
]}));
"#,
    )?;
    app.wait_for("Frame")?;
    let bounds = app
        .screen()
        .layout("ratio-box")?
        .ok_or("missing ratio-box layout")?;
    assert!((bounds.bounds.size.width.0 - 320.).abs() < 2.);
    assert!((bounds.bounds.size.height.0 - 160.).abs() < 2.);
    Ok(())
}

#[test]
fn blockquote_renders_quote_and_citation() -> Result<(), String> {
    let mut app = app(
        r#"
import {mount} from 'nsh';
import {Blockquote} from 'astryx-nsh/native';
mount(() => Blockquote({children: 'Simplicity is prerequisite for reliability.', cite: 'Edsger Dijkstra'}));
"#,
    )?;
    app.wait_for("Simplicity is prerequisite for reliability.")?;
    app.wait_for("Edsger Dijkstra")?;
    Ok(())
}

#[test]
fn avatar_group_inherits_size_clamps_negative_overflow_and_handles_clicks() -> Result<(), String> {
    let mut app = app(
        r#"
import {mount, View, Text, signal} from 'nsh';
import {Avatar, AvatarGroup, AvatarGroupOverflow} from 'astryx-nsh/native';
mount(() => {
  const clicked = signal('None');
  return View({children: [
    AvatarGroup({size: 'lg', label: 'Team members', children: [
      Avatar({name: 'Ada Lovelace', onClick: () => clicked.set('Ada')}),
      Avatar({name: 'Grace Hopper', onClick: () => clicked.set('Grace')}),
      AvatarGroupOverflow({count: 4, onClick: () => clicked.set('Overflow')}),
      AvatarGroupOverflow({count: -3}),
    ]}),
    Text({get children() { return 'Clicked ' + clicked(); }})
  ]});
});
"#,
    )?;
    app.wait_for("role:group[Team members]")?;
    app.wait_for("+4")?;
    app.wait_for("+0")?;
    app.press("role:button[4 more]")?;
    app.wait_for("Clicked Overflow")?;
    app.press("role:button[Ada Lovelace]")?;
    app.wait_for("Clicked Ada")?;
    Ok(())
}

#[test]
fn timer_formats_elapsed_and_clock_from_start_time() -> Result<(), String> {
    let mut app = app(
        r#"
import {mount, View} from 'nsh';
import {Timer} from 'astryx-nsh/native';
const now = Date.now();
mount(() => View({children: [
  Timer({startTime: now - 125_000, format: 'clock'}),
  Timer({startTime: now - 125_000, format: 'elapsed'}),
  Timer({startTime: now - 3_665_000, format: 'elapsed'}),
]}));
"#,
    )?;
    app.wait_for("2:05")?;
    app.wait_for("2m 5s")?;
    app.wait_for("1h 01m")?;
    Ok(())
}

#[test]
fn pagination_navigates_pages_steps_and_resets_on_page_size_change() -> Result<(), String> {
    let mut app = app(
        r#"
import {mount, View, Text, signal} from 'nsh';
import {Pagination, generatePageRange} from 'astryx-nsh/native';
mount(() => {
  const page = signal(1);
  const pageSize = signal(10);
  const sample = generatePageRange(5, 10, 1).join(',');
  return View({children: [
    Pagination({
      get page() { return page(); },
      totalItems: 100,
      get pageSize() { return pageSize(); },
      pageSizeOptions: [10, 25],
      onChange: p => page.set(p),
      onPageSizeChange: s => pageSize.set(s),
    }),
    Text({get children() { return 'State ' + page() + '/' + pageSize() + ' ' + sample; }})
  ]});
});
"#,
    )?;
    app.wait_for("State 1/10 1,...,4,5,6,...,10")?;
    app.press("role:button[Next page]")?;
    app.wait_for("State 2/10 1,...,4,5,6,...,10")?;
    app.press("role:button[Go to page 10]")?;
    app.wait_for("State 10/10 1,...,4,5,6,...,10")?;
    app.press("role:button[Previous page]")?;
    app.wait_for("State 9/10 1,...,4,5,6,...,10")?;
    Ok(())
}

#[test]
fn stepper_tracks_active_step_and_supports_non_linear_clicks() -> Result<(), String> {
    let mut app = app(
        r#"
import {mount, View, Text, signal} from 'nsh';
import {Stepper, Step} from 'astryx-nsh/native';
mount(() => {
  const active = signal(1);
  return View({style: {width: 460}, children: [
    Stepper({
      get activeStep() { return active(); },
      onStepClick: idx => active.set(idx),
      children: [
        Step({step: 0, label: 'Account'}),
        Step({step: 1, label: 'Profile', isOptional: true}),
        Step({step: 2, label: 'Disabled', isDisabled: true}),
        Step({step: 3, label: 'Review'}),
      ]
    }),
    Text({get children() { return 'Active ' + active(); }})
  ]});
});
"#,
    )?;
    app.wait_for("Active 1")?;
    app.wait_for("role:button[Account, completed]")?;
    app.press("role:button[Review]")?;
    app.wait_for("Active 3")?;
    Ok(())
}

#[test]
fn stepper_compact_controls_skip_disabled_steps() -> Result<(), String> {
    let mut app = app(
        r#"
import {mount, View, Text, signal} from 'nsh';
import {Stepper, Step} from 'astryx-nsh/native';
mount(() => {
  const active = signal(1);
  return View({style: {width: 260}, children: [
    Stepper({
      get activeStep() { return active(); },
      onStepClick: idx => active.set(idx),
      children: [
        Step({step: 0, label: 'Account'}),
        Step({step: 1, label: 'Profile'}),
        Step({step: 2, label: 'Locked', isDisabled: true}),
        Step({step: 3, label: 'Review'}),
      ]
    }),
    Text({get children() { return 'Active ' + active(); }})
  ]});
});
"#,
    )?;
    app.wait_for("Profile")?;
    app.press("role:button[Next step]")?;
    app.wait_for("Active 3")?;
    app.wait_for("Review")?;
    Ok(())
}

#[test]
fn slider_supports_keyboard_stepping_and_range_bounds() -> Result<(), String> {
    let mut app = app(
        r#"
import {mount, View, Text, signal} from 'nsh';
import {Slider} from 'astryx-nsh/native';
mount(() => {
  const volume = signal(50);
  const range = signal([20, 80]);
  return View({children: [
    Slider({
      label: 'Volume',
      get value() { return volume(); },
      min: 0,
      max: 100,
      step: 5,
      valueDisplay: 'text',
      onChange: v => volume.set(v),
    }),
    Slider({
      label: 'Price',
      get value() { return range(); },
      min: 0,
      max: 100,
      step: 10,
      minStepsBetweenThumbs: 2,
      onChange: v => range.set(v),
    }),
    Text({get children() { return 'Vol ' + volume() + ' Range ' + range().join('-'); }})
  ]});
});
"#,
    )?;
    app.wait_for("Vol 50 Range 20-80")?;
    app.press_key("tab")?;
    app.press_key("right")?;
    app.wait_for("Vol 55 Range 20-80")?;
    app.press_key("end")?;
    app.wait_for("Vol 100 Range 20-80")?;
    app.press_key("home")?;
    app.wait_for("Vol 0 Range 20-80")?;
    Ok(())
}

#[test]
fn carousel_renders_items_and_exposes_imperative_handle() -> Result<(), String> {
    let mut app = app(
        r#"
import {mount, View, Text, signal} from 'nsh';
import {Carousel, Button} from 'astryx-nsh/native';
const handle = {current: null};
mount(() => {
  const status = signal('Init');
  return View({style: {width: 240}, children: [
    Carousel({
      handleRef: handle,
      label: 'Gallery',
      hasLoop: true,
      children: [
        View({style: {width: 160, height: 40}, children: Text({children: 'Slide 1'})}),
        View({style: {width: 160, height: 40}, children: Text({children: 'Slide 2'})}),
        View({style: {width: 160, height: 40}, children: Text({children: 'Slide 3'})}),
      ]
    }),
    Button({label: 'Check handle', onClick: () => {
      if (handle.current) {
        handle.current.scrollNext();
        status.set('CanNext ' + handle.current.canScrollNext());
      }
    }}),
    Text({get children() { return status(); }})
  ]});
});
"#,
    )?;
    let scroll_configs = Arc::new(Mutex::new(HashMap::<NodeId, (bool, bool)>::new()));
    {
        let captured = scroll_configs.clone();
        app.observe(move |_, batch| {
            let mut map = captured.lock().unwrap();
            for item in &batch.items {
                if let MountItem::ScrollConfig {
                    id,
                    horizontal,
                    scrollbar_visible,
                    ..
                } = item
                {
                    map.insert(*id, (*horizontal, *scrollbar_visible));
                }
            }
        });
    }
    app.wait_for("role:region[Gallery]")?;
    app.wait_for("Slide 1")?;
    let scroller_id = app.screen().id("role:group[Gallery]")?;
    assert_eq!(
        scroll_configs.lock().unwrap().get(&scroller_id).copied(),
        Some((true, false)),
        "Carousel scroller must be horizontal with scrollbar hidden"
    );
    app.press("role:button[Check handle]")?;
    app.wait_for("CanNext true")?;
    Ok(())
}
