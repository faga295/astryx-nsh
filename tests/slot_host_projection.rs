#![cfg(not(target_arch = "wasm32"))]

use nsh_core::platform::{Idiom, Os};
use nsh_engine::{Bundle, EngineConfig};
use nsh_testing::Headless;
use std::time::Duration;

fn start(source: &str) -> Result<Headless, String> {
    let mut config = EngineConfig::new(Bundle::source(source.to_owned()));
    config.environment.os = Os::Android;
    config.environment.idiom = Idiom::Phone;
    config.ui_sets = vec![astryx_nsh::registry()];
    Headless::start(config).map_err(|error| format!("start TSX slot projection test: {error}"))
}

#[test]
fn table_selection_toolbar_projects_start_and_center_tsx_slots_with_reactivity()
-> Result<(), String> {
    let mut app = start(
        r#"
import {mount, signal, cleanup, View, Text} from 'nsh';
import {Button, TableSelectionToolbar} from 'astryx-nsh/native';
mount(() => {
  const hasSelection = signal(true);
  const selectedCount = signal(3);
  const label = signal('Bulk actions');
  const replaced = signal(false);
  const made = signal(0);
  const disposed = signal(0);

  function makeAction(name) {
    return () => {
      made.update(n => n + 1);
      const clicks = signal(0);
      cleanup(() => disposed.update(n => n + 1));
      return View({children: [
        Button({label: name, variant: 'ghost', onClick: () => clicks.update(n => n + 1)}),
        Text({get children() { return `${name}:${clicks()}`; }})
      ]});
    };
  }

  const first = makeAction('Archive');
  const second = makeAction('Export');
  const centerNode = Text({children: 'Center filter'});

  return View({children: [
    Button({label: 'Rename bar', onClick: () => label.set('Updated actions')}),
    Button({label: 'Swap start', onClick: () => replaced.set(true)}),
    Button({label: 'Toggle selection', onClick: () => hasSelection.update(v => !v)}),
    TableSelectionToolbar({
      get selection() {
        return {
          selectedCount: selectedCount(),
          hasSelection: hasSelection(),
          clearSelection: () => hasSelection.set(false),
        };
      },
      get label() { return label(); },
      get startContent() { return replaced() ? second : first; },
      centerContent: centerNode,
    }),
    Text({get children() { return `Made:${made()} Disposed:${disposed()}`; }})
  ]});
});
"#,
    )?;

    app.wait_for("3 selected")?;
    app.wait_for("Unselect All")?;
    app.wait_for("Archive")?;
    app.wait_for("Center filter")?;
    app.wait_for("Made:1 Disposed:0")?;

    app.press("Archive")?;
    app.wait_for("Archive:1")?;

    app.press("Rename bar")?;
    app.wait_for("Archive:1")?;
    assert!(
        app.screen().shows("Made:1 Disposed:0"),
        "updating unrelated toolbar props must not remount projected startContent"
    );

    app.press("Swap start")?;
    app.wait_for("Export")?;
    app.wait_for("Made:2 Disposed:1")?;
    app.wait_for_gone("Archive", Duration::from_secs(2))?;

    app.press("Toggle selection")?;
    app.wait_for("Made:2 Disposed:2")?;
    app.wait_for_gone("Export", Duration::from_secs(2))?;
    app.wait_for_gone("Center filter", Duration::from_secs(2))?;

    app.press("Toggle selection")?;
    app.wait_for("Export")?;
    app.wait_for("Center filter")?;
    app.wait_for("Made:3 Disposed:2")?;
    Ok(())
}

#[test]
fn drawer_header_projects_title_subtitle_start_and_end_tsx_slots() -> Result<(), String> {
    let mut app = start(
        r#"
import {mount, signal, View, Text} from 'nsh';
import {Button, DrawerHeader} from 'astryx-nsh/native';
mount(() => {
  const startClicks = signal(0);
  const endClicks = signal(0);
  return View({children: [
    DrawerHeader({
      title: Text({children: 'Drawer JSX Title'}),
      subtitle: Text({children: 'Drawer JSX Subtitle'}),
      startContent: Button({label: 'Drawer Start Action', onClick: () => startClicks.update(n => n + 1)}),
      endContent: Button({label: 'Drawer End Action', onClick: () => endClicks.update(n => n + 1)}),
    }),
    Text({get children() { return `Clicks:${startClicks()}/${endClicks()}`; }})
  ]});
});
"#,
    )?;

    app.wait_for("Drawer JSX Title")?;
    app.wait_for("Drawer JSX Subtitle")?;
    app.wait_for("Drawer Start Action")?;
    app.wait_for("Drawer End Action")?;

    app.press("Drawer Start Action")?;
    app.press("Drawer End Action")?;
    app.wait_for("Clicks:1/1")?;
    Ok(())
}

#[test]
fn checkbox_list_item_projects_label_description_and_end_content_tsx_slots() -> Result<(), String> {
    let mut app = start(
        r#"
import {mount, signal, View, Text} from 'nsh';
import {Button, CheckboxListItem} from 'astryx-nsh/native';
mount(() => {
  const clicks = signal(0);
  return View({children: [
    CheckboxListItem({
      label: Text({children: 'Rich Item Label'}),
      description: Text({children: 'Rich Item Desc'}),
      endContent: Button({label: 'Row Action', onClick: () => clicks.update(n => n + 1)}),
    }),
    Text({get children() { return `ActionClicks:${clicks()}`; }})
  ]});
});
"#,
    )?;

    app.wait_for("Rich Item Label")?;
    app.wait_for("Rich Item Desc")?;
    app.wait_for("Row Action")?;

    app.press("Row Action")?;
    app.wait_for("ActionClicks:1")?;
    Ok(())
}

#[test]
fn avatar_status_dot_projects_icon_tsx_slot() -> Result<(), String> {
    let mut app = start(
        r#"
import {mount, View, Text} from 'nsh';
import {AvatarStatusDot} from 'astryx-nsh/native';
mount(() => View({children: [
  AvatarStatusDot({
    label: 'Online',
    icon: Text({children: 'DOT_ICON'}),
  })
]}));
"#,
    )?;

    app.wait_for("DOT_ICON")?;
    Ok(())
}

#[test]
fn more_menu_projects_trigger_icon_and_option_tsx_slots() -> Result<(), String> {
    let mut app = start(
        r#"
import {mount, View, Text} from 'nsh';
import {MoreMenu} from 'astryx-nsh/native';
mount(() => View({children: [
  MoreMenu({
    label: 'More actions',
    icon: Text({children: 'MENU_TRIGGER_ICON'}),
    items: [
      {
        id: 'edit',
        label: Text({children: 'JSX Item Label'}),
        description: Text({children: 'JSX Item Desc'}),
        icon: Text({children: 'ITEM_ICON'}),
        endContent: Text({children: 'ITEM_END'}),
      }
    ],
  })
]}));
"#,
    )?;

    app.wait_for("MENU_TRIGGER_ICON")?;
    app.press("More actions")?;
    app.wait_for("JSX Item Label")?;
    app.wait_for("JSX Item Desc")?;
    app.wait_for("ITEM_ICON")?;
    app.wait_for("ITEM_END")?;
    Ok(())
}

#[test]
fn multi_selector_projects_option_icon_description_and_action_tsx_slots() -> Result<(), String> {
    let mut app = start(
        r#"
import {mount, signal, View, Text} from 'nsh';
import {MultiSelector} from 'astryx-nsh/native';
mount(() => {
  const iconMounts = signal(0);
  const sharedIcon = () => {
    iconMounts.update(n => n + 1);
    return Text({children: 'SHARED_OPT_ICON'});
  };
  return View({children: [
    MultiSelector({
      label: 'Tags',
      isDefaultOpen: true,
      options: [
        {
          value: 'alpha',
          label: 'Alpha',
          icon: sharedIcon,
          description: Text({children: 'Alpha JSX Desc'}),
          action: Text({children: 'Alpha JSX Action'}),
        },
        {
          value: 'beta',
          label: 'Beta',
          icon: sharedIcon,
          description: Text({children: 'Beta JSX Desc'}),
          action: Text({children: 'Beta JSX Action'}),
        },
      ],
    }),
    Text({get children() { return `IconMounts:${iconMounts()}`; }})
  ]});
});
"#,
    )?;

    app.wait_for("Alpha JSX Desc")?;
    app.wait_for("Alpha JSX Action")?;
    app.wait_for("Beta JSX Desc")?;
    app.wait_for("Beta JSX Action")?;
    app.wait_for("SHARED_OPT_ICON")?;
    app.wait_for("IconMounts:2")?;
    Ok(())
}

#[test]
fn tab_menu_projects_option_icon_tsx_slot() -> Result<(), String> {
    let mut app = start(
        r#"
import {mount, signal, View, Text} from 'nsh';
import {TabList, TabMenu} from 'astryx-nsh/native';
mount(() => {
  const value = signal('one');
  return View({children: [
    TabList({
      get value() { return value(); },
      onChange: next => value.set(next),
      children: [
        TabMenu({
          label: 'More tabs',
          options: [
            { value: 'one', label: 'Tab One', icon: Text({children: 'TAB_ICON_1'}) },
            { value: 'two', label: 'Tab Two', icon: Text({children: 'TAB_ICON_2'}) },
          ],
        })
      ]
    })
  ]});
});
"#,
    )?;

    app.wait_for("Tab One")?;
    app.press("Tab One")?;
    app.wait_for("TAB_ICON_1")?;
    app.wait_for("TAB_ICON_2")?;
    Ok(())
}

#[test]
fn breadcrumb_item_projects_menu_tsx_content_and_items() -> Result<(), String> {
    let mut app = start(
        r#"
import {mount, View, Text} from 'nsh';
import {Breadcrumbs, BreadcrumbItem, DropdownMenuItem} from 'astryx-nsh/native';
mount(() => View({children: [
  Breadcrumbs({
    children: [
      BreadcrumbItem({
        children: 'Crumb Menu',
        menu: DropdownMenuItem({label: 'Crumb JSX Child'}),
      }),
      BreadcrumbItem({
        children: 'Crumb Items',
        menu: [{
          id: 'jump',
          label: Text({children: 'Jump JSX Label'}),
          endContent: Text({children: 'Jump JSX End'}),
        }],
      }),
    ]
  })
]}));
"#,
    )?;

    app.wait_for("Crumb Menu")?;
    app.press("Crumb Menu")?;
    app.wait_for("Crumb JSX Child")?;
    app.press("Crumb Items")?;
    app.wait_for("Jump JSX Label")?;
    app.wait_for("Jump JSX End")?;
    Ok(())
}

#[test]
fn typeahead_projects_item_element_tsx_slot() -> Result<(), String> {
    let mut config = EngineConfig::new(Bundle::source(
        r#"
import {mount, View, Text} from 'nsh';
import {Button, Typeahead} from 'astryx-nsh/native';
mount(() => {
  const handle = {current: null};
  const source = {
    bootstrap: () => [{
      id: 'item-1',
      label: 'Alpha',
      element: Text({children: 'CUSTOM_TYPEAHEAD_ELEMENT'}),
    }],
    search: () => [{
      id: 'item-1',
      label: 'Alpha',
      element: Text({children: 'CUSTOM_TYPEAHEAD_ELEMENT'}),
    }],
  };
  return View({children: [
    Typeahead({label: 'Find item', searchSource: source, handleRef: handle, hasEntriesOnFocus: true, debounceMs: 0}),
    Button({label: 'Open typeahead', onClick: () => handle.current.open()}),
  ]});
});
"#
        .to_owned(),
    ));
    config.environment.os = Os::MacOs;
    config.environment.idiom = Idiom::Desktop;
    config.ui_sets = vec![astryx_nsh::registry()];
    let mut app = Headless::start(config)
        .map_err(|error| format!("start Typeahead slot projection test: {error}"))?;

    app.wait_for("Open typeahead")?;
    app.press("Open typeahead")?;
    app.wait_for("CUSTOM_TYPEAHEAD_ELEMENT")?;
    Ok(())
}

#[test]
fn chat_tokenized_text_projects_badge_label_and_icon_tsx_slots() -> Result<(), String> {
    let mut app = start(
        r#"
import {mount, signal, View, Text} from 'nsh';
import {ChatTokenizedText} from 'astryx-nsh/native';
mount(() => {
  const mounts = signal(0);
  const label = () => {
    mounts.update(n => n + 1);
    return Text({children: 'Alice Badge'});
  };
  return View({children: [
    ChatTokenizedText({
      children: 'Hello @alice and @alice',
      tokens: [
        {
          value: '@alice',
          label,
          icon: Text({children: 'ALICE_ICON'}),
        }
      ]
    }),
    Text({get children() { return `BadgeMounts:${mounts()}`; }})
  ]});
});
"#,
    )?;

    app.wait_for("Alice Badge")?;
    app.wait_for("ALICE_ICON")?;
    app.wait_for("BadgeMounts:2")?;
    Ok(())
}

#[test]
fn table_selection_toolbar_rust_slots_and_non_visible_center_still_work() -> Result<(), String> {
    use astryx_nsh::{
        ButtonVariant, NodeContent, TableSelectionState, button, table_selection_toolbar,
    };
    use nsh_core::prelude::*;
    use nsh_testing::windowed_root;

    #[component]
    fn RustToolbarScene() -> impl IntoElement {
        table_selection_toolbar()
            .selection(TableSelectionState {
                selected_count: 2,
                has_selection: true,
                ..Default::default()
            })
            .start_content(Some(NodeContent::new(|| {
                button("Rust Archive").variant(ButtonVariant::Ghost)
            })))
            .center_content(Some(NodeContent::Bool(false)))
    }

    let mut app = Headless::start(EngineConfig::new(windowed_root::<RustToolbarScene>()))
        .map_err(|error| format!("start Rust toolbar scene: {error}"))?;
    app.wait_for("2 selected")?;
    app.wait_for("Rust Archive")?;
    app.wait_for("Unselect All")?;
    Ok(())
}

#[test]
fn breadcrumb_item_jsx_children_and_jsx_menu_do_not_collide_on_slot_key() -> Result<(), String> {
    let mut app = start(
        r#"
import {mount, signal, View, Text} from 'nsh';
import {Breadcrumbs, BreadcrumbItem, DropdownMenuItem} from 'astryx-nsh/native';
mount(() => {
  const mounts = signal(0);
  let seq = 0;
  const sharedBadge = () => {
    const id = ++seq;
    mounts.update(n => n + 1);
    return Text({children: `CRUMB_BADGE_${id}`});
  };
  return View({children: [
    Breadcrumbs({
      children: [
        BreadcrumbItem({
          children: [sharedBadge, 'Current Crumb'],
          menu: [sharedBadge, DropdownMenuItem({label: 'Sibling Crumb'})],
        }),
      ]
    }),
    Text({get children() { return `CrumbBadgeMounts:${mounts()}`; }})
  ]});
});
"#,
    )?;

    app.wait_for("Current Crumb")?;
    app.wait_for("CRUMB_BADGE_1")?;
    app.wait_for("CrumbBadgeMounts:1")?;

    app.press("Current Crumb")?;
    app.wait_for("Sibling Crumb")?;
    app.wait_for_within("CRUMB_BADGE_1", Duration::from_secs(1))?;
    app.wait_for_within("CRUMB_BADGE_2", Duration::from_secs(1))?;
    app.wait_for_within("CrumbBadgeMounts:2", Duration::from_secs(1))?;
    Ok(())
}

#[test]
fn typeahead_grouped_results_with_repeated_item_id_do_not_collide_on_element_tsx_slot()
-> Result<(), String> {
    let mut config = EngineConfig::new(Bundle::source(
        r#"
import {mount, signal, View, Text} from 'nsh';
import {Button, Typeahead} from 'astryx-nsh/native';
mount(() => {
  const handle = {current: null};
  const mounts = signal(0);
  let seq = 0;
  const sharedRow = () => {
    const id = ++seq;
    mounts.update(n => n + 1);
    return Text({children: `GROUPED_ROW_${id}`});
  };
  const entries = [
    { id: 'doc-1', label: 'Architecture', group: 'Recent', element: sharedRow },
    { id: 'doc-1', label: 'Architecture', group: 'All documents', element: sharedRow },
  ];
  const source = {
    bootstrap: () => entries,
    search: () => entries,
  };
  return View({children: [
    Typeahead({label: 'Find doc', searchSource: source, handleRef: handle, hasEntriesOnFocus: true, debounceMs: 0}),
    Button({label: 'Open grouped typeahead', onClick: () => handle.current.open()}),
    Text({get children() { return `GroupedRowMounts:${mounts()}`; }})
  ]});
});
"#
        .to_owned(),
    ));
    config.environment.os = Os::MacOs;
    config.environment.idiom = Idiom::Desktop;
    config.ui_sets = vec![astryx_nsh::registry()];
    let mut app = Headless::start(config)
        .map_err(|error| format!("start grouped Typeahead slot projection test: {error}"))?;

    app.wait_for("Open grouped typeahead")?;
    app.press("Open grouped typeahead")?;
    app.wait_for("GROUPED_ROW_1")?;
    assert_eq!(app.screen().count("role:option")?, 2);
    app.wait_for_within("GROUPED_ROW_2", Duration::from_secs(1))?;
    app.wait_for_within("GroupedRowMounts:2", Duration::from_secs(1))?;
    Ok(())
}
