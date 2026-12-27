#![cfg(not(target_arch = "wasm32"))]
use nsh_core::platform::{Idiom, Os};
use nsh_engine::{Bundle, EngineConfig};
use nsh_testing::Headless;
use std::time::Duration;

fn start(source: &str, phone: bool) -> Result<Headless, String> {
    let mut config = EngineConfig::new(Bundle::source(source.to_owned()));
    config.environment.os = if phone { Os::Android } else { Os::MacOs };
    config.environment.idiom = if phone { Idiom::Phone } else { Idiom::Desktop };
    config.ui_sets = vec![astryx_nsh::registry()];
    config.clock = nsh_core::time::Clock::manual(std::time::SystemTime::UNIX_EPOCH);
    Headless::start(config).map_err(|error| error.to_string())
}

#[test]
fn keyboard_navigation_skips_disabled_rows_and_preserves_typeahead_and_reopening()
-> Result<(), String> {
    let mut app = start(
        r#"
import {mount, View, Text, signal} from 'nsh';
import {DropdownMenu} from 'astryx-nsh/native';
mount(()=>{
  const chosen=signal('none'), actions=signal(0), opened=signal(false), requests=signal(0), cancelled=signal(0), pointer=signal(false), removed=signal(false), reordered=signal(false), reorderedPick=signal('none');
  const choose=name=>{chosen.set(name);actions.set(actions()+1);};
  const reorderRows=[{id:'blue',label:'Blue',hasCloseOnSelect:false,onClick:()=>reorderedPick.set('Blue')},{id:'green',label:'Green',hasCloseOnSelect:false,onClick:()=>reorderedPick.set('Green')},{id:'reorder',label:'Reorder rows',hasCloseOnSelect:false,onClick:()=>reordered.set(true)}];
  return View({children:[
    DropdownMenu({button:{label:'Choose action'},get isMenuOpen(){return opened();},onOpenChange:next=>{if(next){opened.set(true);}else{requests.set(requests()+1);if(requests()>=4)opened.set(false);}},items:[
      {label:'Apple',hasCloseOnSelect:false,onClick:()=>choose('Apple')},
      {label:'Banana',isDisabled:true,onClick:()=>choose('Banana')},
      {label:'Cherry',hasCloseOnSelect:false,onClick:()=>choose('Cherry')},
      {label:'Close action',onClick:()=>choose('Close')},
      {label:'Zebra',hasCloseOnSelect:false,onClick:()=>choose('Zebra')}
    ]}),
    Text({get children(){return `Chosen ${chosen()}`;}}),
    Text({get children(){return `Actions ${actions()}`;}}),
    Text({get children(){return `Requests ${requests()}`;}}),
    DropdownMenu({button:{label:'Cancelable actions'},items:[{label:'Conditional action',onClick:e=>{cancelled.set(cancelled()+1);pointer.set(e.detail>0);if(cancelled()===1)e.preventDefault();}}]}),
    Text({get children(){return `Cancel calls ${cancelled()} pointer ${pointer()}`;}}),
    DropdownMenu({button:{label:'Removing actions'},get items(){return [...(removed()?[]:[{id:'remove',label:'Remove this row',onClick:()=>removed.set(true)}]),{id:'survivor',label:'Surviving action'}];}}),
    DropdownMenu({button:{label:'Reordering actions'},get items(){return reordered()?[reorderRows[2],reorderRows[1],reorderRows[0]]:reorderRows;}}),
    Text({get children(){return `Reordered choice ${reorderedPick()}`;}})
  ]});
});
"#,
        false,
    )?;
    app.wait_for("Choose action")?;
    app.press_key("tab")?;
    app.press_key("return")?;
    app.wait_for("Apple")?;
    app.press_key("return")?;
    app.wait_for("Chosen Apple")?;
    // Upstream parity (#174): arrow keys reach disabled rows (Banana) without activating them.
    app.press_key("down")?;
    app.press_key("return")?;
    app.wait_for("Chosen Apple")?;
    app.press_key("down")?;
    app.press_key("return")?;
    app.wait_for("Chosen Cherry")?;
    app.press_key("end")?;
    app.press_key("return")?;
    app.wait_for("Chosen Zebra")?;
    app.press_key("home")?;
    app.press_key("z")?;
    app.press_key("return")?;
    app.wait_for("Chosen Zebra")?;
    app.press_key("tab")?;
    app.wait_for("Requests 1")?;
    assert!(
        app.screen().shows("Apple"),
        "rejecting Tab requests closure only once and keeps the controlled menu"
    );
    app.press("Zebra")?;
    app.wait_for("Actions 5")?;
    app.press_key("escape")?;
    app.wait_for("Requests 2")?;
    assert!(
        app.screen().shows("Apple"),
        "a controlled owner may reject Escape"
    );
    app.press_key("return")?;
    app.wait_for("Actions 6")?;
    app.press_key("home")?;
    app.press_key("down")?;
    app.press_key("down")?;
    app.press_key("down")?;
    app.press_key("return")?;
    app.wait_for("Chosen Close")?;
    app.wait_for("Requests 3")?;
    assert!(
        app.screen().shows("Apple"),
        "a controlled owner may reject selection dismissal"
    );
    app.press_key("return")?;
    app.wait_for("Requests 4")?;
    app.wait_for_gone("Apple", Duration::from_secs(2))?;
    app.press_key("return")?;
    app.wait_for("Apple")?;
    app.press_key("tab")?;
    app.wait_for_gone("Apple", Duration::from_secs(2))?;
    app.press("Cancelable actions")?;
    app.wait_for("Conditional action")?;
    app.press("Conditional action")?;
    app.wait_for("Cancel calls 1 pointer true")?;
    assert!(app.screen().shows("Conditional action"));
    app.press("Conditional action")?;
    app.wait_for("Cancel calls 2 pointer true")?;
    app.wait_for_gone("Conditional action", Duration::from_secs(2))?;
    app.press("Removing actions")?;
    app.wait_for("Remove this row")?;
    app.press("Remove this row")?;
    app.wait_for_gone("Surviving action", Duration::from_secs(2))?;
    app.press("Reordering actions")?;
    app.wait_for("Reorder rows")?;
    app.press("Reorder rows")?;
    app.press_key("down")?;
    app.press_key("return")?;
    app.wait_for("Reordered choice Green")?;
    app.press_key("escape")?;
    app.wait_for_gone("Reorder rows", Duration::from_secs(2))
}

#[test]
fn forced_presentations_override_idiom_and_regions_stay_outside_menu_scroll() -> Result<(), String>
{
    let source = |presentation: &str| {
        format!(
            r#"
import {{mount, View, Text, signal}} from 'nsh';
import {{DropdownMenu, Button}} from 'astryx-nsh/native';
mount(()=>{{
  const header=signal(0), footer=signal(0), item=signal(0);
  return View({{style:{{padding:40}},children:[DropdownMenu({{
    button:{{label:'Open regions'}},presentation:'{presentation}',menuMaxHeight:160,
    header:Button({{label:'Header action',onClick:()=>header.set(header()+1)}}),
    footer:View({{children:[Button({{label:'Footer action',onClick:()=>footer.set(footer()+1)}}),Text({{get children(){{return `Region results ${{header()>0}} ${{item()>0}} ${{footer()>0}}`;}}}})]}}),
    items:[{{label:'Menu action',hasCloseOnSelect:false,onClick:()=>item.set(item()+1)}}]
  }})]}});
}});
"#
        )
    };
    for (presentation, phone) in [("popover", true), ("bottom-sheet", false)] {
        let mut app = start(&source(presentation), phone)?;
        app.wait_for("Open regions")?;
        let trigger = app
            .screen()
            .layout("role:button[Open regions]")?
            .unwrap()
            .bounds;
        app.press("Open regions")?;
        app.wait_for("Menu action")?;
        let menu = app.screen().layout("role:menu")?.unwrap().bounds;
        let header = app
            .screen()
            .layout("role:button[Header action]")?
            .unwrap()
            .bounds;
        let footer = app
            .screen()
            .layout("role:button[Footer action]")?
            .unwrap()
            .bounds;
        assert!(
            header.origin.y < menu.origin.y,
            "the header stays outside the menu viewport"
        );
        assert!(
            footer.origin.y >= menu.origin.y + menu.size.height,
            "the footer stays outside the menu viewport"
        );
        if presentation == "popover" {
            assert!(
                header.origin.y
                    < trigger.origin.y + trigger.size.height + nsh_core::geometry::px(50.)
            );
        } else {
            assert!(
                header.origin.y
                    > trigger.origin.y + trigger.size.height + nsh_core::geometry::px(50.)
            );
            app.press("Menu action")?;
            for _ in 0..8 {
                app.press_key("tab")?;
                app.press_key("return")?;
            }
            app.wait_for("Region results true true true")?;
            assert!(
                app.screen().shows("Menu action"),
                "Tab through regions retains the menu"
            );
        }
        app.press_key("escape")?;
        app.wait_for_gone("Menu action", Duration::from_secs(2))?;
    }
    Ok(())
}

#[test]
fn submenu_flyout_and_drill_in_preserve_keyboard_return_and_hover_delay() -> Result<(), String> {
    let source = |presentation: &str| {
        format!(
            r#"
import {{mount, View, Text, signal}} from 'nsh';
import {{Button, DropdownMenu, DropdownMenuItem, DropdownMenuSubMenu}} from 'astryx-nsh/native';
mount(()=>{{
  const selected=signal(false), header=signal(0);
  return View({{children:[
    DropdownMenu({{button:{{label:'Open hierarchy'}},header:Button({{label:'Hierarchy header',onClick:()=>header.set(header()+1)}}),footer:Text({{get children(){{return `Header activations ${{header()}}`;}}}}),children:[
      DropdownMenuSubMenu({{label:Text({{children:'More actions'}}),menuDataTestId:'nested-panel',presentation:'{presentation}',delay:120,hideDelay:80,children:[
        DropdownMenuItem({{label:Text({{children:'Nested action'}}),hasCloseOnSelect:false,onClick:()=>selected.set(true)}})
      ]}}),
      DropdownMenuItem({{label:Text({{children:'Other action'}})}})
    ]}}),
    Text({{get children(){{return selected()?'Nested selected':'Nested waiting';}}}})
  ]}});
}});
"#
        )
    };
    for presentation in ["flyout", "drill-in"] {
        let mut app = start(&source(presentation), false)?;
        app.wait_for("Open hierarchy")?;
        app.press("Open hierarchy")?;
        app.wait_for("More actions")?;
        assert!(!app.screen().shows("id:nested-panel"));
        if presentation == "flyout" {
            app.hover("More actions")?;
            app.wait(Duration::from_millis(60))?;
            assert!(!app.screen().shows("Nested action"));
            app.wait(Duration::from_millis(80))?;
        } else {
            app.press_key("down")?;
            app.press_key("right")?;
        }
        app.wait_for("Nested action")?;
        app.wait_for("id:nested-panel >> text:Nested action")?;
        assert_eq!(
            app.screen()
                .accessibility(Some("id:nested-panel"))?
                .unwrap()
                .role,
            Some(nsh_core::AccessibilityRole::Menu)
        );
        if presentation == "drill-in" {
            app.wait_for("Back")?;
            app.wait(Duration::from_millis(300))?;
            assert!(app.screen().shows("Nested action"));
        }
        app.press("Nested action")?;
        app.wait_for("Nested selected")?;
        if presentation == "flyout" {
            app.press_key("shift+tab")?;
            app.wait_for_gone("Nested action", Duration::from_secs(2))?;
            assert!(app.screen().shows("More actions"));
            app.press_key("return")?;
            app.wait_for("Header activations 1")?;
            app.press("More actions")?;
            app.wait_for("Nested action")?;
            app.press("Nested action")?;
        }
        app.press_key("left")?;
        app.wait_for_gone("id:nested-panel", Duration::from_secs(2))?;
        app.wait_for_gone("Nested action", Duration::from_secs(2))?;
        assert!(
            app.screen().shows("More actions"),
            "{presentation}: Left returns to the parent: {:?}",
            app.screen().texts()
        );
        app.press_key("right")?;
        app.wait_for("Nested action")?;
        app.press_key("escape")?;
        app.wait_for_gone("Nested action", Duration::from_secs(2))?;
        assert!(
            app.screen().shows("More actions"),
            "{presentation}: Escape returns to the parent: {:?}",
            app.screen().texts()
        );
        app.press_key("escape")?;
        app.wait_for_gone("More actions", Duration::from_secs(2))?;
    }
    Ok(())
}

#[test]
fn dropdown_menu_opens_on_pointer_down_and_activates_on_drag_release() -> Result<(), String> {
    let source = r#"
import {mount, View, Text, signal} from 'nsh';
import {DropdownMenu, DropdownMenuItem} from 'astryx-nsh/native';
mount(() => {
  const open = signal(false);
  const picked = signal('None');
  const actions = [
    DropdownMenuItem({label: 'Rename', onClick: () => picked.set('Rename')}),
    DropdownMenuItem({label: 'Archive', onClick: () => picked.set('Archive')})
  ];
  return View({style: {padding: 40}, children: [
    DropdownMenu({
      button: {label: 'Project actions'},
      get isMenuOpen() { return open(); },
      onOpenChange: next => open.set(next),
      children: actions
    }),
    Text({get children() { return `Picked ${picked()}`; }})
  ]});
});
"#;
    let mut app = start(source, false)?;
    app.wait_for("Project actions")?;
    app.drag_and_hold(
        "Project actions",
        nsh_core::geometry::point(nsh_core::geometry::px(0.), nsh_core::geometry::px(50.)),
        nsh_testing::DragOptions::default(),
    )?;
    app.wait_for("Rename")?;
    app.hover("Rename")?;
    let rename_id = app.screen().id("role:menuitem[Rename]")?;
    app.engine().control().dispatch_event(
        rename_id,
        nsh_core::EventKind::MouseUp,
        nsh_core::EventPayload::Mouse(nsh_core::MouseEvent::released(
            nsh_core::geometry::point(nsh_core::geometry::px(10.), nsh_core::geometry::px(10.)),
            nsh_core::geometry::point(nsh_core::geometry::px(50.), nsh_core::geometry::px(90.)),
            Default::default(),
            nsh_core::MouseButton::Left,
        )),
    );
    app.drop_held()?;
    app.wait_for("Picked Rename")?;
    app.wait_for_gone("Rename", Duration::from_secs(2))
}

#[test]
fn breadcrumb_item_dropdown_menu_anchors_to_trigger_across_open_close_cycles()
-> Result<(), String> {
    let source = r#"
import {mount, View, Text, signal} from 'nsh';
import {Breadcrumbs, BreadcrumbItem, DropdownMenuItem} from 'astryx-nsh/native';
mount(() => {
  const picked = signal('None');
  return View({style: {paddingLeft: 180, paddingTop: 120, gap: 16}, children: [
    Breadcrumbs({children: [
      BreadcrumbItem({href: '/home', children: 'Home'}),
      BreadcrumbItem({
        menu: [
          DropdownMenuItem({label: 'Overview', onClick: () => picked.set('Overview')}),
          DropdownMenuItem({label: 'Settings', onClick: () => picked.set('Settings')}),
        ],
        children: 'Workspace'
      }),
      BreadcrumbItem({children: 'Details'})
    ]}),
    Text({get children() { return `Picked ${picked()}`; }})
  ]});
});
"#;
    let mut app = start(source, false)?;
    app.wait_for("Workspace")?;
    let trigger_layout = app
        .screen()
        .layout("role:button[Workspace]")?
        .ok_or_else(|| "missing Workspace breadcrumb trigger layout".to_owned())?;
    assert!(
        trigger_layout.bounds.origin.x.0 >= 180.0 && trigger_layout.bounds.origin.y.0 >= 120.0,
        "expected offset breadcrumb trigger, got {:?}",
        trigger_layout.bounds
    );

    app.press("Workspace")?;
    app.wait_for("Overview")?;
    let menu_layout = app
        .screen()
        .layout("role:menu")?
        .ok_or_else(|| "missing breadcrumb dropdown menu layout".to_owned())?;
    assert!(
        (menu_layout.bounds.origin.x.0 - trigger_layout.bounds.origin.x.0).abs() < 12.0,
        "breadcrumb menu x {:?} did not align with trigger {:?}",
        menu_layout.bounds,
        trigger_layout.bounds
    );
    assert!(
        menu_layout.bounds.origin.y.0 >= trigger_layout.bounds.bottom().0,
        "breadcrumb menu y {:?} should sit below trigger {:?}",
        menu_layout.bounds,
        trigger_layout.bounds
    );

    app.press_key("escape")?;
    app.wait_for_gone("Overview", Duration::from_secs(2))?;

    app.press("Workspace")?;
    app.wait_for("Settings")?;
    let reopen_layout = app
        .screen()
        .layout("role:menu")?
        .ok_or_else(|| "missing reopened breadcrumb dropdown menu layout".to_owned())?;
    assert!(
        (reopen_layout.bounds.origin.x.0 - menu_layout.bounds.origin.x.0).abs() < 2.0
            && (reopen_layout.bounds.origin.y.0 - menu_layout.bounds.origin.y.0).abs() < 2.0,
        "reopened breadcrumb menu drifted from {:?} to {:?}",
        menu_layout.bounds,
        reopen_layout.bounds
    );
    app.press("Settings")?;
    app.wait_for("Picked Settings")?;
    app.wait_for_gone("Settings", Duration::from_secs(2))
}

#[test]
fn menu_surface_updates_max_height_reactively_while_open() -> Result<(), String> {
    let mut app = start(
        r#"
import {mount, View, Text, signal} from 'nsh';
import {DropdownMenu} from 'astryx-nsh/native';
mount(() => {
  const maxH = signal(300);
  const items = Array.from({length: 15}, (_, i) => ({
    label: `Item ${i + 1}`,
    hasCloseOnSelect: false,
    onClick: () => maxH.set(120),
  }));
  return View({
    style: { width: 800, height: 600, padding: 20, gap: 12 },
    children: [
      DropdownMenu({
        button: { label: 'OpenMenu' },
        get menuMaxHeight() { return maxH(); },
        items,
      }),
      Text({ get children() { return `maxH=${maxH()}`; } }),
    ],
  });
});
"#,
        false,
    )?;
    app.wait_for("OpenMenu")?;
    app.press("OpenMenu")?;
    app.wait_for("Item 1")?;
    let before = app
        .screen()
        .layout("role:menu")?
        .ok_or("missing open role:menu")?;

    app.press("Item 1")?;
    app.wait_for("maxH=120")?;
    let after = app
        .screen()
        .layout("role:menu")?
        .ok_or("missing menu after shrink")?;

    assert!(
        after.bounds.size.height.0 <= 130.0,
        "expected menuMaxHeight 300 -> 120 to shrink role:menu height <= 130, got {} (was {})",
        after.bounds.size.height.0,
        before.bounds.size.height.0
    );
    Ok(())
}

#[test]
fn drill_in_submenu_uncovers_parent_and_restores_focus_on_close() -> Result<(), String> {
    let source = r#"
import {mount, View} from 'nsh';
import {DropdownMenu, DropdownMenuItem, DropdownMenuSubMenu} from 'astryx-nsh/native';
mount(() => View({
  style: { width: 390, height: 700, padding: 16 },
  children: [
    DropdownMenu({
      button: { label: 'Actions' },
      children: [
        DropdownMenuSubMenu({
          label: 'More options',
          presentation: 'drill-in',
          children: [
            DropdownMenuItem({ label: 'Sub leaf' }),
          ],
        }),
        DropdownMenuItem({ label: 'Root sibling' }),
      ],
    }),
  ],
}));
"#;
    let mut app = start(source, false)?;
    app.wait_for("Actions")?;
    app.press("Actions")?;
    app.wait_for("More options")?;

    app.press("More options")?;
    app.wait_for("Sub leaf")?;

    app.press_key("escape")?;
    assert!(
        app.screen().shows("Root sibling") && app.screen().shows("More options"),
        "expected parent menu items to uncover immediately on Escape, got {:?}",
        app.screen().texts()
    );
    app.wait_for_gone("Sub leaf", Duration::from_secs(2))?;

    app.press_key("right")?;
    app.wait_for("Sub leaf")?;
    app.press_key("left")?;
    assert!(
        app.screen().shows("Root sibling") && app.screen().shows("More options"),
        "expected parent menu items to uncover immediately on ArrowLeft, got {:?}",
        app.screen().texts()
    );
    app.wait_for_gone("Sub leaf", Duration::from_secs(2))?;
    Ok(())
}
