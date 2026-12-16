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
        .layout("role:button[/^April 15, 2026/]")?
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
    app.wait_for("role:listbox")?;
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
    app.press("role:button[/^Sprint window:/]")?;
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

#[test]
fn stage1_b2_b6_controlled_reject_external_reset_and_frozen_close() -> Result<(), String> {
    let mut app = app(
        r#"
import {mount, View, Text, signal} from 'nsh';
import {Button, DateInput, DateRangeInput, DateTimeInput, TimeInput} from 'astryx-nsh/native';

mount(() => {
  const rejectedDate = signal(null);
  const controlledDate = signal(null);
  const controlledRange = signal(null);
  const controlledTime = signal(null);
  const dtVal = signal('2026-08-10T09:00');
  const locked = signal(false);

  return View({style: {padding: 16, gap: 8}, children: [
    DateInput({
      label: 'Reject date',
      get value() { return rejectedDate(); },
      onChange: () => { /* intentionally reject */ },
    }),
    DateInput({
      label: 'Resettable date',
      get value() { return controlledDate(); },
      get isDisabled() { return locked(); },
      onChange: (next) => controlledDate.set(next),
    }),
    DateRangeInput({
      label: 'Resettable range',
      get value() { return controlledRange(); },
      presets: [{label: 'Jul week', start: '2026-07-02', end: '2026-07-08'}],
      onChange: (next) => controlledRange.set(next),
    }),
    TimeInput({
      label: 'Resettable time',
      hourFormat: '24h',
      get value() { return controlledTime(); },
      onChange: (next) => controlledTime.set(next),
    }),
    DateTimeInput({
      label: 'Clearable time DT',
      hourFormat: '24h',
      get value() { return dtVal(); },
      onChange: (next) => dtVal.set(next ?? ''),
    }),
    Button({label: 'Reset all', onClick: () => {
      controlledDate.set(null);
      controlledRange.set(null);
      controlledTime.set(null);
    }}),
    Button({label: 'Set external date', onClick: () => controlledDate.set('2026-05-01')}),
    Button({label: 'Lock date soon', onClick: () => { setTimeout(() => locked.set(true), 300); }}),
    Text({get children() {
      const r = controlledRange();
      return `d=${controlledDate() || 'empty'} r=${r ? r.start : 'empty'} t=${controlledTime() || 'empty'} dt=${dtVal()}`;
    }}),
  ]});
});
"#,
    )?;

    app.wait_for("d=empty r=empty t=empty dt=2026-08-10T09:00")?;

    // Controlled value={null} where parent rejects onChange must NOT display rejected value
    app.type_text("Reject date", "2026-04-15")?;
    app.press_key("enter")?;
    app.wait(Duration::from_millis(40))?;
    assert!(
        !app.screen().shows("Apr 15, 2026"),
        "Controlled DateInput starting null must not leak rejected value"
    );

    // Controlled value={null} -> accept -> external Reset to null must clear display without resurrection
    app.type_text("Resettable date", "2026-04-15")?;
    app.press_key("enter")?;
    app.wait_for("d=2026-04-15 r=empty t=empty dt=2026-08-10T09:00")?;

    app.press("role:button[/Resettable range:/]")?;
    app.wait_for("Jul week")?;
    app.press("role:button[Jul week]")?;
    app.wait_for("d=2026-04-15 r=2026-07-02 t=empty dt=2026-08-10T09:00")?;

    app.type_text("Resettable time", "11:30")?;
    app.press_key("enter")?;
    app.wait_for("d=2026-04-15 r=2026-07-02 t=11:30 dt=2026-08-10T09:00")?;

    app.press("role:button[Reset all]")?;
    app.wait_for("d=empty r=empty t=empty dt=2026-08-10T09:00")?;
    assert!(
        !app.screen().shows("Apr 15, 2026"),
        "External reset to null must clear DateInput display"
    );
    assert!(
        !app.screen().shows("11:30"),
        "External reset to null must clear TimeInput display"
    );
    assert!(
        !app.screen().shows("Jul 2"),
        "External reset to null must clear DateRangeInput trigger display"
    );

    // Stale invalid draft cleared when external props.value updates
    app.type_text("Resettable date", "bad-date")?;
    app.press_key("enter")?;
    app.wait_for("Enter a valid date")?;
    app.press("role:button[Set external date]")?;
    app.wait_for("d=2026-05-01 r=empty t=empty dt=2026-08-10T09:00")?;
    assert!(
        !app.screen().shows("Enter a valid date"),
        "External props.value update must clear stale entry error"
    );
    assert!(
        !app.screen().shows("bad-date"),
        "External props.value update must replace stale invalid draft"
    );
    app.wait_for("May 1, 2026")?;

    // Opening popover then toggling isDisabled=true must auto-close the popover
    app.press("role:button[Lock date soon]")?;
    app.press("role:button[Open calendar] >> nth=1")?;
    app.wait_for("May 2026")?;
    app.wait(Duration::from_millis(400))?;
    assert!(
        !app.screen().shows("May 2026"),
        "Disabling DateInput while open must auto-close its calendar popover"
    );

    // DateTimeInput: clearing time segment + blur restores committed time instead of staying blank
    app.clear("Clearable time DT (Time)")?;
    app.press("role:button[Reset all]")?;
    app.wait(Duration::from_millis(40))?;
    app.wait_for("09:00")?;
    Ok(())
}

#[test]
fn stage1_b3_b5_date_time_input_non_modal_listbox_and_split_errors() -> Result<(), String> {
    let mut app = app(
        r#"
import {mount, View, Text, signal} from 'nsh';
import {DateTimeInput} from 'astryx-nsh/native';

mount(() => {
  const val = signal('2026-08-10T09:00');
  const emptyVal = signal(null);
  const dateErrs = signal(0);

  return View({style: {padding: 16, gap: 12}, children: [
    DateTimeInput({
      label: 'Release',
      hourFormat: '24h',
      timeOptionInterval: 30,
      get value() { return val(); },
      onChange: (next) => val.set(next ?? ''),
      onEntryErrorChange: (err) => { if (err) dateErrs.set(dateErrs() + 1); },
    }),
    DateTimeInput({
      label: 'Empty guarded',
      hourFormat: '24h',
      timeOptionInterval: 30,
      dateConstraints: [() => false],
      get value() { return emptyVal(); },
      onChange: (next) => emptyVal.set(next),
    }),
    Text({get children() { return `val=${val()} dateErrs=${dateErrs()} empty=${emptyVal() || 'none'}`; }}),
  ]});
});
"#,
    )?;

    app.wait_for("val=2026-08-10T09:00 dateErrs=0 empty=none")?;

    // Open time preset listbox via chevron: must NOT mount modal dialog / Close popover button,
    // and focus stays on time input so ArrowDown + Enter commits 09:30!
    app.press("role:button[Choose preset time] >> nth=0")?;
    app.wait_for("text:09:30")?;
    assert!(
        !app.screen().shows("Close popover"),
        "Time preset popover must be non-modal without Close popover button"
    );
    app.press_key("down")?;
    app.press_key("enter")?;
    app.wait_for("val=2026-08-10T09:30 dateErrs=0 empty=none")?;

    // Open listbox via Alt+ArrowDown, replace with custom time '14:07', press Enter -> typed text wins over highlighted preset!
    app.press_key("alt+down")?;
    app.wait_for("text:10:00")?;
    app.clear("Release (Time)")?;
    app.type_text("Release (Time)", "14:07")?;
    app.press_key("enter")?;
    app.wait_for("val=2026-08-10T14:07 dateErrs=0 empty=none")?;

    // Invalid time '99:99' reports time error (NOT date error) and does NOT trigger date onEntryErrorChange
    app.clear("Release (Time)")?;
    app.type_text("Release (Time)", "99:99")?;
    app.press_key("enter")?;
    app.wait_for("Enter a valid time")?;
    assert!(
        !app.screen().shows("Enter a valid date"),
        "Invalid time must NOT display date error message"
    );
    app.wait_for("val=2026-08-10T14:07 dateErrs=0 empty=none")?;

    // Selecting a time on an empty DateTimeInput with dateConstraints must NOT fabricate a constrained date
    app.type_text("Empty guarded (Time)", "10:00")?;
    app.press_key("enter")?;
    app.wait(Duration::from_millis(40))?;
    app.wait_for("val=2026-08-10T14:07 dateErrs=0 empty=none")?;
    Ok(())
}

#[test]
fn stage1_b7_b8_calendar_bounds_home_end_controlled_focus_and_inverted_time_range()
-> Result<(), String> {
    let mut app = app(
        r#"
import {mount, View, Text, signal} from 'nsh';
import {Calendar, TimeInput} from 'astryx-nsh/native';

mount(() => {
  const picked = signal('none');
  const twoMonthFocus = signal('2026-03-15');
  const t = signal('12:00');
  return View({style: {padding: 16, gap: 12}, children: [
    Calendar({
      mode: 'single',
      focusDate: '2026-04-15',
      min: '2026-04-01',
      max: '2026-04-30',
      onChange: (v) => picked.set(String(v)),
      /* controlled focusDate intentionally NOT updated on onFocusDateChange */
    }),
    Calendar({
      mode: 'single',
      numberOfMonths: 2,
      get focusDate() { return twoMonthFocus(); },
      onFocusDateChange: (iso) => twoMonthFocus.set(iso),
    }),
    TimeInput({
      label: 'Inverted range',
      hourFormat: '24h',
      min: '17:00',
      max: '09:00',
      get value() { return t(); },
      onChange: (next) => t.set(next ?? ''),
    }),
    Text({get children() { return `picked=${picked()} two=${twoMonthFocus()} t=${t()}`; }}),
  ]});
});
"#,
    )?;

    app.wait_for("April 2026")?;
    app.wait_for("picked=none two=2026-03-15 t=12:00")?;

    // Prev/Next month buttons are disabled when min/max constrain to April 2026
    let prev = app
        .screen()
        .accessibility(Some("role:button[Previous month] >> nth=0"))?
        .expect("Previous month a11y");
    let next = app
        .screen()
        .accessibility(Some("role:button[Next month] >> nth=0"))?
        .expect("Next month a11y");
    assert!(prev.disabled, "Previous month must be disabled at min month");
    assert!(next.disabled, "Next month must be disabled at max month");

    // Home on April 1 (Wednesday) must stay in April; End on April 30 must stay in April;
    // PageDown must NOT jump into May; ArrowRight on April 30 with controlled focusDate + Enter must NOT select May 1!
    app.press("role:button[/^April 1, 2026/] >> nth=0")?;
    app.wait_for("picked=2026-04-01 two=2026-03-15 t=12:00")?;
    app.press_key("home")?;
    app.wait(Duration::from_millis(30))?;
    app.press_key("enter")?;
    app.wait_for("picked=2026-04-01 two=2026-03-15 t=12:00")?;

    app.press("role:button[/^April 30, 2026/] >> nth=0")?;
    app.wait_for("picked=2026-04-30 two=2026-03-15 t=12:00")?;
    app.press_key("end")?;
    app.press_key("pagedown")?;
    app.press_key("right")?;
    app.press_key("enter")?;
    app.wait(Duration::from_millis(40))?;
    app.wait_for("picked=2026-04-30 two=2026-03-15 t=12:00")?;

    // Two-month view (March–April): ArrowRight from April 30 shifts minimally to April–May (2026-04-01)
    app.press("role:button[/^April 30, 2026/] >> nth=1")?;
    app.press_key("right")?;
    app.wait_for("picked=2026-04-30 two=2026-04-01 t=12:00")?;
    app.wait_for("May 2026")?;

    // Inverted min/max on TimeInput + ArrowUp/ArrowDown must NOT panic
    app.type_text("Inverted range", "12:00")?;
    app.press_key("up")?;
    app.press_key("down")?;
    app.wait_for("picked=2026-04-30 two=2026-04-01 t=12:00")?;
    Ok(())
}

#[test]
fn stage3_b1_to_b4_single_owner_overlay_blur_and_combobox_regressions() -> Result<(), String> {
    let mut app = app(
        r#"
import {mount, View, Text, signal} from 'nsh';
import {Button, DateInput, DateTimeInput, InputGroup, InputGroupText} from 'astryx-nsh/native';

mount(() => {
  const grpDate = signal('2026-04-10');
  const dt = signal('2026-08-10T09:00');
  const emptyDt = signal(null);
  const dateErrs = signal(0);

  return View({style: {padding: 16, gap: 12}, children: [
    InputGroup({
      label: 'Grouped window',
      children: [
        InputGroupText({children: 'From'}),
        DateInput({
          label: 'Grouped date',
          get value() { return grpDate(); },
          onChange: (next) => grpDate.set(next ?? ''),
          onEntryErrorChange: (err) => { if (err) dateErrs.set(dateErrs() + 1); },
        }),
      ],
    }),
    DateTimeInput({
      label: 'Schedule',
      hourFormat: '24h',
      timeOptionInterval: 30,
      get value() { return dt(); },
      onChange: (next) => dt.set(next ?? ''),
    }),
    DateTimeInput({
      label: 'Empty min DT',
      hourFormat: '24h',
      min: '2026-08-05T09:00',
      timeOptionInterval: 60,
      get value() { return emptyDt(); },
      onChange: (next) => emptyDt.set(next),
    }),
    Button({label: 'Blur sink', onClick: () => {}}),
    Text({get children() { return `grp=${grpDate()} dt=${dt()} errs=${dateErrs()}`; }}),
  ]});
});
"#,
    )?;

    app.wait_for("grp=2026-04-10 dt=2026-08-10T09:00 errs=0")?;

    // B1: DateInput inside InputGroup anchors calendar dialog BELOW the input row (never overlapping at y+6)
    let input_bounds = app
        .screen()
        .layout("role:combobox[Grouped date]")?
        .expect("Grouped date input bounds")
        .bounds;
    app.press("role:button[Open calendar] >> nth=0")?;
    app.wait_for("role:dialog[Choose date]")?;
    let dialog_bounds = app
        .screen()
        .layout("role:dialog[Choose date]")?
        .expect("Calendar dialog bounds")
        .bounds;
    assert!(
        dialog_bounds.origin.y.0 >= input_bounds.origin.y.0 + input_bounds.size.height.0 - 2.0,
        "DateInput dialog inside InputGroup must open below input row: input={input_bounds:?}, dialog={dialog_bounds:?}"
    );
    app.press_key("escape")?;
    app.wait(Duration::from_millis(40))?;
    assert!(!app.screen().shows("April 2026"));

    // B4: Typing partial draft '2026-04-' + ArrowDown opens calendar WITHOUT blurring or reporting unreadable error
    app.clear("Grouped date")?;
    app.type_text("Grouped date", "2026-04-")?;
    app.press_key("down")?;
    app.wait_for("role:dialog[Choose date]")?;
    app.wait(Duration::from_millis(40))?;
    assert!(
        !app.screen().shows("Enter a valid date"),
        "ArrowDown on partial draft must not trigger false blur unreadable error"
    );
    app.wait_for("grp=2026-04-10 dt=2026-08-10T09:00 errs=0")?;
    app.press_key("escape")?;
    app.wait(Duration::from_millis(40))?;
    assert!(!app.screen().shows("April 2026"));

    // B2: From unfocused time input, click Choose preset time -> type '09:15' -> blur commits cleanly (no leaked suppress flag)
    app.press("role:button[Blur sink]")?;
    app.press("role:button[Choose preset time] >> nth=0")?;
    app.wait_for("role:listbox")?;
    app.clear("Schedule (Time)")?;
    app.type_text("Schedule (Time)", "09:15")?;
    app.press("role:button[Blur sink]")?;
    app.wait_for("grp=2026-04-10 dt=2026-08-10T09:15 errs=1")?;

    // Repeat with invalid '99:99' -> blur must validate and show 'Enter a valid time'
    app.press("role:button[Choose preset time] >> nth=0")?;
    app.wait_for("role:listbox")?;
    app.clear("Schedule (Time)")?;
    app.type_text("Schedule (Time)", "99:99")?;
    app.press("role:button[Blur sink]")?;
    app.wait_for("Enter a valid time")?;

    // B3: Shift+Tab closes open time listbox cleanly
    app.press("role:button[Choose preset time] >> nth=0")?;
    app.wait_for("role:listbox")?;
    app.press_key("shift+tab")?;
    app.wait(Duration::from_millis(40))?;
    assert!(
        !app.screen().shows("09:30"),
        "Shift+Tab must close DateTimeInput time preset listbox"
    );

    // Stage 3 Nit #1: Empty DateTimeInput with min='2026-08-05T09:00' must NOT prematurely block '08:00' before date chosen
    app.press("role:button[Choose preset time] >> nth=1")?;
    app.wait_for("role:option[08:00]")?;
    Ok(())
}

#[test]
fn grouped_input_rejections_render_group_status_and_yield_to_caller_error() -> Result<(), String> {
    let mut app = app(
        r#"
import {mount, View, Text, signal} from 'nsh';
import {InputGroup, InputGroupText, NumberInput, DateInput} from 'astryx-nsh/native';

mount(() => {
  const num = signal(4);
  const date = signal('2026-04-10');
  return View({style: {width: 480, padding: 16, gap: 12}, children: [
    InputGroup({
      label: 'Booking',
      children: [
        InputGroupText({children: 'For'}),
        NumberInput({
          label: 'Seats',
          isLabelHidden: true,
          get value() { return num(); },
          onChange: n => num.set(n),
          min: 0,
          max: 10,
        }),
        DateInput({
          label: 'Day',
          isLabelHidden: true,
          get value() { return date(); },
          onChange: n => date.set(n ?? ''),
        }),
      ],
    }),
    InputGroup({
      label: 'Checked group',
      status: {type: 'error', message: 'Check booking'},
      children: [
        NumberInput({label: 'Qty', isLabelHidden: true, value: 2, onChange: () => {}}),
      ],
    }),
    Text({get children() { return `num=${num()} date=${date()}`; }}),
  ]});
});
"#,
    )?;

    app.wait_for("num=4 date=2026-04-10")?;
    app.type_text("role:spinbutton[Seats]", "1a")?;
    app.press_key("return")?;
    app.wait_for("Enter a number.")?;

    app.clear("role:spinbutton[Seats]")?;
    app.press_key("return")?;
    app.wait_for_gone("Enter a number.", Duration::from_secs(1))?;

    app.type_text("role:combobox[Day]", "bad-date")?;
    app.press_key("return")?;
    app.wait_for("Enter a valid date")?;
    app.clear("role:combobox[Day]")?;
    app.press_key("return")?;
    app.wait_for("num=4 date=")?;
    app.wait_for_gone("Enter a valid date", Duration::from_secs(1))?;

    // A caller-provided group error message takes precedence over member rejections.
    app.type_text("role:spinbutton[Qty]", "1a")?;
    app.press_key("return")?;
    assert!(app.screen().shows("Check booking"));
    assert!(!app.screen().shows("Enter a number."));
    Ok(())
}
