#![cfg(not(target_arch = "wasm32"))]

use nsh_core::platform::{Idiom, Os};
use nsh_engine::{Bundle, EngineConfig};
use nsh_testing::Headless;

fn app(source: &str) -> Result<Headless, String> {
    let mut config = EngineConfig::new(Bundle::source(source.to_owned()));
    config.ui_sets = vec![astryx_nsh::registry()];
    config.environment.os = Os::MacOs;
    config.environment.idiom = Idiom::Desktop;
    Headless::start(config).map_err(|e| e.to_string())
}

#[test]
fn calendar_selects_single_and_range_and_navigates_via_handle() -> Result<(), String> {
    let mut app = app(
        r#"
import {mount, View, Text, signal} from 'nsh';
import {
  Calendar,
  Button,
  isSameDay,
  isDateInRange,
  getWeekNumber,
} from 'astryx-nsh/native';

mount(() => {
  const single = signal('2026-03-10');
  const range = signal(null);
  let handle = null;
  const helperSummary = `${isSameDay('2026-03-10', '2026-03-10')}|${isDateInRange('2026-03-15', '2026-03-10', '2026-03-20')}|${getWeekNumber('2026-01-01')}`;
  return View({children: [
    Text({children: `helpers=${helperSummary}`}),
    Button({label: 'Jump May', onClick: () => handle && handle.navigateTo('2026-05-01')}),
    Calendar({
      get value() { return single(); },
      min: '2026-03-05',
      max: '2026-05-25',
      hasWeekNumbers: true,
      handleRef: h => { handle = h; },
      onChange: next => single.set(next),
    }),
    Text({get children() { return `single=${single()}`; }}),
    Calendar({
      mode: 'range',
      focusDate: '2026-06-01',
      minRangeSpan: 2,
      maxRangeSpan: 5,
      get value() { return range(); },
      onChange: next => range.set(next),
    }),
    Text({get children() {
      const r = range();
      return r ? `range=${r.start}..${r.end}` : 'range=none';
    }}),
  ]});
});
"#,
    )?;

    app.wait_for("helpers=true|true|1")?;
    app.wait_for("March 2026")?;
    app.wait_for("single=2026-03-10")?;

    // Disabled date before min should not change value
    app.press("role:button[March 3, 2026]")?;
    app.wait_for("single=2026-03-10")?;

    // Valid date selection
    app.press("role:button[March 18, 2026]")?;
    app.wait_for("single=2026-03-18")?;

    // Imperative handle navigation
    app.press("role:button[Jump May]")?;
    app.wait_for("May 2026")?;

    // Range selection respecting minRangeSpan=2 and maxRangeSpan=5
    app.press("role:button[June 10, 2026]")?;
    app.press("role:button[June 20, 2026]")?;
    app.wait_for("range=none")?;
    app.press("role:button[June 13, 2026]")?;
    app.wait_for("range=2026-06-10..2026-06-13")?;
    Ok(())
}

#[test]
fn date_input_picks_from_popover_validates_typed_entry_and_clears() -> Result<(), String> {
    let mut app = app(
        r#"
import {mount, View, Text, signal} from 'nsh';
import {DateInput} from 'astryx-nsh/native';

mount(() => {
  const value = signal('2026-04-12');
  const err = signal('');
  return View({children: [
    DateInput({
      label: 'Launch date',
      get value() { return value(); },
      min: '2026-04-01',
      max: '2026-04-30',
      hasClear: true,
      onChange: next => value.set(next ?? ''),
      onEntryErrorChange: e => err.set(e ? e.kind : ''),
    }),
    Text({get children() { return `val=${value() || 'empty'}`; }}),
    Text({get children() { return `err=${err() || 'none'}`; }}),
  ]});
});
"#,
    )?;

    app.wait_for("val=2026-04-12")?;
    app.press("role:button[Open calendar]")?;
    app.wait_for("April 2026")?;
    app.press("role:button[April 22, 2026]")?;
    app.wait_for("val=2026-04-22")?;

    app.press("role:button[Clear date]")?;
    app.wait_for("val=empty")?;

    app.type_text("Launch date", "2026-05-10")?;
    app.press_key("enter")?;
    app.wait_for("err=outOfRange")?;
    Ok(())
}

#[test]
fn date_range_input_applies_presets_respects_span_cap_and_clears() -> Result<(), String> {
    let mut app = app(
        r#"
import {mount, View, Text, signal} from 'nsh';
import {DateRangeInput} from 'astryx-nsh/native';

mount(() => {
  const range = signal(null);
  return View({children: [
    DateRangeInput({
      label: 'Reporting window',
      get value() { return range(); },
      maxRangeSpan: 7,
      presets: [
        {label: '5-day sprint', start: '2026-07-01', end: '2026-07-05'},
        {label: '30-day window', start: '2026-07-01', end: '2026-07-30'},
      ],
      onChange: next => range.set(next),
    }),
    Text({get children() {
      const r = range();
      return r ? `range=${r.start}..${r.end}` : 'range=none';
    }}),
  ]});
});
"#,
    )?;

    app.wait_for("range=none")?;
    app.press("role:button[Reporting window]")?;
    app.wait_for("5-day sprint")?;
    app.press("role:button[30-day window]")?;
    app.wait_for("range=none")?;
    app.press("role:button[5-day sprint]")?;
    app.wait_for("range=2026-07-01..2026-07-05")?;
    app.press("role:button[Clear date range]")?;
    app.wait_for("range=none")?;
    Ok(())
}

#[test]
fn time_input_steps_with_arrows_and_parses_typed_time() -> Result<(), String> {
    let mut app = app(
        r#"
import {mount, View, Text, signal} from 'nsh';
import {TimeInput} from 'astryx-nsh/native';

mount(() => {
  const value = signal('09:00');
  return View({children: [
    TimeInput({
      label: 'Standup time',
      get value() { return value(); },
      hourFormat: '24h',
      increment: 15,
      hasClear: true,
      onChange: next => value.set(next ?? ''),
    }),
    Text({get children() { return `time=${value() || 'empty'}`; }}),
  ]});
});
"#,
    )?;

    app.wait_for("text:time=09:00")?;
    app.type_text("Standup time", "")?;
    app.press_key("up")?;
    app.wait_for("text:time=09:15")?;
    app.press_key("down")?;
    app.wait_for("text:time=09:00")?;
    app.clear("Standup time")?;
    app.type_text("Standup time", "14:30")?;
    app.press_key("enter")?;
    app.wait_for("text:time=14:30")?;
    app.press("role:button[Clear time]")?;
    app.wait_for("time=empty")?;
    Ok(())
}

#[test]
fn date_time_input_combines_calendar_pick_and_preset_time_dropdown() -> Result<(), String> {
    let mut app = app(
        r#"
import {mount, View, Text, signal} from 'nsh';
import {DateTimeInput} from 'astryx-nsh/native';

mount(() => {
  const value = signal('2026-08-10T09:00');
  return View({children: [
    DateTimeInput({
      label: 'Release window',
      get value() { return value(); },
      hourFormat: '24h',
      timeOptionInterval: 30,
      hasClear: true,
      onChange: next => value.set(next ?? ''),
    }),
    Text({get children() { return `dt=${value() || 'empty'}`; }}),
  ]});
});
"#,
    )?;

    app.wait_for("text:dt=2026-08-10T09:00")?;
    app.press("role:button[Open calendar]")?;
    app.wait_for("August 2026")?;
    app.press("role:button[August 14, 2026]")?;
    app.wait_for("text:dt=2026-08-14T09:00")?;

    app.press("role:button[Choose preset time]")?;
    app.wait_for("text:10:30")?;
    app.press("role:button[10:30]")?;
    app.wait_for("text:dt=2026-08-14T10:30")?;

    app.press("role:button[Clear date and time]")?;
    app.wait_for("dt=empty")?;
    Ok(())
}
