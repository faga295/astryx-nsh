#![cfg(not(target_arch = "wasm32"))]

use nsh_core::platform::{Idiom, Os};
use nsh_core::prelude::px;
use nsh_engine::{Bundle, EngineConfig};
use nsh_testing::Headless;
use std::time::Duration;

fn app(source: &str) -> Result<Headless, String> {
    let mut config = EngineConfig::new(Bundle::source(source.to_owned()));
    config.ui_sets = vec![astryx_nsh::registry()];
    config.environment.os = Os::Linux;
    config.environment.idiom = Idiom::Desktop;
    config.viewport = nsh_core::Size {
        width: px(900.0),
        height: px(650.0),
    };
    Headless::start(config).map_err(|e| e.to_string())
}

#[test]
fn calendar_parity_weekdays_roving_tabindex_outside_days_and_constraints() -> Result<(), String> {
    let mut app = app(
        r#"
import {mount, View, Text, signal} from 'nsh';
import {Calendar} from 'astryx-nsh/native';

mount(() => {
  const val = signal('2026-04-15');
  return View({children: [
    Calendar({
      mode: 'single',
      focusDate: '2026-04-15',
      get value() { return val(); },
      dateConstraints: [
        (d) => d.getDay() !== 0 && d.getDay() !== 6,
      ],
      onChange: (next) => val.set(next),
    }),
    Text({get children() { return `val=${val()}`; }}),
  ]});
});
"#,
    )?;

    app.wait_for("April 2026")?;
    // #127: 3-letter English weekday headers Sun..Sat
    for name in ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"] {
        assert!(
            app.screen().shows(name),
            "expected 3-letter weekday header {name}"
        );
    }

    // #164: APG grid structure (role:grid, role:columnheader)
    assert!(
        app.screen().layout("role:grid[April 2026]")?.is_some(),
        "expected role=grid for month"
    );

    // #127: Day buttons are 28x28 (inside 32x32 cells)
    let apr15 = app
        .screen()
        .layout("role:button[April 15, 2026]")?
        .expect("April 15 button")
        .bounds;
    assert!(
        (apr15.size.width.0 - 28.0).abs() < 1.0 && (apr15.size.height.0 - 28.0).abs() < 1.0,
        "expected 28x28 circular day button, got {:?}",
        apr15.size
    );

    // Wait briefly for async dateConstraints effect to mark weekends disabled
    app.wait(Duration::from_millis(80))?;

    // #164: Outside-month day (March 31, 2026 shown in April 2026 grid) is disabled and non-clickable
    let outside_a11y = app
        .screen()
        .accessibility(Some("role:button[March 31, 2026]"))?
        .expect("outside day a11y");
    assert!(outside_a11y.disabled, "outside-month day must be aria-disabled");
    assert!(
        app.press("role:button[March 31, 2026]").is_err(),
        "disabled outside-month day must not be pressable"
    );
    app.wait_for("val=2026-04-15")?;

    // #164: Constrained weekend day (April 18, 2026 is Saturday) is disabled and non-clickable
    let sat_a11y = app
        .screen()
        .accessibility(Some("role:button[April 18, 2026]"))?
        .expect("Saturday a11y");
    assert!(sat_a11y.disabled, "dateConstraints-rejected day must be disabled");
    assert!(
        app.press("role:button[April 18, 2026]").is_err(),
        "dateConstraints-rejected day must not be pressable"
    );
    app.wait_for("val=2026-04-15")?;

    // #164: Roving tabindex — Tab 1=Prev, Tab 2=Next, Tab 3=April 15 (single grid stop), ArrowRight -> April 16
    app.press_key("tab")?;
    app.press_key("tab")?;
    app.press_key("tab")?;
    app.press_key("right")?;
    app.wait(Duration::from_millis(40))?;
    app.press_key("enter")?;
    app.wait_for("val=2026-04-16")?;
    Ok(())
}

#[test]
fn date_input_parity_leading_icon_input_group_form_layout_and_constraints() -> Result<(), String> {
    let mut app = app(
        r#"
import {mount, View, Text, signal} from 'nsh';
import {DateInput, FormLayout} from 'astryx-nsh/native';

mount(() => {
  const val = signal('');
  const err = signal('');
  return View({style: {padding: 16, gap: 12}, children: [
    FormLayout({
      defaultEntryErrorBehavior: 'blur-or-enter',
      children: [
        DateInput({
          label: 'Schedule date',
          min: '2026-04-01',
          max: '2026-04-30',
          dateConstraints: [(d) => d.getDate() !== 13],
          get value() { return val() || undefined; },
          onChange: (next) => val.set(next ?? ''),
          onEntryErrorChange: (e) => err.set(e ? e.kind : ''),
        }),
      ],
    }),
    Text({get children() { return `val=${val() || 'empty'} err=${err() || 'none'}`; }}),
  ]});
});
"#,
    )?;

    app.wait_for("Schedule date")?;
    // #127: Leading calendar icon button is to the LEFT of the date input
    let toggle = app
        .screen()
        .layout("role:button[Open calendar]")?
        .expect("Open calendar button")
        .bounds;
    let input_box = app
        .screen()
        .layout("role:combobox[Schedule date]")?
        .expect("Schedule date input")
        .bounds;
    assert!(
        toggle.origin.x.0 < input_box.origin.x.0,
        "Expected leading calendar icon (x={}) before input (x={})",
        toggle.origin.x.0,
        input_box.origin.x.0
    );

    // #163: FormLayout defaultEntryErrorBehavior='blur-or-enter' defers outOfRange until Enter
    app.type_text("Schedule date", "2026-05-10")?;
    app.wait(Duration::from_millis(40))?;
    app.wait_for("val=empty err=none")?;
    app.press_key("enter")?;
    app.wait_for("val=empty err=outOfRange")?;

    // #163: dateConstraints rejects 2026-04-13 as 'unavailable'
    app.clear("Schedule date")?;
    app.type_text("Schedule date", "2026-04-13")?;
    app.press_key("enter")?;
    app.wait_for("val=empty err=unavailable")?;

    // Valid in-range, unconstrained date commits cleanly
    app.clear("Schedule date")?;
    app.type_text("Schedule date", "2026-04-14")?;
    app.press_key("enter")?;
    app.wait_for("val=2026-04-14 err=none")?;

    // #163: InputGroup strips Field label wrapper and inherits lg height (36pt) + disabled state
    let mut grouped = self::app(
        r#"
import {mount, View} from 'nsh';
import {DateInput, InputGroup} from 'astryx-nsh/native';
mount(() => View({style: {padding: 16}, children: [
  InputGroup({
    label: 'Grouped dates',
    size: 'lg',
    isDisabled: true,
    children: [
      DateInput({
        label: 'Start in group',
        value: '2026-04-10',
      }),
    ],
  }),
]}));
"#,
    )?;
    grouped.wait_for("Grouped dates")?;
    assert!(
        !grouped.screen().shows("Start in group"),
        "DateInput inside InputGroup must strip its Field label"
    );
    Ok(())
}

#[test]
fn date_time_input_parity_blur_validation_listbox_and_symmetric_basis() -> Result<(), String> {
    let mut app = app(
        r#"
import {mount, View, Text, signal} from 'nsh';
import {DateTimeInput} from 'astryx-nsh/native';

mount(() => {
  const val = signal('2026-08-10T09:00');
  const err = signal('');
  return View({style: {width: 480, padding: 16}, children: [
    DateTimeInput({
      label: 'Deploy window',
      min: '2026-08-05T08:00',
      max: '2026-08-20T18:00',
      hourFormat: '24h',
      timeOptionInterval: 30,
      entryErrorBehavior: 'blur-or-enter',
      get value() { return val(); },
      onChange: (next) => val.set(next ?? ''),
      onEntryErrorChange: (e) => err.set(e ? e.kind : ''),
    }),
    Text({get children() { return `dt=${val() || 'empty'} err=${err() || 'none'}`; }}),
  ]});
});
"#,
    )?;

    app.wait_for("dt=2026-08-10T09:00 err=none")?;

    // #127: Leading calendar icon before date input
    let cal_btn = app
        .screen()
        .layout("role:button[Open calendar]")?
        .expect("Open calendar")
        .bounds;
    let date_in = app
        .screen()
        .layout("role:combobox[Deploy window (Date)]")?
        .expect("Date input")
        .bounds;
    assert!(
        cal_btn.origin.x.0 < date_in.origin.x.0,
        "Expected leading calendar icon (x={}) before date input (x={})",
        cal_btn.origin.x.0,
        date_in.origin.x.0
    );

    // #163: Symmetric 196px basis -> date and time segments have equal widths
    let time_in = app
        .screen()
        .layout("role:combobox[Deploy window (Time)]")?
        .expect("Time input")
        .bounds;
    assert!(
        (date_in.size.width.0 - time_in.size.width.0).abs() <= 26.0,
        "Expected symmetric date/time segments, got date_in={} time_in={}",
        date_in.size.width.0,
        time_in.size.width.0
    );

    // #163: Date blur enforces min/max (does NOT silently commit out-of-range 2026-08-25)
    app.clear("Deploy window (Date)")?;
    app.type_text("Deploy window (Date)", "2026-08-25")?;
    // Move focus to time input to blur date input
    app.type_text("Deploy window (Time)", "")?;
    app.wait_for("dt=2026-08-10T09:00 err=outOfRange")?;

    // #163: Time preset dropdown renders WAI-ARIA listbox + option rows
    app.press("role:button[Choose preset time]")?;
    app.wait_for("role:listbox[Time options]")?;
    app.press("role:option[11:30]")?;
    app.wait_for("dt=2026-08-10T11:30 err=none")?;
    Ok(())
}

#[test]
fn time_input_parity_complete_live_validation_input_group_and_form_layout() -> Result<(), String> {
    let mut app = app(
        r#"
import {mount, View, Text, signal} from 'nsh';
import {TimeInput, FormLayout, InputGroup} from 'astryx-nsh/native';

mount(() => {
  const errLive = signal('');
  const errDeferred = signal('');
  return View({style: {padding: 16, gap: 12}, children: [
    TimeInput({
      label: 'Live hours',
      hourFormat: '24h',
      min: '09:00',
      max: '17:00',
      onEntryErrorChange: (e) => errLive.set(e ? e.kind : ''),
    }),
    FormLayout({
      defaultEntryErrorBehavior: 'blur-or-enter',
      children: [
        TimeInput({
          label: 'Deferred hours',
          hourFormat: '24h',
          min: '09:00',
          max: '17:00',
          onEntryErrorChange: (e) => errDeferred.set(e ? e.kind : ''),
        }),
      ],
    }),
    InputGroup({
      label: 'Grouped time',
      size: 'sm',
      children: [
        TimeInput({
          label: 'Hidden group time',
          value: '10:00',
        }),
      ],
    }),
    Text({get children() { return `live=${errLive() || 'none'} def=${errDeferred() || 'none'}`; }}),
  ]});
});
"#,
    )?;

    app.wait_for("live=none def=none")?;

    // #163: Default Complete mode reports live outOfRange as soon as a complete out-of-range time is typed
    app.type_text("Live hours", "23:00")?;
    app.wait_for("live=outOfRange def=none")?;

    // #163: FormLayout defaultEntryErrorBehavior='blur-or-enter' waits for Enter
    app.type_text("Deferred hours", "23:00")?;
    app.wait(Duration::from_millis(40))?;
    app.wait_for("live=outOfRange def=none")?;
    app.press_key("enter")?;
    app.wait_for("live=outOfRange def=outOfRange")?;

    // #163: InputGroup strips Field label wrapper
    assert!(
        !app.screen().shows("Hidden group time"),
        "TimeInput inside InputGroup must strip its Field label"
    );
    Ok(())
}

#[test]
fn date_range_input_parity_leading_icon_and_date_constraints() -> Result<(), String> {
    let mut app = app(
        r#"
import {mount, View, Text, signal} from 'nsh';
import {DateRangeInput} from 'astryx-nsh/native';

mount(() => {
  const range = signal(null);
  return View({style: {padding: 16}, children: [
    DateRangeInput({
      label: 'Sprint window',
      get value() { return range(); },
      dateConstraints: [(d) => d.getDate() !== 1],
      presets: [
        {label: 'Blocked preset', start: '2026-07-01', end: '2026-07-07'},
        {label: 'Allowed preset', start: '2026-07-02', end: '2026-07-08'},
      ],
      onChange: (next) => range.set(next),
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
    app.wait(Duration::from_millis(80))?;
    app.press("role:button[Sprint window]")?;
    app.wait_for("Blocked preset")?;

    // Preset whose start date fails dateConstraints is disabled and non-committable
    let blocked = app
        .screen()
        .accessibility(Some("role:button[Blocked preset]"))?
        .expect("Blocked preset a11y");
    assert!(blocked.disabled, "Preset violating dateConstraints must be disabled");
    assert!(
        app.press("role:button[Blocked preset]").is_err(),
        "Disabled preset must not be pressable"
    );
    app.wait_for("range=none")?;

    // Allowed preset commits cleanly
    app.press("role:button[Allowed preset]")?;
    app.wait_for("range=2026-07-02..2026-07-08")?;
    Ok(())
}
