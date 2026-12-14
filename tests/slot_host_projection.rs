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

fn start_desktop(source: &str) -> Result<Headless, String> {
    let mut config = EngineConfig::new(Bundle::source(source.to_owned()));
    config.environment.os = Os::MacOs;
    config.environment.idiom = Idiom::Desktop;
    config.ui_sets = vec![astryx_nsh::registry()];
    Headless::start(config)
        .map_err(|error| format!("start desktop TSX slot projection test: {error}"))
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
import {Avatar, AvatarStatusDot} from 'astryx-nsh/native';
mount(() => View({children: [
  Avatar({
    name: 'Ada Lovelace',
    size: 'lg',
    status: AvatarStatusDot({
      label: 'Online',
      icon: Text({children: 'DOT_ICON'}),
    }),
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
    let mut app = start_desktop(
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
    { id: 'doc-1', label: 'Architecture', auxiliaryData: { group: 'Recent' }, element: sharedRow },
    { id: 'doc-1', label: 'Architecture', auxiliaryData: { group: 'All documents' }, element: sharedRow },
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
"#,
    )?;

    app.wait_for("Open grouped typeahead")?;
    app.press("Open grouped typeahead")?;
    app.wait_for("Recent")?;
    app.wait_for("All documents")?;
    app.wait_for("GROUPED_ROW_1")?;
    assert_eq!(app.screen().count("role:listbox >> role:group")?, 2);
    assert_eq!(app.screen().count("role:option")?, 2);
    app.wait_for_within("GROUPED_ROW_2", Duration::from_secs(1))?;
    app.wait_for_within("GroupedRowMounts:2", Duration::from_secs(1))?;
    Ok(())
}

#[test]
fn tokenizer_multi_select_preserves_surviving_item_element_mounts_and_state() -> Result<(), String>
{
    let mut app = start_desktop(
        r#"
import {mount, signal, cleanup, View, Text} from 'nsh';
import {Button, Tokenizer} from 'astryx-nsh/native';
mount(() => {
  const handle = {current: null};
  const selected = signal([]);
  const counts = {
    Alpha: {mounts: signal(0), disposed: signal(0)},
    Beta: {mounts: signal(0), disposed: signal(0)},
    Gamma: {mounts: signal(0), disposed: signal(0)},
  };
  function makeRow(name) {
    let localSeq = 0;
    return () => {
      const inst = ++localSeq;
      const hovered = signal(false);
      counts[name].mounts.update(n => n + 1);
      cleanup(() => counts[name].disposed.update(n => n + 1));
      return View({
        onMouseEnter: () => hovered.set(true),
        children: [
          Text({get children() { return `${name}_INST_${inst}_PIN_${hovered()}`; }}),
        ],
      });
    };
  }
  const entries = [
    { id: 'alpha', label: 'Alpha', element: makeRow('Alpha') },
    { id: 'beta', label: 'Beta', element: makeRow('Beta') },
    { id: 'gamma', label: 'Gamma', element: makeRow('Gamma') },
  ];
  const source = {
    bootstrap: () => entries,
    search: () => entries,
  };
  return View({children: [
    Button({label: 'Open tokenizer', onClick: () => handle.current.open()}),
    Text({get children() {
      return `Alpha:${counts.Alpha.mounts()}/${counts.Alpha.disposed()} Beta:${counts.Beta.mounts()}/${counts.Beta.disposed()} Gamma:${counts.Gamma.mounts()}/${counts.Gamma.disposed()}`;
    }}),
    Tokenizer({
      label: 'Assignees',
      get value() { return selected(); },
      onChange: (items) => selected.set(items),
      searchSource: source,
      handleRef: handle,
      hasEntriesOnFocus: true,
      presentation: 'popover',
      debounceMs: 0,
    }),
  ]});
});
"#,
    )?;

    app.wait_for("Open tokenizer")?;
    app.press("Open tokenizer")?;
    app.wait_for("Alpha_INST_1_PIN_false")?;
    app.wait_for("Beta_INST_1_PIN_false")?;
    app.wait_for("Gamma_INST_1_PIN_false")?;
    app.wait_for("Alpha:1/0 Beta:1/0 Gamma:1/0")?;

    app.hover("Beta_INST_1_PIN_false")?;
    app.wait_for("Beta_INST_1_PIN_true")?;

    app.press("Alpha_INST_1_PIN_false")?;
    app.wait_for_gone("Alpha_INST_1_PIN_false", Duration::from_secs(2))?;
    assert!(
        app.screen().shows("Alpha:1/1 Beta:1/0 Gamma:1/0")
            && app.screen().shows("Beta_INST_1_PIN_true")
            && app.screen().shows("Gamma_INST_1_PIN_false"),
        "surviving Tokenizer rows must not remount or lose state; screen was:\n{:?}",
        app.screen().texts()
    );
    Ok(())
}

#[test]
fn typeahead_progressive_search_preserves_surviving_item_element_mounts() -> Result<(), String> {
    let mut app = start_desktop(
        r#"
import {mount, signal, cleanup, View, Text} from 'nsh';
import {Typeahead} from 'astryx-nsh/native';
mount(() => {
  const betaMounts = signal(0);
  const betaDisposed = signal(0);
  let seq = 0;
  let finishStream = null;
  const betaRow = () => {
    const inst = ++seq;
    const hovered = signal(false);
    betaMounts.update(n => n + 1);
    cleanup(() => betaDisposed.update(n => n + 1));
    return View({
      onMouseEnter: () => hovered.set(true),
      children: [Text({get children() { return `BETA_STREAM_INST_${inst}_PIN_${hovered()}`; }})],
    });
  };
  const alphaRow = () => Text({children: 'ALPHA_STREAM_FINAL'});
  const betaItem = { id: 'beta', label: 'Beta', auxiliaryData: { group: 'Members' }, element: betaRow };
  const alphaItem = { id: 'alpha', label: 'Alpha', element: alphaRow };
  const source = {
    bootstrap: () => [],
    search(query, context) {
      context.update([betaItem]);
      return new Promise(resolve => {
        finishStream = () => resolve([betaItem, alphaItem]);
      });
    },
  };
  return View({children: [
    View({onMouseEnter: () => finishStream && finishStream(), children: [Text({children: 'Finish stream'})]}),
    Text({get children() { return `BetaStream:${betaMounts()}/${betaDisposed()}`; }}),
    Typeahead({label: 'Directory', searchSource: source, debounceMs: 0}),
  ]});
});
"#,
    )?;

    app.wait_for("Directory")?;
    app.type_text("Directory", "a")?;
    app.wait_for("BETA_STREAM_INST_1_PIN_false")?;
    app.wait_for("BetaStream:1/0")?;

    app.hover("BETA_STREAM_INST_1_PIN_false")?;
    app.wait_for("BETA_STREAM_INST_1_PIN_true")?;

    app.hover("Finish stream")?;
    app.wait_for("ALPHA_STREAM_FINAL")?;
    assert!(
        app.screen().shows("BetaStream:1/0") && app.screen().shows("BETA_STREAM_INST_1_PIN_true"),
        "progressive search must not remount surviving rows; screen was:\n{:?}",
        app.screen().texts()
    );
    Ok(())
}

#[test]
fn grouped_repeated_item_id_index_shift_does_not_steal_instance_across_groups() -> Result<(), String>
{
    let mut app = start_desktop(
        r#"
import {mount, signal, cleanup, View, Text} from 'nsh';
import {Typeahead} from 'astryx-nsh/native';
mount(() => {
  let seq = 0;
  let finishStream = null;
  const mounts = signal(0);
  const disposed = signal(0);
  const sharedDocRow = () => {
    const inst = ++seq;
    const starred = signal(false);
    mounts.update(n => n + 1);
    cleanup(() => disposed.update(n => n + 1));
    return View({
      onMouseEnter: () => starred.set(true),
      children: [
        Text({get children() { return `DOC_INST_${inst}_STAR_${starred()}`; }}),
      ],
    });
  };
  const pinnedIntro = {
    id: 'doc-0',
    label: 'Intro',
    auxiliaryData: { group: 'Pinned' },
    element: () => Text({children: 'PINNED_INTRO_ROW'}),
  };
  const recentArch = {
    id: 'doc-1',
    label: 'Architecture',
    auxiliaryData: { group: 'Recent' },
    element: sharedDocRow,
  };
  const allArch = {
    id: 'doc-1',
    label: 'Architecture',
    auxiliaryData: { group: 'All documents' },
    element: sharedDocRow,
  };
  const source = {
    bootstrap: () => [],
    search(query, context) {
      context.update([pinnedIntro, recentArch, allArch]);
      return new Promise(resolve => {
        finishStream = () => resolve([recentArch, allArch]);
      });
    },
  };
  return View({children: [
    View({onMouseEnter: () => finishStream && finishStream(), children: [Text({children: 'Settle grouped stream'})]}),
    Text({get children() { return `DocLifecycle:${mounts()}/${disposed()}`; }}),
    Typeahead({label: 'Find doc', searchSource: source, debounceMs: 0}),
  ]});
});
"#,
    )?;

    app.wait_for("Find doc")?;
    app.type_text("Find doc", "arch")?;
    app.wait_for("PINNED_INTRO_ROW")?;
    app.wait_for("DOC_INST_1_STAR_false")?;
    app.wait_for("DOC_INST_2_STAR_false")?;
    app.wait_for("DocLifecycle:2/0")?;

    let recent_y_before = app.screen().layout("text:Recent")?.unwrap().bounds.origin.y;
    let all_y_before = app
        .screen()
        .layout("text:All documents")?
        .unwrap()
        .bounds
        .origin
        .y;
    let inst1_y_before = app
        .screen()
        .layout("text:DOC_INST_1_STAR_false")?
        .unwrap()
        .bounds
        .origin
        .y;
    let recent_inst = if inst1_y_before > recent_y_before && inst1_y_before < all_y_before {
        1
    } else {
        2
    };

    app.hover(&format!("DOC_INST_{recent_inst}_STAR_false"))?;
    let starred_marker = format!("DOC_INST_{recent_inst}_STAR_true");
    app.wait_for(&starred_marker)?;

    app.hover("Settle grouped stream")?;
    app.wait_for_gone("PINNED_INTRO_ROW", Duration::from_secs(2))?;

    let recent_y_after = app.screen().layout("text:Recent")?.unwrap().bounds.origin.y;
    let all_y_after = app
        .screen()
        .layout("text:All documents")?
        .unwrap()
        .bounds
        .origin
        .y;
    let starred_layout = app.screen().layout(&format!("text:{starred_marker}"))?;
    assert!(
        starred_layout.is_some(),
        "Recent group's starred instance ({starred_marker}) disappeared; screen:\n{:?}",
        app.screen().texts()
    );
    let starred_y_after = starred_layout.unwrap().bounds.origin.y;
    assert!(
        starred_y_after > recent_y_after && starred_y_after < all_y_after,
        "All documents group (y={all_y_after:?}) stole Recent group's (y={recent_y_after:?}) instance {starred_marker} (y={starred_y_after:?}); screen:\n{:?}",
        app.screen().texts()
    );
    assert!(
        app.screen().shows("DocLifecycle:2/0"),
        "surviving grouped instances must not remount or dispose; screen:\n{:?}",
        app.screen().texts()
    );
    Ok(())
}
