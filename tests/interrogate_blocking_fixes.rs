#![cfg(not(target_arch = "wasm32"))]

use nsh_core::{
    EventKind, EventPayload, MouseButton, MouseEvent,
    geometry::{point, px, size},
    platform::{ColorScheme, Idiom, Os},
};
use nsh_engine::{Bundle, EngineConfig};
use nsh_testing::{DragOptions, Headless, windowed_root};
use std::time::Duration;

fn start_cfg(
    source: &str,
    os: Os,
    idiom: Idiom,
    dark: bool,
    viewport: (f32, f32),
    manual_clock: bool,
) -> Result<Headless, String> {
    let mut config = EngineConfig::new(Bundle::source(source.to_owned()));
    config.environment.os = os;
    config.environment.idiom = idiom;
    config.environment.color_scheme = if dark {
        ColorScheme::Dark
    } else {
        ColorScheme::Light
    };
    config.viewport = size(px(viewport.0), px(viewport.1));
    config.ui_sets = vec![astryx_nsh::registry()];
    if manual_clock {
        config.clock = nsh_core::time::Clock::manual(std::time::SystemTime::UNIX_EPOCH);
    }
    Headless::start(config).map_err(|e| e.to_string())
}

fn lum(rgba: u32) -> f32 {
    let r = ((rgba >> 24) & 0xff) as f32 / 255.0;
    let g = ((rgba >> 16) & 0xff) as f32 / 255.0;
    let b = ((rgba >> 8) & 0xff) as f32 / 255.0;
    0.2126 * r + 0.7152 * g + 0.0722 * b
}

// ===========================================================================
// Finding 1: TopNavMenu / TopNavMegaMenu panel_hovered latches true
// ===========================================================================

#[test]
fn f01_top_nav_menu_panel_hovered_latches_after_select() -> Result<(), String> {
    let source = r#"
import {mount, View, Text, signal} from 'nsh';
import {TopNav, TopNavMenu} from 'astryx-nsh/native';
mount(() => {
  const picked = signal('None');
  return View({style: {width: 800, height: 400, padding: 20}, children: [
    TopNav({children: [
      TopNavMenu({
        label: 'Resources',
        delay: 50,
        hideDelay: 100,
        items: [
          {title: 'Documentation', description: 'Guides', onClick: () => picked.set('Documentation')},
          {title: 'Changelog', description: 'History', onClick: () => picked.set('Changelog')}
        ]
      })
    ]}),
    View({testID: 'outside-area', style: {width: 200, height: 100, marginTop: 150}, children: [
      Text({get children() { return `Picked ${picked()}`; }})
    ]})
  ]});
});
"#;
    let mut app = start_cfg(source, Os::MacOs, Idiom::Desktop, false, (800., 400.), false)?;
    app.wait_for("Resources")?;
    app.hover("role:button[Resources]")?;
    app.wait_for("Documentation")?;
    app.hover("role:menuitem[Documentation]")?;
    app.press("role:menuitem[Documentation]")?;
    app.wait_for("Picked Documentation")?;
    app.wait_for_gone("Documentation", Duration::from_secs(2))?;

    app.hover("id:outside-area")?;
    app.hover("role:button[Resources]")?;
    app.wait_for("Documentation")?;
    app.hover("id:outside-area")?;
    app.wait(Duration::from_millis(400))?;

    let still_open = app.screen().shows("Documentation");
    println!("TopNavMenu still open 400ms after leaving trigger (hideDelay=100ms): {still_open}");
    assert!(
        !still_open,
        "TopNavMenu stayed open after hover-leave because panel_hovered remained latched true"
    );
    Ok(())
}

#[test]
fn f02_top_nav_mega_menu_panel_hovered_latches_after_select() -> Result<(), String> {
    let source = r#"
import {mount, View, Text, signal} from 'nsh';
import {TopNav, TopNavMegaMenu, TopNavMegaMenuItem} from 'astryx-nsh/native';
mount(() => {
  const picked = signal('None');
  return View({style: {width: 800, height: 400, padding: 20}, children: [
    TopNav({children: [
      TopNavMegaMenu({
        label: 'Products',
        delay: 50,
        hideDelay: 100,
        items: TopNavMegaMenuItem({
          title: 'Core UI',
          description: 'Accessible components',
          onClick: () => picked.set('Core UI')
        })
      })
    ]}),
    View({testID: 'outside-area', style: {width: 200, height: 100, marginTop: 150}, children: [
      Text({get children() { return `Picked ${picked()}`; }})
    ]})
  ]});
});
"#;
    let mut app = start_cfg(source, Os::MacOs, Idiom::Desktop, false, (800., 400.), false)?;
    app.wait_for("Products")?;
    app.hover("role:button[Products]")?;
    app.wait_for("Core UI")?;
    app.hover("role:button[Core UI]")?;
    app.press("role:button[Core UI]")?;
    app.wait_for("Picked Core UI")?;
    app.wait_for_gone("Core UI", Duration::from_secs(2))?;

    app.hover("id:outside-area")?;
    app.hover("role:button[Products]")?;
    app.wait_for("Core UI")?;
    app.hover("id:outside-area")?;
    app.wait(Duration::from_millis(400))?;

    let still_open = app.screen().shows("Core UI");
    println!("TopNavMegaMenu still open 400ms after leaving trigger (hideDelay=100ms): {still_open}");
    assert!(
        !still_open,
        "TopNavMegaMenu stayed open after hover-leave because panel_hovered remained latched true"
    );
    Ok(())
}

// ===========================================================================
// Finding 2: DateRangeInput / DateInput / DateTimeInput popover width overflow
// ===========================================================================

#[test]
fn f03_date_inputs_popover_width_overflows_presets_calendar_and_mobile() -> Result<(), String> {
    // (a) DateRangeInput with presets (same pattern as docs/examples/date-range-input/App.tsx)
    let src_presets = r#"
import {mount, View, signal} from 'nsh';
import {DateRangeInput} from 'astryx-nsh/native';
mount(() => {
  const range = signal({start: '2026-07-01', end: '2026-07-07'});
  return View({style: {width: 900, height: 600, padding: 20}, children: [
    DateRangeInput({
      label: 'Reporting period',
      get value() { return range(); },
      presets: [
        {label: 'First week of July', start: '2026-07-01', end: '2026-07-07'},
        {label: 'Mid July sprint', start: '2026-07-08', end: '2026-07-14'}
      ],
      onChange: next => range.set(next)
    })
  ]});
});
"#;
    let mut app_p = start_cfg(src_presets, Os::MacOs, Idiom::Desktop, false, (900., 600.), false)?;
    app_p.wait_for("Reporting period")?;
    app_p.press("role:button[Reporting period]")?;
    app_p.wait_for("August 2026")?;
    let dlg_p = app_p.screen().layout("role:dialog")?.unwrap().bounds;
    let next_p = app_p.screen().layout("role:button[Next month]")?.unwrap().bounds;
    let aug22_p = app_p.screen().layout("role:button[August 22, 2026]")?.unwrap().bounds;
    let overflow_presets = (next_p.origin.x.0 + next_p.size.width.0) - (dlg_p.origin.x.0 + dlg_p.size.width.0);

    // (b) DateRangeInput without presets (2 months)
    let src_2mo = r#"
import {mount, View} from 'nsh';
import {DateRangeInput} from 'astryx-nsh/native';
mount(() => View({style: {width: 900, height: 600, padding: 20}, children: [
  DateRangeInput({label: 'Period', value: {start: '2026-07-01', end: '2026-07-07'}})
]}));
"#;
    let mut app_2 = start_cfg(src_2mo, Os::MacOs, Idiom::Desktop, false, (900., 600.), false)?;
    app_2.wait_for("Period")?;
    app_2.press("role:button[Period]")?;
    app_2.wait_for("August 2026")?;
    let dlg_2 = app_2.screen().layout("role:dialog")?.unwrap().bounds;
    let cal_2 = app_2.screen().layout("role:group[Calendar]")?.unwrap().bounds;
    let overflow_2mo = (cal_2.origin.x.0 + cal_2.size.width.0) - (dlg_2.origin.x.0 + dlg_2.size.width.0);

    // (c) DateInput (1 month)
    let src_1mo = r#"
import {mount, View} from 'nsh';
import {DateInput} from 'astryx-nsh/native';
mount(() => View({style: {width: 800, height: 600, padding: 20}, children: [
  DateInput({label: 'Launch date', value: '2026-07-01'})
]}));
"#;
    let mut app_1 = start_cfg(src_1mo, Os::MacOs, Idiom::Desktop, false, (800., 600.), false)?;
    app_1.wait_for("Launch date")?;
    app_1.press("role:button[Open calendar]")?;
    app_1.wait_for("July 2026")?;
    let dlg_1 = app_1.screen().layout("role:dialog")?.unwrap().bounds;
    let cal_1 = app_1.screen().layout("role:group[Calendar]")?.unwrap().bounds;
    let overflow_1mo = (cal_1.origin.x.0 + cal_1.size.width.0) - (dlg_1.origin.x.0 + dlg_1.size.width.0);

    // (d) DateRangeInput on 390px mobile viewport
    let mut app_m = start_cfg(src_2mo, Os::Ios, Idiom::Phone, false, (390., 700.), false)?;
    app_m.wait_for("Period")?;
    app_m.press("role:button[Period]")?;
    app_m.wait_for("July 2026")?;
    assert!(!app_m.screen().shows("August 2026"), "390px mobile DateRangeInput should drop to 1 month");
    let dlg_m = app_m.screen().layout("role:dialog")?.unwrap().bounds;
    let jul25_m = app_m.screen().layout("role:button[July 25, 2026]")?.unwrap().bounds;
    let overflow_mobile = (dlg_m.origin.x.0 + dlg_m.size.width.0)
        .max(jul25_m.origin.x.0 + jul25_m.size.width.0)
        - 390.0;

    println!(
        "DateRangeInput+presets: dialog_w={}pt, next_right={}pt vs dialog_right={}pt (overflow={overflow_presets:.1}pt, aug22_right={}pt)",
        dlg_p.size.width.0,
        next_p.origin.x.0 + next_p.size.width.0,
        dlg_p.origin.x.0 + dlg_p.size.width.0,
        aug22_p.origin.x.0 + aug22_p.size.width.0
    );
    println!(
        "DateRangeInput(no presets): dialog_w={}pt, cal_w={}pt (cal_overflow={overflow_2mo:.1}pt)",
        dlg_2.size.width.0, cal_2.size.width.0
    );
    println!(
        "DateInput(1-mo): dialog_w={}pt, cal_w={}pt (cal_overflow={overflow_1mo:.1}pt)",
        dlg_1.size.width.0, cal_1.size.width.0
    );
    println!(
        "DateRangeInput(390px mobile): dialog_w={}pt, aug22_right={}pt (viewport_overflow={overflow_mobile:.1}pt)",
        dlg_m.size.width.0,
        jul25_m.origin.x.0 + jul25_m.size.width.0
    );

    assert!(
        overflow_presets <= 0.0 && overflow_2mo <= 0.0 && overflow_1mo <= 0.0 && overflow_mobile <= 0.0,
        "Calendar/presets overflow Popover: presets={overflow_presets:.1}pt, 2mo={overflow_2mo:.1}pt, 1mo={overflow_1mo:.1}pt, mobile={overflow_mobile:.1}pt"
    );
    Ok(())
}

// ===========================================================================
// Finding 3: Calendar 2-month ArrowRight jumps focus to Month 2 outside day
// ===========================================================================

#[test]
fn f04_calendar_two_month_arrow_focus_jumps_to_outside_day() -> Result<(), String> {
    let source = r#"
import {mount, View, Text, signal} from 'nsh';
import {Calendar} from 'astryx-nsh/native';
mount(() => {
  const val = signal('2026-03-30');
  return View({style: {width: 800, height: 500, padding: 20}, children: [
    Calendar({
      numberOfMonths: 2,
      focusDate: '2026-03-30',
      get value() { return val(); },
      onChange: v => val.set(v)
    }),
    Text({get children() { return `Val=${val()}`; }})
  ]});
});
"#;
    let mut app = start_cfg(source, Os::Linux, Idiom::Desktop, false, (800., 500.), false)?;
    app.wait_for("March 2026")?;
    app.wait_for("April 2026")?;
    let apr_header = app.screen().layout("text:April 2026")?.unwrap().bounds;
    // APG roving tabindex: Tab 1 -> Previous month, Tab 2 -> March 30 (single active day stop in March grid)
    for _ in 0..2 {
        app.press_key("tab")?;
    }
    app.clear_commands();
    app.press_key("right")?;
    app.wait(Duration::from_millis(80))?;

    let focused_id = app.screen().commands().iter().rev().find_map(|(id, cmd)| {
        matches!(cmd, nsh_core::Command::Focus).then_some(*id)
    });
    let focused_bounds = focused_id.and_then(|id| {
        app.screen()
            .layout_nodes()
            .into_iter()
            .find(|n| n.id == id)
            .map(|n| n.bounds)
    });
    println!(
        "2-month Calendar (Mar+Apr 2026): Apr_header={apr_header:?}, ArrowRight from Mar 30 focused={focused_bounds:?}"
    );
    let fb = focused_bounds.expect("expected Focus command after ArrowRight from Mar 30");
    assert!(
        fb.origin.x.0 < apr_header.origin.x.0 - 40.0,
        "ArrowRight from March 30 jumped focus into April's dimmed leading outside-day cell ({fb:?}) instead of March's in-month March 31!"
    );
    Ok(())
}

// ===========================================================================
// Findings 4-8: DropdownMenu & MenuSurface
// ===========================================================================

#[test]
fn f05_dropdown_menu_leaked_pointer_drag_double_fires_checkbox() -> Result<(), String> {
    let source = r#"
import {mount, View, Text, signal} from 'nsh';
import {DropdownMenu, DropdownMenuItem, DropdownMenuCheckboxItem} from 'astryx-nsh/native';
mount(() => {
  const checked = signal(false);
  const calls = signal(0);
  return View({style: {padding: 40}, children: [
    DropdownMenu({
      button: {label: 'View options'},
      children: [
        DropdownMenuItem({label: 'Disabled row', isDisabled: true}),
        DropdownMenuCheckboxItem({
          label: 'Show grid',
          get value() { return checked(); },
          onChange: next => {
            calls.set(calls() + 1);
            checked.set(next);
          }
        })
      ]
    }),
    Text({get children() { return `Checked=${checked()} Calls=${calls()}`; }})
  ]});
});
"#;
    let mut app = start_cfg(source, Os::MacOs, Idiom::Desktop, false, (600., 400.), true)?;
    app.wait_for("View options")?;
    app.drag_and_hold("View options", point(px(0.), px(50.)), DragOptions::default())?;
    app.wait_for("Disabled row")?;
    let disabled_id = app.screen().id("role:menuitem[Disabled row]")?;
    app.engine().control().dispatch_event(
        disabled_id,
        EventKind::MouseUp,
        EventPayload::Mouse(MouseEvent::released(
            point(px(10.), px(10.)),
            point(px(50.), px(90.)),
            Default::default(),
            MouseButton::Left,
        )),
    );
    app.drop_held()?;
    app.wait(Duration::from_millis(50))?;

    let grid_id = app.screen().id("role:menuitemcheckbox[Show grid]")?;
    app.engine().control().dispatch_event(
        grid_id,
        EventKind::MouseUp,
        EventPayload::Mouse(MouseEvent::released(
            point(px(10.), px(10.)),
            point(px(50.), px(120.)),
            Default::default(),
            MouseButton::Left,
        )),
    );
    app.press("role:menuitemcheckbox[Show grid]")?;
    app.wait(Duration::from_millis(100))?;
    let texts = app.screen().texts().iter().map(|s| s.to_string()).collect::<Vec<_>>();
    println!("After drag-release on disabled row then normal click on checkbox: {texts:?}");
    assert!(
        texts.iter().any(|t| t == "Checked=true Calls=1"),
        "Checkbox double-fired onChange due to leaked pointer_drag_open! texts={texts:?}"
    );
    Ok(())
}

#[test]
fn f06_dropdown_menu_leaked_pointer_drag_fires_destructive_on_later_mouseup() -> Result<(), String> {
    let source = r#"
import {mount, View, Text, signal} from 'nsh';
import {DropdownMenu, DropdownMenuItem} from 'astryx-nsh/native';
mount(() => {
  const fired = signal('none');
  return View({style: {width: 600, height: 400, padding: 40}, children: [
    DropdownMenu({
      button: {label: 'Project actions'},
      children: [
        DropdownMenuItem({label: 'Rename', onClick: () => fired.set('Rename')}),
        DropdownMenuItem({label: 'Delete forever', variant: 'destructive', onClick: () => fired.set('Delete forever')})
      ]
    }),
    Text({get children() { return `Fired=${fired()}`; }})
  ]});
});
"#;
    let mut app = start_cfg(source, Os::MacOs, Idiom::Desktop, false, (600., 400.), true)?;
    app.wait_for("Project actions")?;
    app.drag_and_hold("Project actions", point(px(250.), px(200.)), DragOptions::default())?;
    app.wait_for("Rename")?;
    app.drop_held()?;
    app.wait(Duration::from_millis(50))?;

    let del_id = app.screen().id("role:menuitem[Delete forever]")?;
    app.engine().control().dispatch_event(
        del_id,
        EventKind::MouseUp,
        EventPayload::Mouse(MouseEvent::released(
            point(px(10.), px(10.)),
            point(px(50.), px(120.)),
            Default::default(),
            MouseButton::Left,
        )),
    );
    app.wait(Duration::from_millis(100))?;
    let texts = app.screen().texts().iter().map(|s| s.to_string()).collect::<Vec<_>>();
    println!("After drag-off trigger + later MouseUp on Delete forever: {texts:?}");
    assert!(
        texts.iter().any(|t| t == "Fired=none"),
        "Unintended MouseUp activated destructive item due to leaked pointer_drag_open! texts={texts:?}"
    );
    Ok(())
}

#[test]
fn f07_dropdown_menu_loading_trigger_opens_on_pointer_down() -> Result<(), String> {
    let source = r#"
import {mount, View} from 'nsh';
import {DropdownMenu, DropdownMenuItem} from 'astryx-nsh/native';
mount(() => View({style: {padding: 40}, children: [
  DropdownMenu({
    button: {label: 'Busy actions', isLoading: true},
    children: [DropdownMenuItem({label: 'Secret item'})]
  })
]}));
"#;
    let mut app = start_cfg(source, Os::MacOs, Idiom::Desktop, false, (600., 400.), true)?;
    app.wait_for("Busy actions")?;
    app.press("role:button[Busy actions]")?;
    app.wait(Duration::from_millis(100))?;
    let opened = app.screen().shows("Secret item");
    println!("Loading DropdownMenu opened on pointer press: {opened}");
    assert!(
        !opened,
        "DropdownMenu with button.isLoading=true opened on pointer-down!"
    );
    Ok(())
}

#[test]
fn f08_dropdown_menu_controlled_reject_swallows_next_keyboard_open() -> Result<(), String> {
    let source = r#"
import {mount, View, Text, signal} from 'nsh';
import {DropdownMenu, DropdownMenuItem} from 'astryx-nsh/native';
mount(() => {
  const allow = signal(false);
  const open = signal(false);
  const requests = signal(0);
  return View({style: {padding: 40}, children: [
    DropdownMenu({
      button: {label: 'Guarded menu'},
      get isMenuOpen() { return open(); },
      onOpenChange: next => {
        requests.set(requests() + 1);
        if (allow()) open.set(next);
      },
      children: [DropdownMenuItem({label: 'Action'})]
    }),
    View({testID: 'unlock', role: 'button', focusable: true, onPress: () => allow.set(true), children: [
      Text({children: 'Unlock'})
    ]}),
    Text({get children() { return `Requests=${requests()} Open=${open()}`; }})
  ]});
});
"#;
    let mut app = start_cfg(source, Os::MacOs, Idiom::Desktop, false, (600., 400.), true)?;
    app.wait_for("Guarded menu")?;
    app.drag_and_hold("Guarded menu", point(px(120.), px(120.)), DragOptions::default())?;
    app.drop_held()?;
    app.wait_for("Requests=1 Open=false")?;

    app.press("id:unlock")?;
    app.press_key("tab")?;
    app.press_key("return")?;
    app.wait(Duration::from_millis(100))?;
    let texts = app.screen().texts().iter().map(|s| s.to_string()).collect::<Vec<_>>();
    println!("After controlled reject + drag-off + keyboard Return: {texts:?}");
    assert!(
        texts.iter().any(|t| t.contains("Open=true")),
        "Keyboard Return on DropdownMenu trigger was swallowed by stale opened_on_down! texts={texts:?}"
    );
    Ok(())
}

#[test]
fn f09_dropdown_menu_drag_release_reports_zero_detail() -> Result<(), String> {
    let source = r#"
import {mount, View, Text, signal} from 'nsh';
import {DropdownMenu, DropdownMenuItem} from 'astryx-nsh/native';
mount(() => {
  const detail = signal(-1);
  return View({style: {padding: 40}, children: [
    DropdownMenu({
      button: {label: 'Actions'},
      children: [
        DropdownMenuItem({label: 'Rename', onClick: e => detail.set(e.detail)})
      ]
    }),
    Text({get children() { return `Detail=${detail()}`; }})
  ]});
});
"#;
    let mut app = start_cfg(source, Os::MacOs, Idiom::Desktop, false, (600., 400.), true)?;
    app.wait_for("Actions")?;
    app.drag_and_hold("Actions", point(px(0.), px(50.)), DragOptions::default())?;
    app.wait_for("Rename")?;
    let rename_id = app.screen().id("role:menuitem[Rename]")?;
    app.engine().control().dispatch_event(
        rename_id,
        EventKind::MouseUp,
        EventPayload::Mouse(MouseEvent::released(
            point(px(10.), px(10.)),
            point(px(50.), px(90.)),
            Default::default(),
            MouseButton::Left,
        )),
    );
    app.drop_held()?;
    app.wait_for_gone("Rename", Duration::from_secs(2))?;
    let texts = app.screen().texts().iter().map(|s| s.to_string()).collect::<Vec<_>>();
    println!("Drag-release onClick e.detail: {texts:?}");
    assert!(
        !texts.iter().any(|t| t == "Detail=0"),
        "Mouse drag-release activation reported e.detail=0 (keyboard sentinel) instead of >0! texts={texts:?}"
    );
    Ok(())
}

#[test]
fn f10_dropdown_menu_header_footer_clipped_when_menu_overflows() -> Result<(), String> {
    let source = r#"
import {mount, View} from 'nsh';
import {DropdownMenu, DropdownMenuItem, Button} from 'astryx-nsh/native';
mount(() => View({style: {width: 600, height: 500, padding: 20}, children: [
  DropdownMenu({
    button: {label: 'Long menu'},
    menuMaxHeight: 160,
    header: Button({label: 'Header btn'}),
    footer: Button({label: 'Footer btn'}),
    children: Array.from({length: 15}, (_, i) => DropdownMenuItem({label: `Item ${i + 1}`}))
  })
]}));
"#;
    let mut app = start_cfg(source, Os::MacOs, Idiom::Desktop, false, (600., 500.), true)?;
    app.wait_for("Long menu")?;
    app.press("role:button[Long menu]")?;
    app.wait_for("Item 1")?;
    let dialog = app.screen().layout("role:dialog")?.unwrap().bounds;
    let footer = app.screen().layout("role:button[Footer btn]")?.unwrap().bounds;
    let dialog_bottom = dialog.origin.y.0 + dialog.size.height.0;
    let footer_bottom = footer.origin.y.0 + footer.size.height.0;
    println!(
        "DropdownMenu (menuMaxHeight=160): dialog={dialog:?} (bottom={dialog_bottom}), footer={footer:?} (bottom={footer_bottom})"
    );
    assert!(
        footer_bottom <= dialog_bottom,
        "DropdownMenu footer pushed outside overflow_hidden dialog! dialog_bottom={dialog_bottom}, footer_bottom={footer_bottom}"
    );
    Ok(())
}

// ===========================================================================
// Findings 9-11: NumberInput & InputGroup
// ===========================================================================

#[test]
fn f11_number_input_arrow_clears_non_clearable_at_max() -> Result<(), String> {
    let source = r#"
import {mount, View, Text, signal} from 'nsh';
import {NumberInput} from 'astryx-nsh/native';
mount(() => {
  const val = signal(10);
  const events = signal('');
  return View({style: {padding: 20}, children: [
    NumberInput({
      label: 'Retries',
      get value() { return val(); },
      onChange: v => {
        val.set(v);
        events.set(events() + (v === undefined || v === null ? 'NULL;' : `${v};`));
      },
      min: 0,
      max: 10,
      step: 1,
      hasClear: false
    }),
    Text({get children() { return `Val=${val() ?? 'NONE'} Events=${events()}`; }})
  ]});
});
"#;
    let mut app = start_cfg(source, Os::MacOs, Idiom::Desktop, false, (600., 400.), false)?;
    app.wait_for("Val=10 Events=")?;
    app.clear("role:spinbutton")?;
    app.press_key("up")?;
    app.wait(Duration::from_millis(100))?;
    let texts = app.screen().texts().iter().map(|s| s.to_string()).collect::<Vec<_>>();
    println!("After clear + ArrowUp at max=10 (hasClear=false): {texts:?}");
    assert!(
        !texts.iter().any(|t| t.contains("Val=NONE")),
        "NumberInput with hasClear=false emitted None on ArrowUp at max! texts={texts:?}"
    );
    Ok(())
}

#[test]
fn f12_number_input_inside_disabled_input_group_a11y_disabled_false() -> Result<(), String> {
    let source = r#"
import {mount, View, Text, signal} from 'nsh';
import {InputGroup, NumberInput} from 'astryx-nsh/native';
mount(() => {
  const val = signal(5);
  return View({style: {padding: 20}, children: [
    InputGroup({
      label: 'Limits',
      isDisabled: true,
      children: [NumberInput({label: 'Retries', get value() { return val(); }, onChange: n => val.set(n)})]
    }),
    Text({get children() { return `Val=${val()}`; }}),
  ]});
});
"#;
    let mut app = start_cfg(source, Os::MacOs, Idiom::Desktop, false, (600., 400.), false)?;
    app.wait_for("Retries")?;
    // Per docs/architecture-invariants.md §5 (spec:AST-085 / DisabledTabStop::Focusable),
    // disabled form inputs remain keyboard-focusable (tab-reachable) while announcing
    // disabled state via accessibility_description and rejecting edits via readonly+guards.
    let a11y = app.screen().accessibility(Some("role:spinbutton"))?.unwrap();
    assert!(
        a11y.description.as_deref().unwrap_or_default().contains("Disabled"),
        "NumberInput inside disabled InputGroup must announce Disabled in accessibility description, got: {a11y:?}"
    );
    assert!(
        app.type_text("role:spinbutton", "99").is_err(),
        "NumberInput inside disabled InputGroup must reject typed edits as non-editable"
    );
    assert!(
        app.screen().shows("Val=5"),
        "NumberInput inside disabled InputGroup must reject typed edits"
    );
    Ok(())
}

#[test]
fn f13_input_group_flex_1_overrides_explicit_field_width() -> Result<(), String> {
    let source = r#"
import {mount, View} from 'nsh';
import {InputGroup, TextInput} from 'astryx-nsh/native';
mount(() => View({style: {width: 400, padding: 16}, children: [
  InputGroup({
    label: 'Host and port',
    children: [
      TextInput({testID: 'host-field', label: 'Host', isLabelHidden: true, value: 'example.com'}),
      TextInput({testID: 'port-field', label: 'Port', isLabelHidden: true, value: '443', width: 80})
    ]
  })
]}));
"#;
    let mut app = start_cfg(source, Os::MacOs, Idiom::Desktop, false, (400., 300.), false)?;
    app.wait_for("id:port-field")?;
    let host_w = app.screen().layout("id:host-field")?.unwrap().bounds.size.width.0;
    let port_w = app.screen().layout("id:port-field")?.unwrap().bounds.size.width.0;
    println!("InputGroup explicit width=80 on port-field: host_w={host_w:.1}pt, port_w={port_w:.1}pt");
    assert!(
        (port_w - 80.0).abs() < 4.0,
        "InputGroup flex_1() overrode explicit width=80 on Port TextInput: host_w={host_w:.1}pt, port_w={port_w:.1}pt"
    );
    Ok(())
}

// ===========================================================================
// Findings 12-16: Lightbox, CodeBlock, Overlay, Dark Mode, NavIcon & Toast
// ===========================================================================

#[test]
fn f14_lightbox_video_contrast_in_light_mode() -> Result<(), String> {
    let source = r#"
import {mount, View} from 'nsh';
import {Lightbox} from 'astryx-nsh/native';
mount(() => View({style: {width: 800, height: 600}, children: [
  Lightbox({
    isOpen: true,
    media: [{src: 'https://example.com/demo.mp4', alt: 'Demo video clip', type: 'video'}]
  })
]}));
"#;
    let mut app = start_cfg(source, Os::MacOs, Idiom::Desktop, false, (800., 600.), false)?;
    app.wait_for("Demo video clip")?;
    let text_color = app.screen().span_style("text:Demo video clip")?.color.0;
    let container_bg = app
        .screen()
        .view_style("role:image[Demo video clip]")?
        .and_then(|s| s.background_color);
    println!(
        "Lightbox video in Light Mode: text=#{text_color:08x}, bg={:?}",
        container_bg.map(|c| format!("#{c:08x}"))
    );
    assert_ne!(
        Some(text_color),
        container_bg,
        "Lightbox video placeholder renders white text (#{text_color:08x}) on white surface (#{:08x}) in light mode!",
        container_bg.unwrap_or(0)
    );
    Ok(())
}

#[test]
fn f15_code_block_section_invisible_controls_and_stale_media_theme() -> Result<(), String> {
    let source = r#"
import {mount, View, signal} from 'nsh';
import {CodeBlock, MediaTheme, Button} from 'astryx-nsh/native';
mount(() => {
  const mode = signal('light');
  return View({style: {width: 600, padding: 20, gap: 12, backgroundColor: '#ffffff'}, children: [
    Button({label: 'Switch dark', onClick: () => mode.set('dark')}),
    MediaTheme({
      get mode() { return mode(); },
      children: [
        CodeBlock({title: 'dynamic.rs', code: 'fn main() {}', language: 'rust'})
      ]
    }),
    CodeBlock({
      testID: 'sec-cb',
      title: 'section.rs',
      code: 'fn sec() {}',
      language: 'rust',
      container: 'section',
      endContent: Button({label: 'Review'}),
      syntaxTheme: {
        name: 'custom-dark',
        tokens: { background: '#1e1e1e', variable: '#ffffff' }
      }
    })
  ]});
});
"#;
    let mut app = start_cfg(source, Os::MacOs, Idiom::Desktop, false, (600., 500.), false)?;
    app.wait_for("dynamic.rs — rust")?;
    let dyn_before = app.screen().span_style("text:dynamic.rs — rust")?.color.0;
    app.press("role:button[Switch dark]")?;
    app.wait(Duration::from_millis(100))?;
    let dyn_after = app.screen().span_style("text:dynamic.rs — rust")?.color.0;

    let sec_bg = app.screen().view_style("id:sec-cb")?.and_then(|s| s.background_color);
    let review_bg = app.screen().view_style("role:button[Review]")?.and_then(|s| s.background_color);
    let review_fg = app.screen().span_style("text:Review")?.color.0;
    println!(
        "CodeBlock dynamic MediaTheme title: before=#{dyn_before:08x}, after=#{dyn_after:08x}; container='section'+dark syntaxTheme (Light Mode): sec_bg={sec_bg:?}, Review bg={:?}, fg=#{review_fg:08x}",
        review_bg.map(|c| format!("#{c:08x}"))
    );
    assert!(
        dyn_before != dyn_after && review_fg != 0xffffffff,
        "CodeBlock stale MediaTheme (#{dyn_before:08x} -> #{dyn_after:08x}) AND container='section' renders white button text (#{review_fg:08x}) on transparent background (sec_bg={sec_bg:?})!"
    );
    Ok(())
}

#[test]
fn f16_overlay_min_height_stuck_after_close_and_stale_media_theme() -> Result<(), String> {
    let source = r#"
import {mount, View, Text, signal} from 'nsh';
import {Overlay, MediaTheme, Button} from 'astryx-nsh/native';
mount(() => {
  const open = signal(true);
  const mode = signal('light');
  return View({style: {width: 400, padding: 20, gap: 12}, children: [
    Button({label: 'Toggle overlay', onClick: () => open.set(!open())}),
    Button({label: 'Switch media', onClick: () => mode.set('dark')}),
    Overlay({
      testID: 'host-overlay',
      position: 'bottom',
      get isOpen() { return open(); },
      content: View({style: {height: 140}, children: [Text({children: 'Tall caption'})]}),
      children: View({style: {height: 40}, children: [Text({children: 'Small target'})]})
    }),
    MediaTheme({
      get mode() { return mode(); },
      children: [
        Overlay({
          position: 'fill',
          scrim: false,
          isOpen: true,
          content: Text({children: 'Scrimless text'}),
          children: View({style: {height: 40}})
        })
      ]
    })
  ]});
});
"#;
    let mut app = start_cfg(source, Os::MacOs, Idiom::Desktop, false, (400., 500.), false)?;
    app.wait_for("Tall caption")?;
    let h_open = app.screen().layout("id:host-overlay")?.unwrap().bounds.size.height.0;
    app.press("role:button[Toggle overlay]")?;
    app.wait_for_gone("Tall caption", Duration::from_secs(2))?;
    let h_closed = app.screen().layout("id:host-overlay")?.unwrap().bounds.size.height.0;

    app.press("role:button[Switch media]")?;
    app.wait(Duration::from_millis(100))?;
    let ov_after = app.screen().span_style("text:Scrimless text")?.color.0;
    println!(
        "Overlay host height: open={h_open}pt, closed={h_closed}pt (child=40pt); scrim=false after MediaTheme->dark: text=#{ov_after:08x} (expected #ffffffff)"
    );
    assert!(
        h_closed <= 50.0 && ov_after == 0xffffffff,
        "Overlay stayed stuck at {h_closed}pt after close AND scrim=false text stayed #{ov_after:08x} after MediaTheme switched to dark!"
    );
    Ok(())
}

#[test]
fn f18_nav_icon_astryx_text_and_toast_contrast_regressions() -> Result<(), String> {
    // Part A: NavIcon with Astryx <Text> in Light & Dark modes
    let nav_src = r#"
import {mount, View} from 'nsh';
import {NavIcon, Text} from 'astryx-nsh/native';
mount(() => View({style: {padding: 20}, children: [
  NavIcon({testID: 'nav-icon', icon: Text({children: 'A'})})
]}));
"#;
    let mut nav_results = Vec::new();
    for dark in [false, true] {
        let mut app = start_cfg(nav_src, Os::MacOs, Idiom::Desktop, dark, (400., 300.), false)?;
        app.wait_for("text:A")?;
        app.wait(Duration::from_millis(80))?;
        let bg = app.screen().view_style("id:nav-icon")?.and_then(|s| s.background_color).unwrap_or(0);
        let fg = app.screen().span_style("text:A")?.color.0;
        let mode = if dark { "dark" } else { "light" };
        println!("NavIcon + Astryx Text ({mode}): bg=#{bg:08x}, fg=#{fg:08x}, lum_diff={:.3}", (lum(bg) - lum(fg)).abs());
        nav_results.push((mode, bg, fg));
    }

    // Part B: Toast with JS Astryx <Text> + ghost <Button>
    let toast_js = r#"
import {mount, View, Text as NshText} from 'nsh';
import {Toast, Text as AstryxText, Button} from 'astryx-nsh/native';
mount(() => View({style: {width: 800, height: 400, padding: 20, gap: 12}, children: [
  Toast({testID: 't-nsh', type: 'info', body: NshText({children: 'NshBody'})}),
  Toast({testID: 't-asx', type: 'info', body: AstryxText({children: 'AsxBody'}), endContent: Button({label: 'Undo', variant: 'ghost'})})
]}));
"#;
    let mut app_tl = start_cfg(toast_js, Os::MacOs, Idiom::Desktop, false, (800., 400.), false)?;
    app_tl.wait_for("Undo")?;
    let tl_bg = app_tl.screen().view_style("id:t-asx")?.and_then(|s| s.background_color).unwrap_or(0);
    let tl_nsh = app_tl.screen().span_style("text:NshBody")?.color.0;
    let tl_asx = app_tl.screen().span_style("text:AsxBody")?.color.0;
    let tl_btn = app_tl.screen().span_style("text:Undo")?.color.0;
    println!("Toast JS (light): bg=#{tl_bg:08x}, nsh.Text=#{tl_nsh:08x}, Astryx.Text=#{tl_asx:08x}, Button(ghost)=#{tl_btn:08x}");

    let mut app_td = start_cfg(toast_js, Os::MacOs, Idiom::Desktop, true, (800., 400.), false)?;
    app_td.wait_for("Undo")?;
    let td_bg = app_td.screen().view_style("id:t-asx")?.and_then(|s| s.background_color).unwrap_or(0);
    let td_asx = app_td.screen().span_style("text:AsxBody")?.color.0;
    let td_btn = app_td.screen().span_style("text:Undo")?.color.0;
    println!("Toast JS (dark):  bg=#{td_bg:08x}, Astryx.Text=#{td_asx:08x}, Button(ghost)=#{td_btn:08x}");

    // Part C: Toast ForegroundOverride breaks Rust-constructed nested Card (white on white)
    use nsh_core::prelude::*;
    #[component]
    fn ToastCardScene() -> impl IntoElement {
        view().w(px(600.)).p(px(20.)).child(
            astryx_nsh::toast()
                .kind(astryx_nsh::ToastType::Info)
                .body(astryx_nsh::NodeContent::from("Saved"))
                .is_auto_hide(false)
                .auto_hide_duration(5000u32)
                .gesture_direction(1)
                .end_content(Some(astryx_nsh::NodeContent::new(|| {
                    astryx_nsh::card()
                        .test_id("rust-card-in-toast")
                        .children(Some(astryx_nsh::NodeContent::new(|| {
                            astryx_nsh::text("Nested Card")
                        })))
                }))),
        )
    }
    let mut cfg_rc = EngineConfig::new(windowed_root::<ToastCardScene>());
    cfg_rc.environment.os = Os::MacOs;
    cfg_rc.environment.idiom = Idiom::Desktop;
    cfg_rc.environment.color_scheme = ColorScheme::Light;
    let mut app_rc = Headless::start(cfg_rc).map_err(|e| e.to_string())?;
    app_rc.wait_for("Nested Card")?;
    let rc_bg = app_rc.screen().view_style("id:rust-card-in-toast")?.and_then(|s| s.background_color).unwrap_or(0);
    let rc_fg = app_rc.screen().span_style("text:Nested Card")?.color.0;
    println!("Rust Card inside Info Toast (light): bg=#{rc_bg:08x}, fg=#{rc_fg:08x}");

    assert!(
        nav_results.iter().all(|(_, bg, fg)| (lum(*bg) - lum(*fg)).abs() > 0.4)
            && tl_bg != tl_asx
            && td_bg != td_asx
            && rc_bg != rc_fg,
        "ForegroundOverride failed on NavIcon+AstryxText, Toast+JS children, and broke Toast+Rust Card (#{rc_fg:08x} on #{rc_bg:08x})!"
    );
    Ok(())
}

// ===========================================================================
// Findings 17-18: Carousel viewport jump & Labeled Spinner full-width stretch
// ===========================================================================

#[test]
fn f19_carousel_viewport_shifts_and_shrinks_on_scroll() -> Result<(), String> {
    let source = r#"
import {mount, View, Text} from 'nsh';
import {Carousel} from 'astryx-nsh/native';
mount(() => View({style: {width: 300, padding: 10}, children: [
  Carousel({
    label: 'Cards',
    children: [1,2,3,4,5].map(i =>
      View({style: {width: 120, height: 60}, children: [Text({children: `Card ${i}`})]})
    )
  })
]}));
"#;
    let mut app = start_cfg(source, Os::MacOs, Idiom::Desktop, false, (300., 200.), false)?;
    app.wait_for("role:button[Next items]")?;
    let before = app.screen().layout("role:group[Cards]")?.unwrap().bounds;
    app.press("role:button[Next items]")?;
    app.wait_for("role:button[Previous items]")?;
    let after = app.screen().layout("role:group[Cards]")?.unwrap().bounds;
    println!("Carousel viewport before Next: {before:?}, after Next: {after:?}");
    assert!(
        (before.origin.x.0 - after.origin.x.0).abs() < 1.0
            && (before.size.width.0 - after.size.width.0).abs() < 1.0,
        "Carousel viewport shifted/shrank when Previous button mounted: before={before:?}, after={after:?}"
    );
    Ok(())
}

#[test]
fn f20_spinner_labeled_stretches_full_width() -> Result<(), String> {
    let source = r#"
import {mount, View} from 'nsh';
import {Spinner} from 'astryx-nsh/native';
mount(() => View({style: {width: 600, padding: 20}, children: [
  Spinner({testID: 'labeled-spinner', label: 'Loading'})
]}));
"#;
    let mut app = start_cfg(source, Os::MacOs, Idiom::Desktop, false, (600., 200.), false)?;
    app.wait_for("Loading")?;
    let sp = app.screen().layout("id:labeled-spinner")?.unwrap().bounds;
    let ring = app.screen().layout("role:progressbar")?.unwrap().bounds;
    println!("Labeled Spinner inside 600pt column: outer={sp:?}, ring={ring:?}");
    assert!(
        sp.size.width.0 < 150.0,
        "Labeled Spinner stretched to full container width ({:.1}pt) after removing self_start(), pushing ring to x={:.1}pt!",
        sp.size.width.0,
        ring.origin.x.0
    );
    Ok(())
}


#[test]
fn f21_dropdown_menu_submenu_close_during_drag_preserves_drag_release() -> Result<(), String> {
    let source = r#"
import {mount, View, Text, signal} from 'nsh';
import {DropdownMenu, DropdownMenuItem, DropdownMenuSubMenu} from 'astryx-nsh/native';
mount(() => {
  const picked = signal('None');
  const open = signal(false);
  return View({style: {width: 800, height: 600, padding: 24}, children: [
    DropdownMenu({
      button: {label: 'Project actions'},
      get isMenuOpen() { return open(); },
      onOpenChange: next => open.set(next),
      children: [
        DropdownMenuItem({label: 'Rename', onClick: () => picked.set('Rename')}),
        DropdownMenuSubMenu({
          label: 'Share',
          delay: 40,
          hideDelay: 40,
          children: [
            DropdownMenuItem({label: 'Copy link', onClick: () => picked.set('Copy link')})
          ]
        }),
        DropdownMenuItem({label: 'Archive', onClick: () => picked.set('Archive')})
      ]
    }),
    Text({get children() { return `Picked=${picked()} Open=${open()}`; }})
  ]});
});
"#;
    let mut app = start_cfg(source, Os::MacOs, Idiom::Desktop, false, (800., 600.), true)?;
    app.wait_for("Project actions")?;
    app.drag_and_hold("Project actions", point(px(0.), px(75.)), DragOptions::default())?;
    app.wait_for("Share")?;
    app.hover("role:menuitem[Share]")?;
    app.wait_for("Copy link")?;
    app.hover("role:menuitem[Archive]")?;
    app.wait_for_gone("Copy link", Duration::from_secs(1))?;

    let archive_id = app.screen().id("role:menuitem[Archive]")?;
    app.engine().control().dispatch_event(
        archive_id,
        EventKind::MouseUp,
        EventPayload::Mouse(MouseEvent::released(
            point(px(10.), px(10.)),
            point(px(50.), px(140.)),
            Default::default(),
            MouseButton::Left,
        )),
    );
    app.drop_held()?;
    app.wait(Duration::from_millis(50))?;
    assert!(
        app.screen().shows("Picked=Archive Open=false"),
        "Closing child DropdownMenuSubMenu during pointer drag must preserve root pointer_drag_open"
    );
    Ok(())
}

#[test]
fn f22_top_nav_menu_hover_open_not_closed_by_trigger_click() -> Result<(), String> {
    let source = r#"
import {mount, View} from 'nsh';
import {TopNav, TopNavMenu} from 'astryx-nsh/native';
mount(() => View({style: {width: 800, height: 400, padding: 20}, children: [
  TopNav({children: [
    TopNavMenu({
      label: 'Resources',
      delay: 40,
      hideDelay: 120,
      items: [
        {title: 'Documentation', description: 'Guides'},
        {title: 'Changelog', description: 'Updates'}
      ]
    })
  ]})
]}));
"#;
    let mut app = start_cfg(source, Os::MacOs, Idiom::Desktop, false, (800., 400.), false)?;
    app.wait_for("Resources")?;
    app.hover("role:button[Resources]")?;
    app.wait_for("Documentation")?;
    app.press("role:button[Resources]")?;
    app.wait(Duration::from_millis(50))?;
    assert!(
        app.screen().shows("Documentation"),
        "Clicking TopNavMenu trigger immediately after hover-open must keep the menu open"
    );
    // A second click should close it
    app.press("role:button[Resources]")?;
    app.wait_for_gone("Documentation", Duration::from_secs(1))?;
    Ok(())
}

// ===========================================================================
// Incremental Interrogate Regression Tests (Attack the Premise + 4 fixes)
fn start_inc(
    source: &str,
    os: Os,
    idiom: Idiom,
    dark: bool,
    size: (f32, f32),
) -> Result<Headless, String> {
    start_cfg(source, os, idiom, dark, size, false)
}

// ===========================================================================

fn ancestor_bg(app: &Headless, text_selector: &str) -> Result<Option<u32>, String> {
    let nodes = app.screen().layout_nodes();
    let id = app.screen().id(text_selector)?;
    let mut cur = nodes.iter().find(|n| n.id == id).map(|n| n.parent);
    while let Some(pid) = cur {
        if let Some(bg) = app
            .screen()
            .view_style(&format!("view:{pid}"))
            .ok()
            .flatten()
            .and_then(|s| s.background_color)
        {
            return Ok(Some(bg));
        }
        cur = nodes
            .iter()
            .find(|n| n.id == pid)
            .map(|n| n.parent)
            .filter(|&next| next != pid);
    }
    Ok(None)
}

// ===========================================================================
// Finding 1: TopNavMenu / TopNavMegaMenu click-promoted & click-opened menus
//            still auto-close on mouse leave
// ===========================================================================

#[test]
fn repro_01_top_nav_click_promoted_auto_closes_on_mouse_leave() -> Result<(), String> {
    let source = r#"
import {mount, View, Text, signal} from 'nsh';
import {TopNav, TopNavMenu, TopNavMegaMenu, TopNavMegaMenuItem} from 'astryx-nsh/native';
mount(() => {
  const mEvents = signal('');
  const mmEvents = signal('');
  return View({style: {width: 800, height: 400, padding: 20}, children: [
    TopNav({children: [
      TopNavMenu({
        label: 'Resources',
        delay: 40,
        hideDelay: 80,
        onOpenChange: next => mEvents.set(mEvents() + (next ? 'O' : 'C')),
        items: [{title: 'Documentation', description: 'Guides'}]
      }),
      TopNavMegaMenu({
        label: 'Products',
        delay: 40,
        hideDelay: 80,
        onOpenChange: next => mmEvents.set(mmEvents() + (next ? 'O' : 'C')),
        items: TopNavMegaMenuItem({title: 'Core UI', description: 'Components'})
      })
    ]}),
    View({testID: 'outside-area', style: {width: 200, height: 100, marginTop: 150}, children: [
      Text({get children() { return `Menu=${mEvents()} Mega=${mmEvents()}`; }})
    ]})
  ]});
});
"#;
    let mut app = start_inc(source, Os::MacOs, Idiom::Desktop, false, (800., 400.))?;
    app.wait_for("Resources")?;

    // (a) TopNavMenu: hover-open -> click trigger (promote to click-open) -> move cursor away
    app.hover("role:button[Resources]")?;
    app.wait_for("Documentation")?;
    app.press("role:button[Resources]")?;
    app.wait(Duration::from_millis(20))?;
    let m_promoted = app.screen().shows("Documentation");
    app.hover("id:outside-area")?;
    app.wait(Duration::from_millis(200))?;
    let m_after_trigger_leave = app.screen().shows("Documentation");
    app.press_key("escape")?;
    app.wait_for_gone("Documentation", Duration::from_secs(1))?;

    // (b) TopNavMenu: hover-open -> click trigger (promote) -> hover panel -> leave panel
    app.hover("role:button[Resources]")?;
    app.wait_for("Documentation")?;
    app.press("role:button[Resources]")?;
    app.hover("role:menuitem[Documentation]")?;
    app.hover("id:outside-area")?;
    app.wait(Duration::from_millis(200))?;
    let m_after_panel_leave = app.screen().shows("Documentation");

    // (c) TopNavMegaMenu: hover-open -> click trigger (promote) -> move cursor away
    app.hover("role:button[Products]")?;
    app.wait_for("Core UI")?;
    app.press("role:button[Products]")?;
    app.wait(Duration::from_millis(20))?;
    let mm_promoted = app.screen().shows("Core UI");
    app.hover("id:outside-area")?;
    app.wait(Duration::from_millis(200))?;
    let mm_after_trigger_leave = app.screen().shows("Core UI");

    println!(
        "TopNavMenu: promoted={m_promoted}, open_after_trigger_leave={m_after_trigger_leave}, open_after_panel_leave={m_after_panel_leave}"
    );
    println!(
        "TopNavMegaMenu: promoted={mm_promoted}, open_after_trigger_leave={mm_after_trigger_leave}"
    );
    assert!(
        m_promoted && m_after_trigger_leave && m_after_panel_leave && mm_promoted && mm_after_trigger_leave,
        "Click-promoted TopNavMenu/TopNavMegaMenu auto-closed after mouse leave!"
    );
    Ok(())
}

// ===========================================================================
// Finding 2: Toast top-level ForegroundOverride leaks zero-contrast text into
//            Button tooltip, Tooltip, Popover, DropdownMenu, and Drawer
// ===========================================================================

#[test]
fn repro_02_toast_foreground_override_leaks_into_overlays_and_tooltips() -> Result<(), String> {
    let tip_src = r#"
import {mount, View} from 'nsh';
import {Toast, Button} from 'astryx-nsh/native';
mount(() => View({style: {width: 600, height: 300, padding: 60}, children: [
  Toast({
    type: 'info',
    body: 'Changes saved',
    endContent: Button({label: 'Undo', variant: 'ghost', tooltip: 'Undo change'})
  })
]}));
"#;
    let pop_src = r#"
import {mount, View} from 'nsh';
import {Toast, Button, Popover, Text as AstryxText} from 'astryx-nsh/native';
mount(() => View({style: {width: 600, height: 300, padding: 40}, children: [
  Toast({
    type: 'info',
    body: 'Saved',
    endContent: Popover({
      isOpen: true,
      content: AstryxText({children: 'PopoverDetails'}),
      children: Button({label: 'Info', variant: 'ghost'})
    })
  })
]}));
"#;
    let menu_src = r#"
import {mount, View} from 'nsh';
import {Toast, DropdownMenu, DropdownMenuItem} from 'astryx-nsh/native';
mount(() => View({style: {width: 600, height: 300, padding: 40}, children: [
  Toast({
    type: 'info',
    body: 'Saved',
    endContent: DropdownMenu({
      button: {label: 'More', variant: 'ghost'},
      isMenuOpen: true,
      children: [DropdownMenuItem({label: 'Inspect item'})]
    })
  })
]}));
"#;
    let drawer_src = r#"
import {mount, View} from 'nsh';
import {Toast, Drawer, Text as AstryxText} from 'astryx-nsh/native';
mount(() => View({style: {width: 600, height: 300, padding: 40}, children: [
  Toast({
    type: 'info',
    body: 'Saved',
    endContent: Drawer({
      isOpen: true,
      title: 'Details',
      children: AstryxText({children: 'DrawerBody'})
    })
  })
]}));
"#;
    let mut failures = Vec::new();
    for dark in [false, true] {
        let mode = if dark { "dark" } else { "light" };

        let mut app_tip = start_inc(tip_src, Os::MacOs, Idiom::Desktop, dark, (600., 300.))?;
        app_tip.wait_for("Undo")?;
        app_tip.hover("role:button[Undo]")?;
        app_tip.wait_for("Undo change")?;
        let tip_fg = app_tip.screen().span_style("text:Undo change")?.color.0;
        let tip_bg = ancestor_bg(&app_tip, "text:Undo change")?.unwrap_or(0);
        println!("Toast + Button(tooltip) ({mode}): bg=#{tip_bg:08x}, fg=#{tip_fg:08x}");
        if tip_bg == tip_fg {
            failures.push(format!("Button(tooltip) {mode}: #{tip_fg:08x} on #{tip_bg:08x}"));
        }

        let mut app_pop = start_inc(pop_src, Os::MacOs, Idiom::Desktop, dark, (600., 300.))?;
        app_pop.wait_for("PopoverDetails")?;
        let pop_fg = app_pop.screen().span_style("text:PopoverDetails")?.color.0;
        let pop_bg = app_pop.screen().view_style("role:dialog")?.and_then(|s| s.background_color).unwrap_or(0);
        println!("Toast + Popover ({mode}): bg=#{pop_bg:08x}, fg=#{pop_fg:08x}");
        if pop_bg == pop_fg {
            failures.push(format!("Popover {mode}: #{pop_fg:08x} on #{pop_bg:08x}"));
        }

        let mut app_menu = start_inc(menu_src, Os::MacOs, Idiom::Desktop, dark, (600., 300.))?;
        app_menu.wait_for("Inspect item")?;
        let menu_fg = app_menu.screen().span_style("text:Inspect item")?.color.0;
        let menu_bg = app_menu.screen().view_style("role:group[More]")?.and_then(|s| s.background_color).unwrap_or(0);
        println!("Toast + DropdownMenu ({mode}): bg=#{menu_bg:08x}, fg=#{menu_fg:08x}");
        if menu_bg == menu_fg {
            failures.push(format!("DropdownMenu {mode}: #{menu_fg:08x} on #{menu_bg:08x}"));
        }

        let mut app_dr = start_inc(drawer_src, Os::MacOs, Idiom::Desktop, dark, (600., 300.))?;
        app_dr.wait_for("DrawerBody")?;
        let dr_fg = app_dr.screen().span_style("text:DrawerBody")?.color.0;
        let dr_bg = ancestor_bg(&app_dr, "text:DrawerBody")?.unwrap_or(0);
        println!("Toast + Drawer ({mode}): bg=#{dr_bg:08x}, fg=#{dr_fg:08x}");
        if dr_bg == dr_fg {
            failures.push(format!("Drawer {mode}: #{dr_fg:08x} on #{dr_bg:08x}"));
        }
    }
    assert!(
        failures.is_empty(),
        "Zero-contrast text on surface inside Toast: {failures:?}"
    );
    Ok(())
}

// ===========================================================================
// Finding 3: InputGroup flex_shrink_0() on explicit-width fields overflows
//            sibling Buttons outside the InputGroup and 390px viewport
// ===========================================================================

#[test]
fn repro_03_input_group_explicit_width_overflows_sibling_button() -> Result<(), String> {
    let source = r#"
import {mount, View} from 'nsh';
import {InputGroup, TextInput, Button} from 'astryx-nsh/native';
mount(() => View({style: {width: 390, padding: 16, gap: 16}, children: [
  InputGroup({
    testID: 'ig-fixed',
    label: 'Endpoint',
    children: [
      TextInput({testID: 'fixed-input', label: 'URL', isLabelHidden: true, value: 'https://api.example.com', width: 320}),
      Button({testID: 'fixed-btn', label: 'Save', variant: 'primary'})
    ]
  }),
  InputGroup({
    testID: 'ig-pct',
    label: 'Search',
    children: [
      TextInput({testID: 'pct-input', label: 'Query', isLabelHidden: true, value: 'hello', width: '100%'}),
      Button({testID: 'pct-btn', label: 'Search', variant: 'primary'})
    ]
  })
]}));
"#;
    let mut app = start_inc(source, Os::MacOs, Idiom::Desktop, false, (390., 300.))?;
    app.wait_for("id:pct-btn")?;

    let igf = app.screen().layout("id:ig-fixed")?.unwrap().bounds;
    let fi = app.screen().layout("id:fixed-input")?.unwrap().bounds;
    let fb = app.screen().layout("id:fixed-btn")?.unwrap().bounds;
    let ov_fixed = (fb.origin.x.0 + fb.size.width.0) - (igf.origin.x.0 + igf.size.width.0);

    let igp = app.screen().layout("id:ig-pct")?.unwrap().bounds;
    let pi = app.screen().layout("id:pct-input")?.unwrap().bounds;
    let pb = app.screen().layout("id:pct-btn")?.unwrap().bounds;
    let ov_pct = (pb.origin.x.0 + pb.size.width.0) - (igp.origin.x.0 + igp.size.width.0);

    println!(
        "390px InputGroup(width=320 + Button): ig_right={}pt, input_w={}pt, btn_right={}pt (overflow={ov_fixed:.1}pt)",
        igf.origin.x.0 + igf.size.width.0, fi.size.width.0, fb.origin.x.0 + fb.size.width.0
    );
    println!(
        "390px InputGroup(width='100%' + Button): ig_right={}pt, input_w={}pt, btn_right={}pt (overflow={ov_pct:.1}pt)",
        igp.origin.x.0 + igp.size.width.0, pi.size.width.0, pb.origin.x.0 + pb.size.width.0
    );
    assert!(
        ov_fixed <= 1.0 && ov_pct <= 1.0,
        "Sibling Button overflowed InputGroup: fixed={ov_fixed:.1}pt, pct={ov_pct:.1}pt"
    );
    Ok(())
}

// ===========================================================================
// Finding 4: Labeled Spinner .self_start() breaks alignItems='center' in both
//            column and row layouts (including docs/examples/spinner/App.tsx)
// ===========================================================================

#[test]
fn repro_04_spinner_alignment_in_items_center_containers() -> Result<(), String> {
    let source = r#"
import {mount, View} from 'nsh';
import {Spinner} from 'astryx-nsh/native';
mount(() => View({style: {width: 400, padding: 20, gap: 20}, children: [
  View({
    testID: 'col-center',
    style: {width: 360, alignItems: 'center'},
    children: [
      Spinner({testID: 'col-unlabeled', size: 'md'}),
      Spinner({testID: 'col-labeled', label: 'Loading', style: {alignSelf: 'center'}})
    ]
  }),
  View({
    testID: 'row-center',
    style: {flexDirection: 'row', alignItems: 'center', height: 80},
    children: [
      Spinner({testID: 'row-unlabeled', size: 'sm'}),
      Spinner({testID: 'row-labeled', label: 'Syncing', style: {alignSelf: 'center'}})
    ]
  })
]}));
"#;
    let mut app = start_inc(source, Os::MacOs, Idiom::Desktop, false, (400., 300.))?;
    app.wait_for("Syncing")?;
    let cc = app.screen().layout("id:col-center")?.unwrap().bounds;
    let cu = app.screen().layout("id:col-unlabeled")?.unwrap().bounds;
    let cl = app.screen().layout("id:col-labeled")?.unwrap().bounds;
    let rc = app.screen().layout("id:row-center")?.unwrap().bounds;
    let ru = app.screen().layout("id:row-unlabeled")?.unwrap().bounds;
    let rl = app.screen().layout("id:row-labeled")?.unwrap().bounds;

    let col_cx = cc.origin.x.0 + cc.size.width.0 / 2.0;
    let cu_cx = cu.origin.x.0 + cu.size.width.0 / 2.0;
    let cl_cx = cl.origin.x.0 + cl.size.width.0 / 2.0;
    let row_cy = rc.origin.y.0 + rc.size.height.0 / 2.0;
    let ru_cy = ru.origin.y.0 + ru.size.height.0 / 2.0;
    let rl_cy = rl.origin.y.0 + rl.size.height.0 / 2.0;

    println!("Column(items-center, w=360): box_cx={col_cx:.1}pt, unlabeled_cx={cu_cx:.1}pt, labeled_cx={cl_cx:.1}pt");
    println!("Row(items-center, h=80): box_cy={row_cy:.1}pt, unlabeled_cy={ru_cy:.1}pt, labeled_cy={rl_cy:.1}pt");
    assert!(
        (cu_cx - col_cx).abs() < 2.0
            && (ru_cy - row_cy).abs() < 2.0
            && (cl_cx - col_cx).abs() < 2.0
            && (rl_cy - row_cy).abs() < 2.0,
        "Spinner failed to center in items-center containers: col_u={cu_cx:.1}, col_l={cl_cx:.1} vs {col_cx:.1}; row_u={ru_cy:.1}, row_l={rl_cy:.1} vs {row_cy:.1}"
    );
    Ok(())
}

// ===========================================================================
// Finding 5: Carousel 76pt fixed button slots trap overflow recovery on item
//            removal/widening and collapse viewports <= 76pt to 0pt width
// ===========================================================================

#[test]
fn repro_05_carousel_fixed_slots_hysteresis_and_narrow_collapse() -> Result<(), String> {
    // Part A: 360pt Carousel shrinks from 4 items (424pt) to 3 items (316pt <= 360pt)
    let src_remove = r#"
import {mount, View, Text, signal} from 'nsh';
import {Carousel, Button} from 'astryx-nsh/native';
mount(() => {
  const count = signal(4);
  return View({style: {width: 450, padding: 10, gap: 10}, children: [
    Button({label: 'Remove item', onClick: () => count.set(3)}),
    View({style: {width: 360}, children: [
      Carousel({
        label: 'Cards',
        gap: 2,
        get children() {
          return Array.from({length: count()}, (_, i) =>
            View({style: {width: 100, height: 40}, children: [Text({children: `Item ${i + 1}`})]})
          );
        }
      })
    ]})
  ]});
});
"#;
    let mut app_r = start_inc(src_remove, Os::MacOs, Idiom::Desktop, false, (450., 250.))?;
    app_r.wait_for("Item 1")?;
    app_r.wait(Duration::from_millis(50))?;
    let before_next = app_r.screen().id("role:button[Next items]").is_ok();
    let before_vw = app_r.screen().layout("role:group[Cards]")?.unwrap().bounds.size.width.0;

    app_r.press("role:button[Remove item]")?;
    app_r.wait(Duration::from_millis(80))?;
    let after_next = app_r.screen().id("role:button[Next items]").is_ok();
    let after_vw = app_r.screen().layout("role:group[Cards]")?.unwrap().bounds.size.width.0;

    // Control: 3 items directly in 360pt Carousel
    let src_ctrl = r#"
import {mount, View, Text} from 'nsh';
import {Carousel} from 'astryx-nsh/native';
mount(() => View({style: {width: 360}, children: [
  Carousel({
    label: 'Cards',
    gap: 2,
    children: [1,2,3].map(i =>
      View({style: {width: 100, height: 40}, children: [Text({children: `Item ${i}`})]})
    )
  })
]}));
"#;
    let mut app_c = start_inc(src_ctrl, Os::MacOs, Idiom::Desktop, false, (450., 250.))?;
    app_c.wait_for("Item 1")?;
    app_c.wait(Duration::from_millis(50))?;
    let ctrl_next = app_c.screen().id("role:button[Next items]").is_ok();
    let ctrl_vw = app_c.screen().layout("role:group[Cards]")?.unwrap().bounds.size.width.0;

    // Part B: Narrow 70pt container -> 76pt slots collapse viewport to 0pt & overflow host
    let src_narrow = r#"
import {mount, View, Text} from 'nsh';
import {Carousel} from 'astryx-nsh/native';
mount(() => View({testID: 'host', style: {width: 70, height: 100}, children: [
  Carousel({
    label: 'Narrow',
    children: [1,2,3].map(i =>
      View({style: {width: 60, height: 40}, children: [Text({children: `C${i}`})]})
    )
  })
]}));
"#;
    let mut app_n = start_inc(src_narrow, Os::MacOs, Idiom::Desktop, false, (200., 200.))?;
    app_n.wait_for("C1")?;
    app_n.wait(Duration::from_millis(50))?;
    let narrow_vw = app_n.screen().layout("role:group[Narrow]")?.map(|n| n.bounds.size.width.0);
    let narrow_next_right = app_n.screen().layout("role:button[Next items]")?.map(|n| n.bounds.origin.x.0 + n.bounds.size.width.0);

    println!(
        "360pt Carousel (3 items = 316pt): control(mounted=3) next_btn={ctrl_next} vw={ctrl_vw}pt | \
         4->3 items: before next_btn={before_next} vw={before_vw}pt -> after next_btn={after_next} vw={after_vw}pt"
    );
    println!(
        "70pt Carousel: scroll_viewport_w={narrow_vw:?}, next_btn_right={narrow_next_right:?} (host_w=70pt)"
    );
    assert!(
        !after_next && (after_vw - 360.0).abs() < 1.0 && narrow_vw.unwrap_or(0.0) > 0.0,
        "Carousel trapped in overflow (next_btn={after_next}, vw={after_vw}pt) and collapsed narrow viewport ({narrow_vw:?})!"
    );
    Ok(())
}

// ===========================================================================
// Finding 6: Uncontrolled Overlay (showOn='hover') with position='bottom'
//            stretches host height to hidden overlay's height
// ===========================================================================

#[test]
fn repro_06_uncontrolled_hover_overlay_stretches_when_hidden() -> Result<(), String> {
    let source = r#"
import {mount, View, Text} from 'nsh';
import {Overlay} from 'astryx-nsh/native';
mount(() => View({style: {width: 400, padding: 20, gap: 16}, children: [
  Overlay({
    testID: 'hover-overlay',
    position: 'bottom',
    showOn: 'hover',
    content: View({style: {height: 140}, children: [Text({children: 'Hover caption'})]}),
    children: View({style: {height: 40}, children: [Text({children: 'Target'})]})
  }),
  View({testID: 'outside', style: {height: 40}, children: [Text({children: 'Outside'})]})
]}));
"#;
    let mut app = start_inc(source, Os::MacOs, Idiom::Desktop, false, (400., 400.))?;
    app.wait_for("Target")?;
    app.wait(Duration::from_millis(50))?;
    let h_initial = app.screen().layout("id:hover-overlay")?.unwrap().bounds.size.height.0;
    app.hover("id:hover-overlay")?;
    app.wait(Duration::from_millis(50))?;
    let h_hovered = app.screen().layout("id:hover-overlay")?.unwrap().bounds.size.height.0;
    app.hover("id:outside")?;
    app.wait(Duration::from_millis(50))?;
    let h_after_leave = app.screen().layout("id:hover-overlay")?.unwrap().bounds.size.height.0;

    println!(
        "Uncontrolled Overlay(showOn='hover', position='bottom', child=40pt, content=140pt): \
         initial_hidden={h_initial}pt, hovered={h_hovered}pt, after_leave_hidden={h_after_leave}pt"
    );
    assert!(
        h_initial <= 50.0 && h_after_leave <= 50.0,
        "Hidden hover Overlay stretched host to {h_initial}pt initially and {h_after_leave}pt after leave!"
    );
    Ok(())
}

// ===========================================================================
// Finding 7: DateRangeInput stacked mobile preset chip overflows 262pt popover
//            when preset label exceeds popover width
// ===========================================================================

#[test]
fn repro_07_date_range_input_mobile_stacked_preset_overflows_popover() -> Result<(), String> {
    let source = r#"
import {mount, View} from 'nsh';
import {DateRangeInput} from 'astryx-nsh/native';
mount(() => View({style: {width: 390, height: 700, padding: 12}, children: [
  DateRangeInput({
    label: 'Period',
    value: {start: '2026-07-01', end: '2026-07-07'},
    presets: [
      {label: 'Quarterly reporting window (90 days)', start: '2026-07-01', end: '2026-09-30'}
    ]
  })
]}));
"#;
    let mut app = start_inc(source, Os::Ios, Idiom::Phone, false, (390., 700.))?;
    app.wait_for("Period")?;
    app.press("role:button[Period]")?;
    app.wait_for("July 2026")?;
    let dlg = app.screen().layout("role:dialog")?.unwrap().bounds;
    let preset = app
        .screen()
        .layout("role:button[Quarterly reporting window (90 days)]")?
        .unwrap()
        .bounds;
    let overflow = (preset.origin.x.0 + preset.size.width.0) - (dlg.origin.x.0 + dlg.size.width.0);
    println!(
        "390px DateRangeInput stacked preset: dlg_w={}pt (right={}pt), preset_w={}pt (right={}pt, overflow={overflow:.1}pt)",
        dlg.size.width.0,
        dlg.origin.x.0 + dlg.size.width.0,
        preset.size.width.0,
        preset.origin.x.0 + preset.size.width.0
    );
    assert!(
        overflow <= 0.5,
        "Stacked mobile preset chip overflowed 262pt Popover by {overflow:.1}pt!"
    );
    Ok(())
}

// ===========================================================================
// Incremental Interrogate (44d16c0..504eaca) Regression Suite (5 tests)
// ===========================================================================

fn lum_504(rgba: u32) -> f32 {
    let r = ((rgba >> 24) & 0xff) as f32 / 255.0;
    let g = ((rgba >> 16) & 0xff) as f32 / 255.0;
    let b = ((rgba >> 8) & 0xff) as f32 / 255.0;
    0.2126 * r + 0.7152 * g + 0.0722 * b
}

#[test]
fn repro_08_rust_toast_and_nav_icon_zero_contrast() -> Result<(), String> {
    use nsh_core::prelude::*;

    #[component]
    fn Scene() -> impl IntoElement {
        view()
            .w(px(600.))
            .p(px(20.))
            .gap(px(12.))
            .child(
                astryx_nsh::toast()
                    .test_id("rust-info-toast")
                    .kind(astryx_nsh::ToastType::Info)
                    .body(astryx_nsh::NodeContent::new(|| astryx_nsh::text("RustInfoBody")))
                    .is_auto_hide(false)
                    .auto_hide_duration(5000u32)
                    .gesture_direction(1)
                    .end_content(Some(astryx_nsh::NodeContent::new(|| {
                        astryx_nsh::button("RustGhostUndo")
                            .variant(astryx_nsh::ButtonVariant::Ghost)
                    }))),
            )
            .child(
                astryx_nsh::toast()
                    .test_id("rust-err-toast")
                    .kind(astryx_nsh::ToastType::Error)
                    .body(astryx_nsh::NodeContent::new(|| astryx_nsh::text("RustErrBody")))
                    .is_auto_hide(false)
                    .auto_hide_duration(5000u32)
                    .gesture_direction(1)
                    .end_content(Some(astryx_nsh::NodeContent::new(|| {
                        astryx_nsh::button("RustErrRetry")
                            .variant(astryx_nsh::ButtonVariant::Ghost)
                    }))),
            )
            .child(
                astryx_nsh::nav_icon(astryx_nsh::NodeContent::new(|| {
                    astryx_nsh::text("NavGlyph")
                }))
                .test_id("rust-nav"),
            )
    }

    let mut failures = Vec::new();
    for dark in [false, true] {
        let mode = if dark { "dark" } else { "light" };
        let mut cfg = EngineConfig::new(windowed_root::<Scene>());
        cfg.environment.os = Os::MacOs;
        cfg.environment.idiom = Idiom::Desktop;
        cfg.environment.color_scheme = if dark {
            ColorScheme::Dark
        } else {
            ColorScheme::Light
        };
        let mut app = Headless::start(cfg).map_err(|e| e.to_string())?;
        app.wait_for("NavGlyph")?;
        app.wait(Duration::from_millis(60))?;

        let ti_bg = app
            .screen()
            .view_style("id:rust-info-toast")?
            .and_then(|s| s.background_color)
            .unwrap_or(0);
        let ti_body = app.screen().span_style("text:RustInfoBody")?.color.0;
        let ti_btn = app.screen().span_style("text:RustGhostUndo")?.color.0;

        let te_bg = app
            .screen()
            .view_style("id:rust-err-toast")?
            .and_then(|s| s.background_color)
            .unwrap_or(0);
        let te_body = app.screen().span_style("text:RustErrBody")?.color.0;
        let te_btn = app.screen().span_style("text:RustErrRetry")?.color.0;
        let expected_err_fg = if dark { 0x111111ff } else { 0xffffffff };

        let nav_bg = app
            .screen()
            .view_style("id:rust-nav")?
            .and_then(|s| s.background_color)
            .unwrap_or(0);
        let nav_fg = app.screen().span_style("text:NavGlyph")?.color.0;
        let nav_diff = (lum_504(nav_bg) - lum_504(nav_fg)).abs();

        if ti_body == ti_bg || ti_btn == ti_bg {
            failures.push(format!(
                "Rust InfoToast {mode}: body=#{ti_body:08x}, ghostBtn=#{ti_btn:08x} on bg=#{ti_bg:08x}"
            ));
        }
        if te_body == te_bg || te_btn == te_bg || te_body != expected_err_fg || te_btn != expected_err_fg {
            failures.push(format!(
                "Rust ErrToast {mode}: body=#{te_body:08x}, ghostBtn=#{te_btn:08x} on bg=#{te_bg:08x} (expected #{expected_err_fg:08x})"
            ));
        }
        if nav_diff < 0.4 {
            failures.push(format!(
                "Rust NavIcon {mode}: fg=#{nav_fg:08x} on bg=#{nav_bg:08x} (lum_diff={nav_diff:.3})"
            ));
        }
    }
    assert!(
        failures.is_empty(),
        "Rust Toast/NavIcon foreground regressions: {failures:?}"
    );
    Ok(())
}

#[test]
fn repro_09_js_toast_and_nav_icon_non_direct_children_zero_contrast() -> Result<(), String> {
    let src = r#"
import {mount, View} from 'nsh';
import {Toast, Text, Button, Popover, DropdownMenu, DropdownMenuItem, NavIcon, IconButton} from 'astryx-nsh/native';
mount(() => View({style: {width: 800, height: 700, padding: 20, gap: 12}, children: [
  Toast({
    testID: 't-wrap',
    type: 'info',
    body: View({children: [Text({children: 'WrappedBody'})]}),
    endContent: View({style: {flexDirection: 'row', gap: 4}, children: [
      Button({label: 'WrappedUndo', variant: 'ghost'}),
      Button({label: 'WrappedSec', variant: 'secondary'})
    ]})
  }),
  Toast({
    testID: 't-pop',
    type: 'info',
    body: 'Saved',
    endContent: Popover({
      isOpen: false,
      content: Text({children: 'PopDetails'}),
      children: Button({label: 'PopTrigger', variant: 'ghost'})
    })
  }),
  Toast({
    testID: 't-dd',
    type: 'info',
    body: 'Saved',
    endContent: DropdownMenu({
      button: {label: 'MenuTrigger', variant: 'ghost'},
      children: [DropdownMenuItem({label: 'Item'})]
    })
  }),
  Toast({
    testID: 't-rc',
    type: 'info',
    body: 'Saved',
    renderContent: () => View({style: {flexDirection: 'row', gap: 8}, children: [
      Text({children: 'RenderContentBody'}),
      Button({label: 'RenderContentUndo', variant: 'ghost'})
    ]})
  }),
  Toast({
    testID: 't-btn-child',
    type: 'info',
    body: 'Saved',
    endContent: Button({label: 'CustomChild', variant: 'ghost', children: Text({children: 'BtnInnerText'})})
  }),
  Toast({
    testID: 't-ib',
    type: 'info',
    body: 'IconBtnToast',
    endContent: IconButton({label: 'InfoBtn', variant: 'ghost', icon: Text({children: 'IBGlyph'})})
  }),
  NavIcon({
    testID: 'nav-wrap',
    icon: View({children: [Text({children: 'NavWrapped'})]})
  })
]}));
"#;
    let mut failures = Vec::new();
    for dark in [false, true] {
        let mode = if dark { "dark" } else { "light" };
        let mut app = start_inc(src, Os::MacOs, Idiom::Desktop, dark, (800., 700.))?;
        app.wait_for("NavWrapped")?;
        app.wait(Duration::from_millis(80))?;
        let bg = app
            .screen()
            .view_style("id:t-wrap")?
            .and_then(|s| s.background_color)
            .unwrap_or(0);
        let nav_bg = app
            .screen()
            .view_style("id:nav-wrap")?
            .and_then(|s| s.background_color)
            .unwrap_or(0);
        for label in [
            "WrappedBody",
            "WrappedUndo",
            "WrappedSec",
            "PopTrigger",
            "MenuTrigger",
            "RenderContentBody",
            "RenderContentUndo",
            "BtnInnerText",
            "IBGlyph",
        ] {
            let fg = app.screen().span_style(&format!("text:{label}"))?.color.0;
            if fg == bg {
                failures.push(format!("Toast {mode} {label}: #{fg:08x} on #{bg:08x}"));
            }
        }
        let nav_fg = app.screen().span_style("text:NavWrapped")?.color.0;
        let nav_diff = (lum_504(nav_bg) - lum_504(nav_fg)).abs();
        if nav_diff < 0.4 {
            failures.push(format!(
                "NavIcon {mode} NavWrapped: #{nav_fg:08x} on #{nav_bg:08x} (lum_diff={nav_diff:.3})"
            ));
        }
    }
    assert!(
        failures.is_empty(),
        "Non-direct JS Toast/NavIcon children lost contrast: {failures:?}"
    );
    Ok(())
}

#[test]
fn repro_10_spinner_reactive_rich_label_crushed_on_growth() -> Result<(), String> {
    use nsh_core::prelude::*;

    let js_src = r#"
import {mount, View, Text, signal} from 'nsh';
import {Spinner, Button} from 'astryx-nsh/native';
mount(() => {
  const shortMsg = signal('1%');
  const cycleMsg = signal('Downloading...');
  return View({style: {width: 600, padding: 16, gap: 12}, children: [
    Button({label: 'GrowShort', onClick: () => shortMsg.set('Uploading 14 of 20 files...')}),
    Button({label: 'CycleDone', onClick: () => cycleMsg.set('Done')}),
    Button({label: 'CycleInstall', onClick: () => cycleMsg.set('Installing 14 of 20 updates...')}),
    Spinner({testID: 'sp-short', label: Text({get children() { return shortMsg(); }})}),
    Spinner({testID: 'sp-cycle', label: Text({get children() { return cycleMsg(); }})})
  ]});
});
"#;
    let mut app = start_inc(js_src, Os::MacOs, Idiom::Desktop, false, (600., 600.))?;
    app.wait_for("Downloading...")?;
    app.wait(Duration::from_millis(60))?;

    app.press("role:button[GrowShort]")?;
    app.wait_for("Uploading 14 of 20 files...")?;
    app.wait(Duration::from_millis(80))?;
    let s1 = app.screen().layout("id:sp-short")?.unwrap().bounds.size;

    app.press("role:button[CycleDone]")?;
    app.wait_for("Done")?;
    app.wait(Duration::from_millis(80))?;
    app.press("role:button[CycleInstall]")?;
    app.wait_for("Installing 14 of 20 updates...")?;
    app.wait(Duration::from_millis(80))?;
    let c2 = app.screen().layout("id:sp-cycle")?.unwrap().bounds.size;

    #[component]
    fn RustScene() -> impl IntoElement {
        let msg = signal(SharedString::from("1%"));
        view()
            .w(px(600.))
            .p(px(16.))
            .gap(px(12.))
            .child(astryx_nsh::button("GrowRust").on_click(move || {
                msg.set("Uploading 14 of 20 files...".into());
            }))
            .child(
                astryx_nsh::spinner()
                    .test_id("rust-sp")
                    .label(Some(astryx_nsh::NodeContent::new(move || {
                        astryx_nsh::text(move || msg.get())
                    }))),
            )
    }
    let mut cfg = EngineConfig::new(windowed_root::<RustScene>());
    cfg.environment.os = Os::MacOs;
    cfg.environment.idiom = Idiom::Desktop;
    let mut app_r = Headless::start(cfg).map_err(|e| e.to_string())?;
    app_r.wait_for("1%")?;
    app_r.wait(Duration::from_millis(60))?;
    app_r.press("role:button[GrowRust]")?;
    app_r.wait_for("Uploading 14 of 20 files...")?;
    app_r.wait(Duration::from_millis(80))?;
    let r1 = app_r.screen().layout("id:rust-sp")?.unwrap().bounds.size;

    assert!(
        s1.width.0 > 120.0 && c2.width.0 > 120.0 && r1.width.0 > 120.0,
        "Reactive rich Spinner label stayed crushed at previous width: js_short={s1:?}, js_cycle={c2:?}, rust={r1:?}"
    );
    Ok(())
}

#[test]
fn repro_11_spinner_labeled_frozen_narrow_after_container_widens() -> Result<(), String> {
    let src = r#"
import {mount, View, signal} from 'nsh';
import {Spinner, Button} from 'astryx-nsh/native';
mount(() => {
  const w = signal(100);
  return View({style: {width: 600, padding: 16, gap: 12}, children: [
    Button({label: 'Widen', onClick: () => w.set(500)}),
    View({get style() { return {width: w()}; }, children: [
      Spinner({testID: 'sp-narrow-to-wide', label: 'Loading project workspace...'})
    ]})
  ]});
});
"#;
    let mut app = start_inc(src, Os::MacOs, Idiom::Desktop, false, (600., 300.))?;
    app.wait_for("Loading project workspace...")?;
    app.wait(Duration::from_millis(80))?;

    app.press("role:button[Widen]")?;
    app.wait(Duration::from_millis(80))?;
    let after = app
        .screen()
        .layout("id:sp-narrow-to-wide")?
        .unwrap()
        .bounds
        .size;

    assert!(
        after.width.0 > 150.0 && after.height.0 <= 52.0,
        "Labeled Spinner remained frozen at narrow wrapped width {after:?} after container widened to 500pt!"
    );
    Ok(())
}

#[test]
fn repro_12_spinner_empty_or_falsy_label_stretches_full_width() -> Result<(), String> {
    let src = r#"
import {mount, View, signal} from 'nsh';
import {Spinner} from 'astryx-nsh/native';
mount(() => {
  const show = signal(false);
  return View({style: {width: 600, padding: 16, gap: 12}, children: [
    Spinner({testID: 'sp-falsy', accessibilityLabel: 'FalsyRing', get label() { return show() && 'Loading'; }}),
    Spinner({testID: 'sp-empty', accessibilityLabel: 'EmptyRing', label: ''})
  ]});
});
"#;
    let mut app = start_inc(src, Os::MacOs, Idiom::Desktop, false, (600., 300.))?;
    app.wait_for("id:sp-empty")?;
    app.wait(Duration::from_millis(80))?;

    let falsy = app.screen().layout("id:sp-falsy")?.unwrap().bounds;
    let empty = app.screen().layout("id:sp-empty")?.unwrap().bounds;
    assert!(
        falsy.size.width.0 < 50.0 && empty.size.width.0 < 50.0,
        "Spinner with falsy/empty label stretched to full width: falsy={falsy:?}, empty={empty:?}"
    );
    Ok(())
}

// ===========================================================================
// Incremental Interrogate (504eaca..28292ba) Attack-the-Premise Regression Suite
// ===========================================================================

#[test]
fn repro_13_layer_content_resets_foreground_for_rust_and_data_driven_overlays() -> Result<(), String> {
    use nsh_core::prelude::*;

    let js_src = r#"
import {mount, View} from 'nsh';
import {Toast, DropdownMenu, Selector, Typeahead, Tokenizer} from 'astryx-nsh/native';
mount(() => {
  const taSource = { bootstrap: () => [{id: '1', label: 'TaAlphaItem'}], search: () => [{id: '1', label: 'TaAlphaItem'}] };
  const tokSource = { bootstrap: () => [{id: '1', label: 'TokOptAlpha'}], search: () => [{id: '1', label: 'TokOptAlpha'}] };
  return View({style: {width: 900, height: 700, padding: 16, gap: 12}, children: [
    Toast({
      type: 'info',
      body: 'MenuHost',
      endContent: DropdownMenu({
        isMenuOpen: true,
        button: {label: 'DataDdTrig', variant: 'ghost'},
        items: [{id: 'a', label: 'DataDdItem1'}]
      })
    }),
    Toast({
      type: 'info',
      body: 'SelHost',
      endContent: Selector({
        label: 'ToastSel',
        options: [{value: 'a', label: 'SelOptAlpha'}]
      })
    }),
    Toast({
      type: 'info',
      body: Typeahead({
        label: 'TaField',
        searchSource: taSource,
        debounceMs: 0,
        hasEntriesOnFocus: true
      })
    }),
    Toast({
      type: 'info',
      body: Tokenizer({
        label: 'TokField',
        value: [],
        searchSource: tokSource,
        debounceMs: 0,
        hasEntriesOnFocus: true
      })
    })
  ]});
});
"#;

    let mut failures = Vec::new();
    for dark in [false, true] {
        let mode = if dark { "dark" } else { "light" };
        let surface_bg = if dark { 0x262626ff_u32 } else { 0xffffffff_u32 };
        let mut app = start_inc(js_src, Os::MacOs, Idiom::Desktop, dark, (900., 700.))?;
        app.wait_for("DataDdItem1")?;
        let dd_fg = app.screen().span_style("text:DataDdItem1")?.color.0;
        if dd_fg == surface_bg {
            failures.push(format!("JS DropdownMenu(items) {mode}: #{dd_fg:08x} on #{surface_bg:08x}"));
        }
        app.press("role:combobox[ToastSel]")?;
        app.wait_for("SelOptAlpha")?;
        let sel_fg = app.screen().span_style("text:SelOptAlpha")?.color.0;
        if sel_fg == surface_bg {
            failures.push(format!("JS Selector {mode}: #{sel_fg:08x} on #{surface_bg:08x}"));
        }
        app.type_text("role:combobox[TaField]", "a")?;
        app.wait_for("TaAlphaItem")?;
        let ta_fg = app.screen().span_style("text:TaAlphaItem")?.color.0;
        if ta_fg == surface_bg {
            failures.push(format!("JS Typeahead {mode}: #{ta_fg:08x} on #{surface_bg:08x}"));
        }
        app.type_text("role:combobox[TokField]", "t")?;
        app.wait_for("TokOptAlpha")?;
        let tok_fg = app.screen().span_style("text:TokOptAlpha")?.color.0;
        if tok_fg == surface_bg {
            failures.push(format!("JS Tokenizer {mode}: #{tok_fg:08x} on #{surface_bg:08x}"));
        }
    }

    #[component]
    fn RustOverlaysInToast() -> impl IntoElement {
        view().w(px(900.)).h(px(700.)).p(px(16.)).gap(px(12.)).child(
            astryx_nsh::toast()
                .kind(astryx_nsh::ToastType::Info)
                .body(astryx_nsh::NodeContent::from("RustToast"))
                .is_auto_hide(false)
                .auto_hide_duration(5000u32)
                .gesture_direction(1)
                .end_content(Some(astryx_nsh::NodeContent::new(|| {
                    view()
                        .flex_row()
                        .gap(px(8.))
                        .child(
                            astryx_nsh::popover()
                                .is_open(Some(true))
                                .content(Some(astryx_nsh::NodeContent::new(|| {
                                    view()
                                        .child(astryx_nsh::text("RustPopBodyText"))
                                        .child(
                                            astryx_nsh::button("RustPopGhost")
                                                .variant(astryx_nsh::ButtonVariant::Ghost),
                                        )
                                })))
                                .children(Some(astryx_nsh::PopoverChildren::Content(
                                    astryx_nsh::NodeContent::new(|| {
                                        astryx_nsh::button("RustPopTrig")
                                            .variant(astryx_nsh::ButtonVariant::Ghost)
                                    }),
                                ))),
                        )
                        .child(
                            astryx_nsh::hover_card()
                                .is_open(Some(true))
                                .content(astryx_nsh::NodeContent::new(|| {
                                    astryx_nsh::text("RustHcText")
                                }))
                                .children(Some(astryx_nsh::NodeContent::new(|| {
                                    astryx_nsh::button("RustHcTrig")
                                        .variant(astryx_nsh::ButtonVariant::Ghost)
                                }))),
                        )
                        .child(
                            astryx_nsh::dropdown_menu()
                                .is_menu_open(Some(true))
                                .label("RustDdTrig")
                                .child(
                                    astryx_nsh::dropdown_menu_item()
                                        .label(Some("RustDdItem".into())),
                                ),
                        )
                }))),
        )
    }

    for dark in [false, true] {
        let mode = if dark { "dark" } else { "light" };
        let surface_bg = if dark { 0x262626ff_u32 } else { 0xffffffff_u32 };
        let mut cfg = EngineConfig::new(windowed_root::<RustOverlaysInToast>());
        cfg.environment.os = Os::MacOs;
        cfg.environment.idiom = Idiom::Desktop;
        cfg.environment.color_scheme = if dark {
            ColorScheme::Dark
        } else {
            ColorScheme::Light
        };
        let mut app = Headless::start(cfg).map_err(|e| e.to_string())?;
        app.wait_for("RustPopBodyText")?;
        app.wait(Duration::from_millis(80))?;
        for label in ["RustPopBodyText", "RustPopGhost", "RustHcText", "RustDdItem"] {
            let fg = app.screen().span_style(&format!("text:{label}"))?.color.0;
            if fg == surface_bg {
                failures.push(format!("Rust {label} {mode}: #{fg:08x} on #{surface_bg:08x}"));
            }
        }
    }

    assert!(
        failures.is_empty(),
        "Overlay surfaces inside Toast inherited inverted foreground:\n  {}",
        failures.join("\n  ")
    );
    Ok(())
}

#[test]
fn repro_14_inverse_surface_scope_works_for_rust_tooltip_and_infotip() -> Result<(), String> {
    use nsh_core::prelude::*;

    #[component]
    fn NormalPageRustTips() -> impl IntoElement {
        view()
            .w(px(600.))
            .h(px(400.))
            .p(px(20.))
            .flex_row()
            .items_start()
            .gap(px(180.))
            .child(
                astryx_nsh::tooltip()
                    .is_open(Some(true))
                    .content(astryx_nsh::NodeContent::new(|| {
                        view()
                            .child(astryx_nsh::text("RustTipText"))
                            .child(
                                astryx_nsh::button("RustTipGhost")
                                    .variant(astryx_nsh::ButtonVariant::Ghost),
                            )
                    }))
                    .children(Some(astryx_nsh::NodeContent::new(|| {
                        astryx_nsh::button("RustTipTrig").variant(astryx_nsh::ButtonVariant::Ghost)
                    }))),
            )
            .child(
                astryx_nsh::info_tip()
                    .label(Some("RustInfoBtn".into()))
                    .content(astryx_nsh::NodeContent::new(|| {
                        view()
                            .child(astryx_nsh::text("RustInfoText"))
                            .child(
                                astryx_nsh::button("RustInfoGhost")
                                    .variant(astryx_nsh::ButtonVariant::Ghost),
                            )
                    })),
            )
    }

    let mut failures = Vec::new();
    for dark in [false, true] {
        let mode = if dark { "dark" } else { "light" };
        let tip_bg = if dark { 0xffffffff_u32 } else { 0x000000ff_u32 };
        let mut cfg = EngineConfig::new(windowed_root::<NormalPageRustTips>());
        cfg.environment.os = Os::MacOs;
        cfg.environment.idiom = Idiom::Desktop;
        cfg.environment.color_scheme = if dark {
            ColorScheme::Dark
        } else {
            ColorScheme::Light
        };
        let mut app = Headless::start(cfg).map_err(|e| e.to_string())?;
        app.wait_for("RustTipText")?;
        app.press("role:button[RustInfoBtn]")?;
        app.wait_for("RustInfoText")?;
        app.wait(Duration::from_millis(60))?;
        for label in ["RustTipText", "RustTipGhost", "RustInfoText", "RustInfoGhost"] {
            let fg = app.screen().span_style(&format!("text:{label}"))?.color.0;
            if fg == tip_bg {
                failures.push(format!("Rust {label} {mode}: #{fg:08x} on #{tip_bg:08x}"));
            }
        }
    }

    assert!(
        failures.is_empty(),
        "Rust Tooltip/InfoTip rich children have zero contrast:\n  {}",
        failures.join("\n  ")
    );
    Ok(())
}

#[test]
fn repro_15_card_section_transparent_and_interactive_cards_foreground_boundary() -> Result<(), String> {
    let src = r#"
import {mount, View} from 'nsh';
import {
  Toast, Text, Card, ClickableCard, SelectableCard, Section,
  SegmentedControl, SegmentedControlItem
} from 'astryx-nsh/native';
mount(() => View({style: {width: 800, height: 700, padding: 16, gap: 12}, children: [
  Toast({
    testID: 'toast-root',
    type: 'info',
    body: View({style: {gap: 6}, children: [
      Card({testID: 'card-trans', variant: 'transparent', children: Text({children: 'CardTransText'})}),
      Section({testID: 'sec-trans', variant: 'transparent', children: Text({children: 'SecTransText'})}),
      ClickableCard({testID: 'card-click', label: 'ClickCard', children: Text({children: 'ClickCardText'})}),
      SelectableCard({testID: 'card-sel', label: 'SelCard', children: Text({children: 'SelCardText'})}),
      SegmentedControl({
        label: 'SegCtrl',
        value: 'one',
        children: [
          SegmentedControlItem({value: 'one', label: 'SegSelected'}),
          SegmentedControlItem({value: 'two', label: 'SegUnselected'})
        ]
      })
    ]})
  })
]}));
"#;

    let mut failures = Vec::new();
    for dark in [false, true] {
        let mode = if dark { "dark" } else { "light" };
        let mut app = start_inc(src, Os::MacOs, Idiom::Desktop, dark, (800., 700.))?;
        app.wait_for("SegSelected")?;
        app.wait(Duration::from_millis(80))?;

        let toast_bg = app
            .screen()
            .view_style("id:toast-root")?
            .and_then(|s| s.background_color)
            .unwrap_or(0);
        let click_bg = app
            .screen()
            .view_style("id:card-click")?
            .and_then(|s| s.background_color)
            .unwrap_or(0);
        let sel_bg = app
            .screen()
            .view_style("id:card-sel")?
            .and_then(|s| s.background_color)
            .unwrap_or(0);
        let seg_surface_bg = if dark { 0x262626ff_u32 } else { 0xffffffff_u32 };

        for (label, bg, kind) in [
            ("CardTransText", toast_bg, "transparent Card over Toast"),
            ("SecTransText", toast_bg, "transparent Section over Toast"),
            ("ClickCardText", click_bg, "opaque ClickableCard inside Toast"),
            ("SelCardText", sel_bg, "opaque SelectableCard inside Toast"),
            ("SegSelected", seg_surface_bg, "selected SegmentedControl pill inside Toast"),
        ] {
            let fg = app.screen().span_style(&format!("text:{label}"))?.color.0;
            let diff = (lum_504(fg) - lum_504(bg)).abs();
            if diff < 0.3 {
                failures.push(format!("{kind} ({mode}): {label} fg=#{fg:08x} on bg=#{bg:08x} (lum_diff={diff:.3})"));
            }
        }
    }

    assert!(
        failures.is_empty(),
        "Card/Section/InteractiveCard/SegmentedControl foreground boundary mismatches:\n  {}",
        failures.join("\n  ")
    );
    Ok(())
}

#[test]
fn repro_16_spinner_rich_label_widens_cleanly_from_narrow_container() -> Result<(), String> {
    use nsh_core::prelude::*;

    let src = r#"
import {mount, View, Text as NshText, signal} from 'nsh';
import {Spinner, Text as AstText, Button} from 'astryx-nsh/native';
mount(() => {
  const w = signal(100);
  return View({style: {width: 600, padding: 16, gap: 12}, children: [
    Button({label: 'Widen', onClick: () => w.set(500)}),
    View({get style() { return {width: w()}; }, children: [
      Spinner({testID: 'sp-rich-nsh', label: NshText({children: 'Loading project workspace...'})}),
      Spinner({testID: 'sp-rich-ast', label: AstText({children: 'Loading project workspace...'})})
    ]})
  ]});
});
"#;
    let mut app = start_inc(src, Os::MacOs, Idiom::Desktop, false, (600., 400.))?;
    app.wait_for("Loading project workspace...")?;
    app.wait(Duration::from_millis(80))?;
    app.press("role:button[Widen]")?;
    app.wait(Duration::from_millis(120))?;
    let nsh_after = app.screen().layout("id:sp-rich-nsh")?.unwrap().bounds.size;
    let ast_after = app.screen().layout("id:sp-rich-ast")?.unwrap().bounds.size;

    #[component]
    fn RustRichWiden() -> impl IntoElement {
        let w = signal(100.0_f32);
        view()
            .w(px(600.))
            .p(px(16.))
            .gap(px(12.))
            .child(astryx_nsh::button("WidenRust").on_click(move || w.set(500.0)))
            .child(view().w(move || px(w.get())).child(
                astryx_nsh::spinner()
                    .test_id("rust-rich-widen")
                    .label(Some(astryx_nsh::NodeContent::new(|| {
                        astryx_nsh::text("Loading project workspace...")
                    }))),
            ))
    }
    let mut cfg = EngineConfig::new(windowed_root::<RustRichWiden>());
    cfg.environment.os = Os::MacOs;
    cfg.environment.idiom = Idiom::Desktop;
    let mut app_r = Headless::start(cfg).map_err(|e| e.to_string())?;
    app_r.wait_for("Loading project workspace...")?;
    app_r.wait(Duration::from_millis(80))?;
    app_r.press("role:button[WidenRust]")?;
    app_r.wait(Duration::from_millis(120))?;
    let rust_after = app_r
        .screen()
        .layout("id:rust-rich-widen")?
        .unwrap()
        .bounds
        .size;

    assert!(
        nsh_after.width.0 > 150.0
            && nsh_after.height.0 <= 52.0
            && ast_after.width.0 > 150.0
            && ast_after.height.0 <= 52.0
            && rust_after.width.0 > 150.0
            && rust_after.height.0 <= 52.0,
        "Rich-label Spinner stayed frozen narrow after widening 100pt -> 500pt: js_nsh={nsh_after:?}, js_ast={ast_after:?}, rust={rust_after:?}"
    );
    Ok(())
}

#[test]
fn repro_17_spinner_reactive_astryx_text_grows_from_1_to_100_percent() -> Result<(), String> {
    use nsh_core::prelude::*;

    let src = r#"
import {mount, View, signal} from 'nsh';
import {Spinner, Text, Button} from 'astryx-nsh/native';
mount(() => {
  const pct = signal('1%');
  return View({style: {width: 600, padding: 16, gap: 12}, children: [
    Button({label: 'Set100', onClick: () => pct.set('100%')}),
    Spinner({testID: 'sp-stretch-pct', label: Text({get children() { return pct(); }})}),
    View({style: {alignItems: 'center'}, children: [
      Spinner({testID: 'sp-center-pct', label: Text({get children() { return pct(); }})})
    ]})
  ]});
});
"#;
    let mut app = start_inc(src, Os::MacOs, Idiom::Desktop, false, (600., 400.))?;
    app.wait_for("1%")?;
    app.wait(Duration::from_millis(80))?;
    app.press("role:button[Set100]")?;
    app.wait_for("100%")?;
    app.wait(Duration::from_millis(120))?;
    let stretch = app.screen().layout("id:sp-stretch-pct")?.unwrap().bounds.size;
    let centered = app.screen().layout("id:sp-center-pct")?.unwrap().bounds.size;

    #[component]
    fn RustPct() -> impl IntoElement {
        let pct = signal(SharedString::from("1%"));
        view()
            .w(px(600.))
            .p(px(16.))
            .gap(px(12.))
            .child(astryx_nsh::button("Rust100").on_click(move || pct.set("100%".into())))
            .child(
                astryx_nsh::spinner()
                    .test_id("r-pct")
                    .label(Some(astryx_nsh::NodeContent::new(move || {
                        astryx_nsh::text(move || pct.get())
                    }))),
            )
    }
    let mut cfg = EngineConfig::new(windowed_root::<RustPct>());
    cfg.environment.os = Os::MacOs;
    cfg.environment.idiom = Idiom::Desktop;
    let mut app_r = Headless::start(cfg).map_err(|e| e.to_string())?;
    app_r.wait_for("1%")?;
    app_r.wait(Duration::from_millis(80))?;
    app_r.press("role:button[Rust100]")?;
    app_r.wait_for("100%")?;
    app_r.wait(Duration::from_millis(120))?;
    let rust_sz = app_r.screen().layout("id:r-pct")?.unwrap().bounds.size;

    assert!(
        stretch.width.0 > 28.0
            && stretch.height.0 <= 52.0
            && centered.width.0 > 28.0
            && centered.height.0 <= 52.0
            && rust_sz.width.0 > 28.0
            && rust_sz.height.0 <= 52.0,
        "Reactive astryx::Text Spinner label '1%' -> '100%' stayed crushed at 20pt: js_stretch={stretch:?}, js_center={centered:?}, rust={rust_sz:?}"
    );
    Ok(())
}

#[test]
fn repro_18_spinner_multiline_and_tall_rich_labels_not_inflated() -> Result<(), String> {
    let src = r#"
import {mount, View, Text as NshText, signal} from 'nsh';
import {Spinner, Text as AstText, Button} from 'astryx-nsh/native';
mount(() => {
  const w = signal(100);
  return View({style: {width: 600, padding: 16, gap: 12}, children: [
    Button({label: 'WidenXl', onClick: () => w.set(500)}),
    View({testID: 'ref-stacked', style: {alignSelf: 'flex-start', alignItems: 'center'}, children: [
      AstText({children: 'Uploading files'}),
      AstText({children: '14 of 20 remaining'})
    ]}),
    Spinner({testID: 'sp-stacked-nsh', label: View({style: {alignItems: 'center'}, children: [
      NshText({children: 'Uploading files'}),
      NshText({children: '14 of 20 remaining'})
    ]})}),
    Spinner({testID: 'sp-stacked-ast', label: View({style: {alignItems: 'center'}, children: [
      AstText({children: 'Uploading files'}),
      AstText({children: '14 of 20 remaining'})
    ]})}),
    View({testID: 'ref-xl', style: {alignSelf: 'flex-start'}, children: [
      AstText({size: 'xl', children: 'Loading project workspace...'})
    ]}),
    View({get style() { return {width: w()}; }, children: [
      Spinner({testID: 'sp-xl-widen', label: AstText({size: 'xl', children: 'Loading project workspace...'})})
    ]})
  ]});
});
"#;
    let mut app = start_inc(src, Os::MacOs, Idiom::Desktop, false, (600., 700.))?;
    app.wait_for("Uploading files")?;
    app.wait(Duration::from_millis(80))?;
    app.press("role:button[WidenXl]")?;
    app.wait(Duration::from_millis(120))?;

    let ref_stacked = app.screen().layout("id:ref-stacked")?.unwrap().bounds.size;
    let sp_nsh = app.screen().layout("id:sp-stacked-nsh")?.unwrap().bounds.size;
    let sp_ast = app.screen().layout("id:sp-stacked-ast")?.unwrap().bounds.size;
    let ref_xl = app.screen().layout("id:ref-xl")?.unwrap().bounds.size;
    let sp_xl = app.screen().layout("id:sp-xl-widen")?.unwrap().bounds.size;

    assert!(
        sp_nsh.width.0 <= ref_stacked.width.0 + 16.0
            && sp_ast.width.0 <= ref_stacked.width.0 + 16.0
            && sp_xl.width.0 <= ref_xl.width.0 + 16.0
            && sp_xl.width.0 >= ref_xl.width.0 - 4.0,
        "Spinner inflated/mismatched multi-line or xl label width: ref_stacked={ref_stacked:?}, sp_nsh={sp_nsh:?}, sp_ast={sp_ast:?}, ref_xl={ref_xl:?}, sp_xl={sp_xl:?}"
    );
    Ok(())
}

#[test]
fn repro_19_spinner_empty_or_vanishing_rich_label_stays_compact() -> Result<(), String> {
    use nsh_core::prelude::*;

    let src = r#"
import {mount, View, Text, signal} from 'nsh';
import {Spinner, Button} from 'astryx-nsh/native';
mount(() => {
  const emptyMsg = signal('');
  const vanishMsg = signal('Loading');
  return View({style: {width: 600, padding: 16, gap: 12}, children: [
    Button({label: 'Clear', onClick: () => vanishMsg.set('')}),
    Spinner({testID: 'sp-empty-rich', label: Text({get children() { return emptyMsg(); }})}),
    Spinner({testID: 'sp-vanish-rich', label: Text({get children() { return vanishMsg(); }})})
  ]});
});
"#;
    let mut app = start_inc(src, Os::MacOs, Idiom::Desktop, false, (600., 350.))?;
    app.wait_for("Loading")?;
    app.wait(Duration::from_millis(80))?;
    app.press("role:button[Clear]")?;
    app.wait(Duration::from_millis(100))?;
    let empty_sz = app.screen().layout("id:sp-empty-rich")?.unwrap().bounds.size;
    let vanish_after = app.screen().layout("id:sp-vanish-rich")?.unwrap().bounds.size;

    #[component]
    fn RustEmptyRich() -> impl IntoElement {
        let msg = signal(SharedString::from(""));
        view().w(px(600.)).p(px(16.)).child(
            astryx_nsh::spinner()
                .test_id("r-empty-rich")
                .label(Some(astryx_nsh::NodeContent::new(move || {
                    astryx_nsh::text(move || msg.get())
                }))),
        )
    }
    let mut cfg = EngineConfig::new(windowed_root::<RustEmptyRich>());
    cfg.environment.os = Os::MacOs;
    cfg.environment.idiom = Idiom::Desktop;
    let mut app_r = Headless::start(cfg).map_err(|e| e.to_string())?;
    app_r.wait_for("id:r-empty-rich")?;
    app_r.wait(Duration::from_millis(80))?;
    let rust_empty = app_r
        .screen()
        .layout("id:r-empty-rich")?
        .unwrap()
        .bounds
        .size;

    assert!(
        empty_sz.width.0 < 50.0 && vanish_after.width.0 < 50.0 && rust_empty.width.0 < 50.0,
        "Empty/vanishing reactive rich Spinner label stretched: js_empty={empty_sz:?}, js_vanish={vanish_after:?}, rust_empty={rust_empty:?}"
    );
    Ok(())
}

// ===========================================================================
// Incremental Interrogate (28292ba..2577d11) Regression Suite (4 tests)
// ===========================================================================

#[test]
fn repro_20_media_theme_preserved_inside_opaque_surfaces_under_inverted_ancestor()
-> Result<(), String> {
    let mut failures = Vec::new();
    for (dark, media_mode) in [(false, "dark"), (true, "light")] {
        let scheme = if dark { "dark" } else { "light" };
        let src = format!(
            r#"
import {{mount, View}} from 'nsh';
import {{
  Toast, Card, ClickableCard, SelectableCard, Section, MediaTheme, Text, Tooltip,
  SegmentedControl, SegmentedControlItem
}} from 'astryx-nsh/native';
mount(() => View({{style: {{width: 800, height: 700, padding: 16, gap: 12}}, children: [
  Toast({{
    type: 'info',
    body: View({{style: {{gap: 6}}, children: [
      Card({{children: MediaTheme({{mode: '{media_mode}', children: Text({{children: 'OneCardMedia'}})}})}}),
      Section({{children: MediaTheme({{mode: '{media_mode}', children: Text({{children: 'TwoSecMedia'}})}})}}),
      ClickableCard({{label: 'Click', children: MediaTheme({{mode: '{media_mode}', children: Text({{children: 'ThreeClickMedia'}})}})}}),
      SelectableCard({{label: 'Sel', children: MediaTheme({{mode: '{media_mode}', children: Text({{children: 'FourSelMedia'}})}})}}),
      SegmentedControl({{
        label: 'SegM',
        value: 'a',
        children: SegmentedControlItem({{
          value: 'a',
          label: 'SegLbl',
          icon: MediaTheme({{mode: '{media_mode}', children: Text({{children: 'FiveSegIconMedia'}})}})
        }})
      }})
    ]}})
  }}),
  Card({{children: MediaTheme({{mode: '{media_mode}', children: Text({{children: 'CtrlMedia'}})}})}}),
  Tooltip({{
    isOpen: true,
    content: Card({{children: MediaTheme({{mode: '{media_mode}', children: Text({{children: 'SixTipCardMedia'}})}})}}),
    children: Text({{children: 'TipHost'}})
  }})
]}}));
"#
        );
        let mut app = start_inc(&src, Os::MacOs, Idiom::Desktop, dark, (800., 700.))?;
        app.wait_for("SixTipCardMedia")?;
        app.wait(Duration::from_millis(80))?;

        let ctrl = app.screen().span_style("text:CtrlMedia")?.color.0;
        for label in [
            "OneCardMedia",
            "TwoSecMedia",
            "ThreeClickMedia",
            "FourSelMedia",
            "FiveSegIconMedia",
            "SixTipCardMedia",
        ] {
            let fg = app.screen().span_style(&format!("text:{label}"))?.color.0;
            if fg != ctrl {
                failures.push(format!(
                    "[{scheme} / MediaTheme({media_mode})] {label}: got #{fg:08x}, expected #{ctrl:08x}"
                ));
            }
        }
    }
    assert!(
        failures.is_empty(),
        "MediaTheme inside opaque surface lost media foreground:\n  {}",
        failures.join("\n  ")
    );
    Ok(())
}

#[test]
fn repro_21_spinner_reactive_label_growth_without_height_increase_expands() -> Result<(), String> {
    let src = r#"
import {mount, View, Text as NshText, signal} from 'nsh';
import {Spinner, Text as AstText, Button, Badge} from 'astryx-nsh/native';
mount(() => {
  const step = signal(0);
  return View({style: {width: 600, padding: 16, gap: 10}, children: [
    Button({label: 'Grow', onClick: () => step.set(1)}),
    Spinner({testID: 'sp-trunc', label: AstText({
      maxLines: 1,
      get children() { return step() === 0 ? 'Step 1' : 'Step 1 of 10: Uploading files'; }
    })}),
    Spinner({testID: 'sp-2to2wrap', label: View({
      style: {alignItems: 'center'},
      get children() {
        return step() === 0
          ? [AstText({children: 'Step 100'}), AstText({children: 'Waiting'})]
          : [AstText({children: 'Save draft now'})];
      }
    })}),
    Spinner({testID: 'sp-3to2wrap', label: View({
      style: {alignItems: 'center'},
      get children() {
        return step() === 0
          ? [AstText({children: 'Line one 1'}), AstText({children: 'Line two 2'}), AstText({children: 'Line thr 3'})]
          : [AstText({children: 'Save project draft'})];
      }
    })}),
    Spinner({testID: 'sp-row-add', label: View({
      style: {flexDirection: 'row', alignItems: 'center', gap: 6},
      get children() {
        return step() === 0
          ? [AstText({children: 'Sync'})]
          : [AstText({children: 'Sync'}), Badge({label: '14 left'})];
      }
    })}),
    Spinner({testID: 'sp-box', label: View({
      get style() { return { width: step() === 0 ? 40 : 180, height: 20 }; },
      children: NshText({children: 'Box'})
    })})
  ]});
});
"#;
    let mut app = start_inc(src, Os::MacOs, Idiom::Desktop, false, (600., 700.))?;
    app.wait_for("Step 1")?;
    app.wait(Duration::from_millis(80))?;
    app.press("role:button[Grow]")?;
    app.wait(Duration::from_millis(120))?;

    let mut failures = Vec::new();
    for id in ["sp-trunc", "sp-2to2wrap", "sp-3to2wrap", "sp-row-add", "sp-box"] {
        let sz = app.screen().layout(&format!("id:{id}"))?.unwrap().bounds.size;
        match id {
            "sp-trunc" if sz.width.0 < 120.0 => failures.push(format!("{id}: {sz:?}")),
            "sp-2to2wrap" if sz.width.0 < 90.0 || sz.height.0 > 55.0 => {
                failures.push(format!("{id}: {sz:?}"))
            }
            "sp-3to2wrap" if sz.width.0 < 110.0 || sz.height.0 > 55.0 => {
                failures.push(format!("{id}: {sz:?}"))
            }
            "sp-row-add" if sz.width.0 < 80.0 || sz.height.0 > 60.0 => {
                failures.push(format!("{id}: {sz:?}"))
            }
            "sp-box" if sz.width.0 < 150.0 => failures.push(format!("{id}: {sz:?}")),
            _ => {}
        }
    }
    assert!(
        failures.is_empty(),
        "Spinner reactive rich labels stayed crushed:\n  {}",
        failures.join("\n  ")
    );
    Ok(())
}

#[test]
fn repro_22_spinner_label_prop_shrink_from_exact_fit_stays_compact() -> Result<(), String> {
    let src = r#"
import {mount, View, signal} from 'nsh';
import {Spinner, Button} from 'astryx-nsh/native';
mount(() => {
  const plainLabel = signal('Syncing files...');
  return View({style: {width: 600, padding: 16, gap: 10}, children: [
    Button({label: 'Shrink', onClick: () => plainLabel.set('Hi')}),
    View({style: {width: 124}, children: [
      Spinner({testID: 'sp-plain-124', get label() { return plainLabel(); }})
    ]})
  ]});
});
"#;
    let mut app = start_inc(src, Os::MacOs, Idiom::Desktop, false, (600., 300.))?;
    app.wait_for("Syncing files...")?;
    app.wait(Duration::from_millis(80))?;
    app.press("role:button[Shrink]")?;
    app.wait_for("Hi")?;
    app.wait(Duration::from_millis(80))?;
    let after = app
        .screen()
        .layout("id:sp-plain-124")?
        .unwrap()
        .bounds
        .size;
    assert!(
        after.width.0 <= 40.0,
        "Plain Spinner stayed stretched after label shrunk to 'Hi': after={after:?}"
    );
    Ok(())
}

#[test]
fn repro_23_floating_surface_builtin_text_keeps_contrast_inside_toast() -> Result<(), String> {
    let mut failures = Vec::new();
    let sel_src = r#"
import {mount, View} from 'nsh';
import {Toast, Selector} from 'astryx-nsh/native';
mount(() => View({style: {width: 600, height: 500, padding: 16, gap: 12}, children: [
  Toast({type: 'info', body: Selector({label: 'EmptySel', options: []})}),
  Toast({type: 'info', body: Selector({
    label: 'GroupSel',
    options: [{type: 'section', title: 'GroupHdr', options: [{value: 'a', label: 'GrpOpt'}]}]
  })})
]}));
"#;
    let ta_src = r#"
import {mount, View} from 'nsh';
import {Toast, Typeahead} from 'astryx-nsh/native';
mount(() => {
  const emptySource = { bootstrap: () => [], search: () => [] };
  return View({style: {width: 600, height: 500, padding: 16}, children: [
    Toast({type: 'info', body: Typeahead({
      label: 'EmptyTa', searchSource: emptySource, debounceMs: 0, hasEntriesOnFocus: true
    })})
  ]});
});
"#;
    let mob_src = r#"
import {mount, View} from 'nsh';
import {Toast, Tokenizer, Selector} from 'astryx-nsh/native';
mount(() => {
  const src = { bootstrap: () => [{id: '1', label: 'SheetOpt1'}], search: () => [{id: '1', label: 'SheetOpt1'}] };
  return View({style: {width: 400, height: 700, padding: 12, gap: 12}, children: [
    Toast({type: 'info', body: Tokenizer({
      label: 'TokSheetTitle', placeholder: 'Pick items', value: [], searchSource: src, debounceMs: 0
    })}),
    Toast({type: 'info', body: Selector({
      label: 'MobSel',
      options: [{type: 'section', title: 'MobGrpHdr', options: [{value: 'a', label: 'MobOpt'}]}]
    })})
  ]});
});
"#;

    for dark in [false, true] {
        let mode = if dark { "dark" } else { "light" };
        let surface_bg = if dark { 0x262626ff_u32 } else { 0xffffffff_u32 };

        let mut app1 = start_inc(sel_src, Os::MacOs, Idiom::Desktop, dark, (600., 500.))?;
        app1.wait_for("EmptySel")?;
        app1.press("role:combobox[EmptySel]")?;
        app1.wait_for("No options")?;
        let fg = app1.screen().span_style("text:No options")?.color.0;
        if (lum_504(fg) - lum_504(surface_bg)).abs() < 0.3 {
            failures.push(format!("[{mode}] Selector 'No options': #{fg:08x} on #{surface_bg:08x}"));
        }

        let mut app2 = start_inc(sel_src, Os::MacOs, Idiom::Desktop, dark, (600., 500.))?;
        app2.wait_for("GroupSel")?;
        app2.press("role:combobox[GroupSel]")?;
        app2.wait_for("GroupHdr")?;
        let fg = app2.screen().span_style("text:GroupHdr")?.color.0;
        if (lum_504(fg) - lum_504(surface_bg)).abs() < 0.3 {
            failures.push(format!("[{mode}] Selector 'GroupHdr': #{fg:08x} on #{surface_bg:08x}"));
        }

        let mut app3 = start_inc(ta_src, Os::MacOs, Idiom::Desktop, dark, (600., 500.))?;
        app3.wait_for("EmptyTa")?;
        app3.type_text("role:combobox[EmptyTa]", "z")?;
        app3.wait_for("No results found")?;
        let fg = app3.screen().span_style("text:No results found")?.color.0;
        if (lum_504(fg) - lum_504(surface_bg)).abs() < 0.3 {
            failures.push(format!("[{mode}] Typeahead 'No results found': #{fg:08x} on #{surface_bg:08x}"));
        }

        let mut app4 = start_inc(mob_src, Os::Ios, Idiom::Phone, dark, (400., 700.))?;
        app4.wait_for("Pick items")?;
        app4.press("role:button[TokSheetTitle]")?;
        app4.wait_for("SheetOpt1")?;
        let b0 = app4.screen().layout("text:TokSheetTitle >> nth=0")?.unwrap().bounds;
        let b1 = app4.screen().layout("text:TokSheetTitle >> nth=1")?.unwrap().bounds;
        let (sheet_sel, toast_sel) = if b0.origin.y.0 > b1.origin.y.0 {
            ("text:TokSheetTitle >> nth=0", "text:TokSheetTitle >> nth=1")
        } else {
            ("text:TokSheetTitle >> nth=1", "text:TokSheetTitle >> nth=0")
        };
        let fg = app4.screen().span_style(sheet_sel)?.color.0;
        if (lum_504(fg) - lum_504(surface_bg)).abs() < 0.3 {
            failures.push(format!("[{mode}] Tokenizer sheet header: #{fg:08x} on #{surface_bg:08x}"));
        }
        let toast_bg = if dark { 0xffffffff_u32 } else { 0x000000ff_u32 };
        let toast_fg = app4.screen().span_style(toast_sel)?.color.0;
        if (lum_504(toast_fg) - lum_504(toast_bg)).abs() < 0.3 {
            failures.push(format!("[{mode}] Tokenizer field label in Toast: #{toast_fg:08x} on #{toast_bg:08x}"));
        }

        let mut app5 = start_inc(mob_src, Os::Ios, Idiom::Phone, dark, (400., 700.))?;
        app5.wait_for("MobSel")?;
        app5.press("role:combobox[MobSel]")?;
        app5.wait_for("MobGrpHdr")?;
        let fg = app5.screen().span_style("text:MobGrpHdr")?.color.0;
        if (lum_504(fg) - lum_504(surface_bg)).abs() < 0.3 {
            failures.push(format!("[{mode}] Selector mobile sheet 'MobGrpHdr': #{fg:08x} on #{surface_bg:08x}"));
        }
    }
    assert!(
        failures.is_empty(),
        "Built-in floating surface text inside Toast had zero contrast:\n  {}",
        failures.join("\n  ")
    );
    Ok(())
}

#[test]
fn repro_24_media_theme_directly_inside_inverted_surfaces_preserves_media_fg() -> Result<(), String>
{
    let mut failures = Vec::new();
    for (dark, media_mode, expected_fg, expected_off_fg) in [
        (false, "light", 0x111111ff_u32, 0xffffffff_u32),
        (true, "dark", 0xffffffff_u32, 0x262626ff_u32),
    ] {
        let scheme = if dark { "dark" } else { "light" };
        let src = format!(
            r#"
import {{mount, View}} from 'nsh';
import {{Toast, Card, Tooltip, InfoTip, NavIcon, MediaTheme, Text as AstText}} from 'astryx-nsh/native';
mount(() => View({{style: {{width: 700, height: 600, padding: 16, gap: 32}}, children: [
  Toast({{
    type: 'info',
    body: View({{style: {{gap: 6}}, children: [
      MediaTheme({{mode: '{media_mode}', children: AstText({{children: 'DirectToastMedia'}})}}),
      MediaTheme({{mode: 'off', children: AstText({{children: 'OffToastMedia'}})}}),
      Card({{variant: 'transparent', children: MediaTheme({{mode: '{media_mode}', children: AstText({{children: 'TransCardMedia'}})}})}})
    ]}})
  }}),
  View({{style: {{flexDirection: 'row', alignItems: 'flex-start', gap: 140}}, children: [
    Tooltip({{
      isOpen: true,
      content: MediaTheme({{mode: '{media_mode}', children: AstText({{children: 'DirectTipMedia'}})}}),
      children: AstText({{children: 'TipHost'}})
    }}),
    InfoTip({{
      label: 'OpenInfo',
      content: MediaTheme({{mode: '{media_mode}', children: AstText({{children: 'DirectInfoMedia'}})}})
    }}),
    NavIcon({{
      icon: MediaTheme({{mode: '{media_mode}', children: AstText({{children: 'DirectNavMedia'}})}})
    }})
  ]}})
]}}));
"#
        );
        let mut app = start_inc(&src, Os::MacOs, Idiom::Desktop, dark, (700., 600.))?;
        app.wait_for("DirectTipMedia")?;
        app.press("role:button[OpenInfo]")?;
        app.wait_for("DirectInfoMedia")?;
        app.wait(Duration::from_millis(80))?;

        for label in [
            "DirectToastMedia",
            "TransCardMedia",
            "DirectTipMedia",
            "DirectInfoMedia",
            "DirectNavMedia",
        ] {
            let fg = app.screen().span_style(&format!("text:{label}"))?.color.0;
            if fg != expected_fg {
                failures.push(format!(
                    "[{scheme} / MediaTheme({media_mode})] {label}: got #{fg:08x}, expected #{expected_fg:08x}"
                ));
            }
        }
        let off_fg = app.screen().span_style("text:OffToastMedia")?.color.0;
        if off_fg != expected_off_fg {
            failures.push(format!(
                "[{scheme} / MediaTheme(off)] OffToastMedia: got #{off_fg:08x}, expected #{expected_off_fg:08x}"
            ));
        }
    }
    assert!(
        failures.is_empty(),
        "MediaTheme directly inside inverted surfaces failed foreground resolution:\n  {}",
        failures.join("\n  ")
    );
    Ok(())
}
