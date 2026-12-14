#![cfg(not(target_arch = "wasm32"))]

use nsh_core::{
    AccessibilityCurrent, ViewKind,
    platform::{ColorScheme, Idiom, Os},
    prelude::*,
};
use nsh_engine::{Bundle, EngineConfig};
use nsh_testing::{Headless, windowed_root};
use std::time::Duration;

fn start(source: &str, idiom: Idiom) -> Result<Headless, String> {
    let mut config = EngineConfig::new(Bundle::source(source.to_owned()));
    config.ui_sets = vec![astryx_nsh::registry()];
    config.environment.os = Os::MacOs;
    config.environment.idiom = idiom;
    Headless::start(config).map_err(|error| error.to_string())
}

fn has_canvas_descendant(app: &Headless, selector: &str) -> Result<bool, String> {
    let root = app.screen().id(selector)?;
    let nodes = app.screen().layout_nodes();
    Ok(nodes.iter().any(|node| {
        if node.kind != ViewKind::Canvas {
            return false;
        }
        let mut cursor = Some(node.id);
        while let Some(id) = cursor {
            if id == root {
                return true;
            }
            cursor = nodes
                .iter()
                .find(|candidate| candidate.id == id)
                .map(|candidate| candidate.parent)
                .filter(|&parent| parent != id && parent != 0);
        }
        false
    }))
}

#[test]
fn raw_unicode_arrows_and_symbols_use_builtin_icons() -> Result<(), String> {
    let mut app = start(
        r#"
import { mount, View } from 'nsh';
import {
  DropdownMenu, DropdownMenuItem, DropdownMenuSubMenu,
  TabList, Tab, TabMenu,
  TreeList, NumberInput, ChatToolCalls,
  RichTextEditor, RichTextEditorToolbar, Table, useTablePagination
} from 'astryx-nsh/native';
mount(() => View({style: {width: 360}, children: [
  DropdownMenu({
    label: 'Actions',
    children: [
      DropdownMenuSubMenu({
        label: 'Share',
        children: [DropdownMenuItem({label: 'Copy link'})]
      })
    ]
  }),
  View({style: {width: 180}, children: [
    TabList({
      value: 'a',
      children: [
        Tab({value: 'a', label: 'Overview section one'}),
        Tab({value: 'b', label: 'Overview section two'}),
        Tab({value: 'c', label: 'Overview section three'}),
        TabMenu({label: 'More', options: [{value: 'd', label: 'Drafts'}]})
      ]
    })
  ]}),
  TreeList({
    items: [{id: 'folder', label: 'Folder', children: [{id: 'child', label: 'File'}]}]
  }),
  NumberInput({label: 'Quantity', value: 2, min: 0, max: 10, hasNumberSteppers: true}),
  ChatToolCalls({calls: [{name: 'Search docs', resultDetail: 'Found 3 files'}]}),
  RichTextEditor({toolbar: RichTextEditorToolbar({})}),
  Table({
    label: 'Rows',
    columns: [{key: 'name', header: 'Name'}],
    data: [{id: '1', name: 'Alpha'}],
    plugins: {controls: useTablePagination({page: 1, onPageChange: () => {}, totalItems: 3, pageSize: 1})}
  })
]}));
"#,
        Idiom::Desktop,
    )?;

    for selector in [
        "role:button[Actions]",
        "role:button[More]",
        "role:button[Scroll right]",
        "role:button[Toggle children]",
        "role:button[Increment Quantity]",
        "role:button[Decrement Quantity]",
        "role:button[Undo]",
        "role:button[Redo]",
        "role:button[Go to next page]",
        "role:button[Go to previous page]",
    ] {
        app.wait_for(selector)?;
    }

    for glyph in ["⌄", "›", "‹", "▴", "▾", "▸", "↶", "↷"] {
        assert!(
            !app.screen().shows(glyph),
            "raw unicode glyph {glyph:?} leaked into rendered text"
        );
    }

    for selector in [
        "role:button[Actions]",
        "role:button[More]",
        "role:button[Scroll right]",
        "role:button[Toggle children]",
        "role:button[Increment Quantity]",
        "role:button[Decrement Quantity]",
        "role:button[Undo]",
        "role:button[Redo]",
        "role:button[Go to next page]",
        "role:button[Go to previous page]",
    ] {
        assert!(
            has_canvas_descendant(&app, selector)?,
            "expected built-in Icon SVG inside {selector}"
        );
    }

    app.press("role:button[Actions]")?;
    app.wait_for("role:menuitem[Share]")?;
    assert!(!app.screen().shows("›"));
    assert!(
        has_canvas_descendant(&app, "role:menuitem[Share]")?,
        "expected built-in Icon SVG inside DropdownMenuSubMenu row"
    );

    let mut md_app = start(
        r#"
import { mount } from 'nsh';
import { Markdown } from 'astryx-nsh/native';
const BRAND = Symbol.for('@astryxdesign/core/MarkdownPluginEntry');
const headings = Object.freeze({
  name: 'heading-links',
  apiVersion: 1,
  [BRAND]: Object.freeze({
    kind: '@astryxdesign/core/MarkdownPluginEntry',
    apiVersion: 1,
    definition: Object.freeze({
      name: 'heading-links',
      apiVersion: 1,
      transform: root => root,
      [Symbol.for('@astryxdesign/core/MarkdownHeadingLinksConfig')]: {
        headingIdPrefix: 'doc',
        permalinkBaseUrl: 'https://example.com/guide'
      }
    })
  })
});
mount(() => Markdown({children: '# One', plugins: [headings]}));
"#,
        Idiom::Desktop,
    )?;
    md_app.wait_for("role:button[Copy link to One]")?;
    assert!(!md_app.screen().shows("↗"));
    assert!(
        has_canvas_descendant(&md_app, "role:button[Copy link to One]")?,
        "expected externalLink Icon SVG inside Markdown heading permalink button"
    );

    Ok(())
}

#[test]
fn dialog_popover_and_app_shell_use_builtin_icons() -> Result<(), String> {
    let mut overlay_app = start(
        r#"
import { mount, View } from 'nsh';
import { Dialog, DialogHeader, Popover, Button } from 'astryx-nsh/native';
mount(() => View({children: [
  Dialog({
    isOpen: true,
    onOpenChange: () => {},
    children: DialogHeader({title: 'Confirm', onOpenChange: () => {}})
  }),
  Popover({
    isOpen: true,
    hasCloseButton: true,
    trigger: Button({label: 'Info'}),
    content: Button({label: 'Inside'})
  })
]}));
"#,
        Idiom::Desktop,
    )?;
    overlay_app.wait_for("role:button[Close dialog]")?;
    overlay_app.wait_for("role:button[Close popover]")?;
    assert!(!overlay_app.screen().shows("×"));
    assert!(has_canvas_descendant(&overlay_app, "role:button[Close dialog]")?);
    assert!(has_canvas_descendant(&overlay_app, "role:button[Close popover]")?);

    let mut shell_app = start(
        r#"
import { mount, Text } from 'nsh';
import { AppShell } from 'astryx-nsh/native';
mount(() => AppShell({
  sideNav: Text({children: 'Nav'}),
  children: Text({children: 'Main'})
}));
"#,
        Idiom::Phone,
    )?;
    shell_app.wait_for("role:button[Navigation menu]")?;
    assert!(!shell_app.screen().shows("☰"));
    assert!(has_canvas_descendant(&shell_app, "role:button[Navigation menu]")?);
    Ok(())
}

#[test]
fn broken_icon_names_and_icon_button_strings_render_svgs() -> Result<(), String> {
    let mut app = start(
        r#"
import { mount, View } from 'nsh';
import {
  SideNav, SideNavSection, SideNavItem,
  Thumbnail, Tokenizer, MultiSelector, Stepper, Step
} from 'astryx-nsh/native';
mount(() => View({style: {width: 360}, children: [
  SideNav({
    collapsible: true,
    children: [
      SideNavSection({
        title: 'Browse',
        children: [
          SideNavItem({
            label: 'Workspace',
            href: '/workspace',
            collapsible: true,
            children: [SideNavItem({label: 'Subitem'})]
          })
        ]
      })
    ]
  }),
  Thumbnail({
    label: 'Preview',
    showRemoveOn: 'always',
    onRemove: () => {}
  }),
  Tokenizer({
    label: 'Tags',
    hasClear: true,
    searchSource: {bootstrap: () => [], search: () => []},
    value: [{id: 'a', label: 'Alpha'}]
  }),
  MultiSelector({
    label: 'Teams',
    hasClear: true,
    options: [{value: 'design', label: 'Design'}],
    value: ['design']
  }),
  Stepper({
    activeStep: 3,
    orientation: 'vertical',
    onStepClick: () => {},
    children: [
      Step({step: 0, label: 'Done', status: 'success'}),
      Step({step: 1, label: 'Warn', status: 'warning'}),
      Step({step: 2, label: 'Fail', status: 'error'}),
      Step({step: 3, label: 'Current'})
    ]
  })
]}));
"#,
        Idiom::Desktop,
    )?;

    for selector in [
        "role:button[Collapse navigation]",
        "role:button[Toggle Workspace]",
        "role:button[Remove Preview]",
        "role:button[Clear all]",
        "role:button[Clear selection]",
    ] {
        app.wait_for(selector)?;
    }

    for literal in ["chevron-down", "chevron-left", "chevron-right", "close"] {
        assert!(
            !app.screen().shows(literal),
            "raw icon name {literal:?} rendered as literal text"
        );
    }

    for selector in [
        "role:button[Collapse navigation]",
        "role:button[Toggle Workspace]",
        "role:button[Remove Preview]",
        "role:button[Clear all]",
        "role:button[Clear selection]",
        "role:button[Done, completed, success]",
        "role:button[Warn, completed, warning]",
        "role:button[Fail, completed, error]",
    ] {
        assert!(
            has_canvas_descendant(&app, selector)?,
            "expected built-in Icon SVG inside {selector}"
        );
    }

    let mut lightbox_app = start(
        r#"
import { mount } from 'nsh';
import { Lightbox } from 'astryx-nsh/native';
mount(() => Lightbox({
  isOpen: true,
  media: [{src: 'https://example.com/a.png', alt: 'Photo'}],
  onOpenChange: () => {}
}));
"#,
        Idiom::Desktop,
    )?;
    lightbox_app.wait_for("role:button[Close lightbox]")?;
    assert!(
        has_canvas_descendant(&lightbox_app, "role:button[Close lightbox]")?,
        "expected close Icon SVG inside Lightbox close button"
    );

    let mut sheet_app = start(
        r#"
import { mount } from 'nsh';
import { PowerSearch } from 'astryx-nsh/native';
mount(() => PowerSearch({
  label: 'Filters',
  presentation: 'bottom-sheet',
  config: {
    name: 'records',
    fields: [{key: 'name', label: 'Name', operators: [{key: 'contains', label: 'contains', value: {type: 'string'}}]}]
  },
  filters: [{field: 'name', operator: 'contains', value: {type: 'string', value: 'alpha'}}]
}));
"#,
        Idiom::Desktop,
    )?;
    sheet_app.wait_for("role:button[Filters Name: contains alpha]")?;
    sheet_app.press("role:button[Filters Name: contains alpha]")?;
    sheet_app.wait_for("role:button[Remove Name filter]")?;
    assert!(!sheet_app.screen().shows("close"));
    assert!(
        has_canvas_descendant(&sheet_app, "role:button[Remove Name filter]")?,
        "expected close Icon SVG inside PowerSearch sheet remove button"
    );

    Ok(())
}

#[test]
fn checkbox_and_switch_indicator_aligns_with_first_label_line() -> Result<(), String> {
    let mut app = start(
        r#"
import { mount, View } from 'nsh';
import { CheckboxInput, Switch } from 'astryx-nsh/native';
mount(() => View({style: {width: 360, padding: 16}, children: [
  CheckboxInput({
    label: 'Save preference',
    value: false,
    description: 'The optimistic value is shown until saving finishes.'
  }),
  Switch({
    label: 'Auto sync',
    value: true,
    description: 'Sync changes automatically in the background.'
  })
]}));
"#,
        Idiom::Desktop,
    )?;

    app.wait_for("role:checkbox[Save preference]")?;
    app.wait_for("role:switch[Auto sync]")?;

    let nodes = app.screen().layout_nodes();

    let checkbox_row = app.screen().id("role:checkbox[Save preference]")?;
    let checkbox_indicator = nodes
        .iter()
        .find(|n| {
            n.parent == checkbox_row
                && n.bounds.size.width == px(24.)
                && n.bounds.size.height == px(24.)
        })
        .ok_or("missing 24x24 checkbox indicator")?;
    let checkbox_label = nodes
        .iter()
        .find(|n| n.text.as_ref().is_some_and(|t| t.text.text == "Save preference"))
        .ok_or("missing checkbox label text")?;
    let cb_indicator_cy =
        checkbox_indicator.bounds.origin.y.0 + checkbox_indicator.bounds.size.height.0 / 2.0;
    let cb_label_cy = checkbox_label.bounds.origin.y.0 + checkbox_label.bounds.size.height.0 / 2.0;
    assert!(
        (cb_indicator_cy - cb_label_cy).abs() <= 2.5,
        "checkbox indicator center y ({cb_indicator_cy}) misaligned with label center y ({cb_label_cy})"
    );

    let switch_row = app.screen().id("role:switch[Auto sync]")?;
    let switch_track = nodes
        .iter()
        .find(|n| {
            n.parent == switch_row
                && n.bounds.size.width == px(40.)
                && n.bounds.size.height == px(24.)
        })
        .ok_or("missing 40x24 switch track")?;
    let switch_label = nodes
        .iter()
        .find(|n| n.text.as_ref().is_some_and(|t| t.text.text == "Auto sync"))
        .ok_or("missing switch label text")?;
    let sw_track_cy = switch_track.bounds.origin.y.0 + switch_track.bounds.size.height.0 / 2.0;
    let sw_label_cy = switch_label.bounds.origin.y.0 + switch_label.bounds.size.height.0 / 2.0;
    assert!(
        (sw_track_cy - sw_label_cy).abs() <= 2.5,
        "switch track center y ({sw_track_cy}) misaligned with label center y ({sw_label_cy})"
    );

    Ok(())
}

#[test]
fn breadcrumbs_menu_item_uses_compact_horizontal_spacing() -> Result<(), String> {
    let mut app = start(
        r#"
import { mount, View } from 'nsh';
import { Breadcrumbs, BreadcrumbItem } from 'astryx-nsh/native';
mount(() => View({style: {width: 360, padding: 16}, children: [
  Breadcrumbs({children: [
    BreadcrumbItem({href: '/', children: 'Home'}),
    BreadcrumbItem({menu: [{label: 'Open projects'}], children: 'Projects'}),
    BreadcrumbItem({isCurrent: true, children: 'Editor'})
  ]})
]}));
"#,
        Idiom::Desktop,
    )?;

    app.wait_for("role:button[Projects]")?;
    assert!(!app.screen().shows("⌄"));
    assert!(
        has_canvas_descendant(&app, "role:button[Projects]")?,
        "expected built-in Icon SVG inside BreadcrumbItem menu trigger"
    );

    let nodes = app.screen().layout_nodes();
    let home = nodes
        .iter()
        .find(|n| n.text.as_ref().is_some_and(|t| t.text.text == "Home"))
        .ok_or("missing Home text")?;
    let projects = nodes
        .iter()
        .find(|n| n.text.as_ref().is_some_and(|t| t.text.text == "Projects"))
        .ok_or("missing Projects text")?;
    let mut slashes: Vec<_> = nodes
        .iter()
        .filter(|n| n.text.as_ref().is_some_and(|t| t.text.text == "/"))
        .collect();
    slashes.sort_by(|a, b| a.bounds.origin.x.0.total_cmp(&b.bounds.origin.x.0));
    assert_eq!(slashes.len(), 2, "expected two breadcrumb separators");

    let home_to_slash =
        slashes[0].bounds.origin.x.0 - (home.bounds.origin.x.0 + home.bounds.size.width.0);
    let slash_to_projects =
        projects.bounds.origin.x.0 - (slashes[0].bounds.origin.x.0 + slashes[0].bounds.size.width.0);
    assert!(
        slash_to_projects <= 9.0,
        "menu breadcrumb gap from separator ({slash_to_projects:.1}px) is too wide compared to Home->separator ({home_to_slash:.1}px)"
    );

    app.press("role:button[Projects]")?;
    app.wait_for("role:menuitem[Open projects]")?;

    Ok(())
}

#[test]
fn breadcrumbs_menu_item_preserves_aria_current_controls_styling_and_narrow_clamping()
-> Result<(), String> {
    let mut app = start(
        r#"
import { mount, View } from 'nsh';
import { Breadcrumbs, BreadcrumbItem } from 'astryx-nsh/native';
mount(() => View({style: {width: 360, padding: 16}, children: [
  Breadcrumbs({label: 'Inferred trail', children: [
    BreadcrumbItem({href: '/', children: 'Home'}),
    BreadcrumbItem({menu: [{label: 'Switch file'}], children: 'LastMenu'})
  ]}),
  Breadcrumbs({label: 'Explicit trail', children: [
    BreadcrumbItem({href: '/', children: 'Root'}),
    BreadcrumbItem({menu: [{label: 'Other sibling'}], children: 'SiblingMenu'}),
    BreadcrumbItem({isCurrent: true, menu: [{label: 'Switch version'}], children: 'ActiveMenu'})
  ]}),
  Breadcrumbs({label: 'Reference', children: [
    BreadcrumbItem({href: '/', children: 'RefHome'}),
    BreadcrumbItem({isCurrent: true, children: 'ActiveText'})
  ]}),
  View({style: {width: 110}, children: [
    Breadcrumbs({label: 'Narrow trail', children: [
      BreadcrumbItem({
        menu: [{label: 'Item'}],
        children: 'VeryLongBreadcrumbMenuLabelThatMustClampInsideNarrowContainer'
      })
    ]})
  ]})
]}));
"#,
        Idiom::Desktop,
    )?;

    app.wait_for("role:button[LastMenu]")?;
    app.wait_for("role:button[ActiveMenu]")?;

    assert_eq!(
        app.screen().accessibility_state("role:button[LastMenu]")?.current,
        Some(AccessibilityCurrent::Page)
    );
    assert_eq!(
        app.screen().accessibility_state("role:button[ActiveMenu]")?.current,
        Some(AccessibilityCurrent::Page)
    );

    let sibling_style = app.screen().span_style("text:SiblingMenu")?;
    let active_menu_style = app.screen().span_style("text:ActiveMenu")?;
    let active_text_style = app.screen().span_style("text:ActiveText")?;
    assert_eq!(active_menu_style.font_weight, active_text_style.font_weight);
    assert_eq!(active_menu_style.color, active_text_style.color);
    assert_ne!(active_menu_style.color, sibling_style.color);

    let narrow_btn = app
        .screen()
        .layout("role:button[VeryLongBreadcrumbMenuLabelThatMustClampInsideNarrowContainer]")?
        .ok_or("missing narrow menu breadcrumb button")?;
    assert!(
        narrow_btn.bounds.size.width.0 <= 110.5,
        "narrow BreadcrumbItem menu trigger overflowed 110pt container: width={}pt",
        narrow_btn.bounds.size.width.0
    );

    app.press("role:button[LastMenu]")?;
    app.wait_for("role:menuitem[Switch file]")?;
    assert!(
        app.screen().accessibility_controls("role:button[LastMenu]")?.is_some(),
        "open BreadcrumbItem menu trigger must expose aria-controls"
    );

    let mut narrow_app = start(
        r#"
import { mount, Text, View } from 'nsh';
import { Breadcrumbs, BreadcrumbItem, DropdownMenu, Button } from 'astryx-nsh/native';
mount(() => View({style: {width: 400, padding: 8, gap: 12}, children: [
  View({testID: 'narrow-second', style: {width: 110}, children: [
    Breadcrumbs({label: 'Multi segment', children: [
      BreadcrumbItem({href: '/', children: 'Home'}),
      BreadcrumbItem({menu: [{label: 'Switch'}], children: 'VeryLongSecondSegmentMenuLabelThatMustClamp'})
    ]})
  ]}),
  View({testID: 'narrow-nontext', style: {width: 110}, children: [
    Breadcrumbs({label: 'Report path', children: [
      BreadcrumbItem({menu: [{label: 'Q1'}], children: Text({children: 'Quarterly financial report'})})
    ]})
  ]}),
  View({style: {flexDirection: 'row', alignItems: 'center', width: 120, gap: 8}, children: [
    DropdownMenu({
      align: 'end',
      items: [{label: 'Item'}],
      renderTrigger: (p) => View({
        testID: 'wide-trigger',
        role: 'button',
        focusable: true,
        accessibilityLabel: 'WideMenu',
        style: {minWidth: 180, height: 32},
        onPress: () => p.onClick({defaultPrevented: false, detail: 1}),
        children: Text({children: 'WideMenu'})
      })
    }),
    Button({label: 'Sync'})
  ]})
]}));
"#,
        Idiom::Desktop,
    )?;
    let second_sel = "role:button[VeryLongSecondSegmentMenuLabelThatMustClamp]";
    narrow_app.wait_for(second_sel)?;
    narrow_app.wait_for("text:Quarterly financial report")?;
    let second_container = narrow_app.screen().layout("id:narrow-second")?.unwrap().bounds;
    let second_btn = narrow_app.screen().layout(second_sel)?.unwrap().bounds;
    assert!(
        second_btn.origin.x.0 + second_btn.size.width.0
            <= second_container.origin.x.0 + second_container.size.width.0 + 0.5,
        "non-first menu breadcrumb overflowed narrow container"
    );
    let nontext_container = narrow_app.screen().layout("id:narrow-nontext")?.unwrap().bounds;
    let nontext_bounds = narrow_app
        .screen()
        .layout("text:Quarterly financial report")?
        .unwrap()
        .bounds;
    assert!(
        nontext_bounds.origin.y.0 >= nontext_container.origin.y.0 - 0.5
            && nontext_bounds.origin.y.0 + nontext_bounds.size.height.0
                <= nontext_container.origin.y.0 + nontext_container.size.height.0 + 0.5,
        "non-text menu breadcrumb child was vertically clipped"
    );
    let wide_trigger = narrow_app.screen().layout("id:wide-trigger")?.unwrap().bounds;
    let sync_btn = narrow_app.screen().layout("role:button[Sync]")?.unwrap().bounds;
    assert!(
        sync_btn.origin.x.0 >= wide_trigger.origin.x.0 + wide_trigger.size.width.0 - 0.5,
        "DropdownMenu renderTrigger overlapped its flex_row sibling"
    );

    Ok(())
}

#[test]
fn checkbox_and_switch_multiline_labels_align_label_icon_and_optionality_to_first_line()
-> Result<(), String> {
    let mut app = start(
        r#"
import { mount, View } from 'nsh';
import { CheckboxInput, Switch } from 'astryx-nsh/native';
mount(() => View({style: {width: 220, padding: 16, gap: 12}, children: [
  CheckboxInput({
    label: 'Enable automatic periodic synchronization across all connected workspaces',
    labelIcon: 'check',
    isOptional: true,
    value: false
  }),
  Switch({
    label: 'Enable automatic periodic synchronization across all connected workspaces',
    labelIcon: 'info',
    value: true
  })
]}));
"#,
        Idiom::Desktop,
    )?;

    let cb_sel = "role:checkbox[Enable automatic periodic synchronization across all connected workspaces Optional]";
    let sw_sel =
        "role:switch[Enable automatic periodic synchronization across all connected workspaces]";
    app.wait_for(cb_sel)?;
    app.wait_for(sw_sel)?;

    let nodes = app.screen().layout_nodes();

    let cb_row = app.screen().id(cb_sel)?;
    let cb_ind = nodes
        .iter()
        .find(|n| {
            n.parent == cb_row && n.bounds.size.width == px(24.) && n.bounds.size.height == px(24.)
        })
        .ok_or("missing 24x24 checkbox indicator")?;
    let cb_ind_cy = cb_ind.bounds.origin.y.0 + cb_ind.bounds.size.height.0 / 2.0;

    let cb_icon = nodes
        .iter()
        .find(|n| {
            n.kind == ViewKind::Canvas
                && n.bounds.size == size(px(16.), px(16.))
                && n.bounds.origin.y.0 < cb_ind.bounds.origin.y.0 + 100.0
        })
        .ok_or("missing checkbox labelIcon canvas")?;
    let cb_icon_cy = cb_icon.bounds.origin.y.0 + cb_icon.bounds.size.height.0 / 2.0;
    assert!(
        (cb_ind_cy - cb_icon_cy).abs() <= 0.5,
        "checkbox labelIcon cy ({cb_icon_cy}) detached from indicator cy ({cb_ind_cy})"
    );

    let optional_node = nodes
        .iter()
        .find(|n| n.text.as_ref().is_some_and(|t| t.text.text.contains("Optional")))
        .ok_or("missing Optional marker text")?;
    let opt_cy = optional_node.bounds.origin.y.0 + optional_node.bounds.size.height.0 / 2.0;
    assert!(
        (cb_ind_cy - opt_cy).abs() <= 0.5,
        "checkbox optional marker cy ({opt_cy}) detached from indicator cy ({cb_ind_cy})"
    );

    let sw_row = app.screen().id(sw_sel)?;
    let sw_track = nodes
        .iter()
        .find(|n| {
            n.parent == sw_row && n.bounds.size.width == px(40.) && n.bounds.size.height == px(24.)
        })
        .ok_or("missing 40x24 switch track")?;
    let sw_track_cy = sw_track.bounds.origin.y.0 + sw_track.bounds.size.height.0 / 2.0;

    let sw_icon = nodes
        .iter()
        .find(|n| {
            n.kind == ViewKind::Canvas
                && n.bounds.size == size(px(16.), px(16.))
                && n.bounds.origin.y.0 >= sw_track.bounds.origin.y.0 - 4.0
        })
        .ok_or("missing switch labelIcon canvas")?;
    let sw_icon_cy = sw_icon.bounds.origin.y.0 + sw_icon.bounds.size.height.0 / 2.0;
    assert!(
        (sw_track_cy - sw_icon_cy).abs() <= 0.5,
        "switch labelIcon cy ({sw_icon_cy}) detached from switch track cy ({sw_track_cy})"
    );

    Ok(())
}

#[test]
fn date_filter_clear_icon_uses_primary_color_in_dark_mode() -> Result<(), String> {
    let source = r#"
import { mount, Text, View } from 'nsh';
import { DatePicker } from 'nsh/base';
import { ComponentIconProvider, Icon, Table, useTablePagination } from 'astryx-nsh/native';
mount(() => ComponentIconProvider({
  customIcons: ['close', 'chevronLeft', 'chevronRight'],
  renderIcon: (req) => () => Text({children: `ICON:${req.name}`}),
  children: [
    View({style: {width: 360}, children: [
      DatePicker({
        accessibilityLabel: 'Filter Day',
        value: '2026-01-01',
        cleanable: true,
        clearButton: Icon({icon: 'close', size: 'sm', color: 'primary'}),
        clearButtonAccessibilityLabel: 'Clear Filter Day'
      }),
      Table({
        label: 'Rows',
        columns: [{key: 'name', header: 'Name'}],
        data: [{id: '1', name: 'Alpha'}],
        plugins: {controls: useTablePagination({page: 2, onPageChange: () => {}, totalItems: 3, pageSize: 1})}
      })
    ]})
  ]
}));
"#;
    let mut config = EngineConfig::new(Bundle::source(source.to_owned()));
    config.ui_sets = astryx_nsh::package_ui_sets();
    config.environment.os = Os::MacOs;
    config.environment.idiom = Idiom::Desktop;
    config.environment.color_scheme = ColorScheme::Dark;
    let mut app = Headless::start(config).map_err(|error| error.to_string())?;
    app.wait_for("text:ICON:close")?;
    app.wait_for("text:ICON:chevronLeft")?;
    app.wait_for("text:ICON:chevronRight")?;
    let white = nsh_core::Color::rgba(255, 255, 255, 255);
    assert_eq!(app.screen().span_style("text:ICON:close")?.color, white);
    assert_eq!(
        app.screen().span_style("text:ICON:chevronLeft")?.color,
        white
    );
    assert_eq!(
        app.screen().span_style("text:ICON:chevronRight")?.color,
        white
    );
    Ok(())
}

fn descendant_canvas_sizes(app: &Headless, selector: &str) -> Result<Vec<(f32, f32)>, String> {
    let root = app.screen().id(selector)?;
    let nodes = app.screen().layout_nodes();
    let mut out = Vec::new();
    for node in &nodes {
        if node.kind != ViewKind::Canvas {
            continue;
        }
        let mut cursor = Some(node.id);
        while let Some(id) = cursor {
            if id == root {
                out.push((node.bounds.size.width.0, node.bounds.size.height.0));
                break;
            }
            cursor = nodes
                .iter()
                .find(|candidate| candidate.id == id)
                .map(|candidate| candidate.parent)
                .filter(|&parent| parent != id && parent != 0);
        }
    }
    Ok(out)
}

#[test]
fn breadcrumb_menu_style_does_not_leak_to_nested_dropdown_menus() -> Result<(), String> {
    use astryx_nsh::{
        BreadcrumbMenu, BreadcrumbsVariant, ButtonSize, ButtonVariant, DropdownMenuButtonProps,
        NodeContent, breadcrumb_item, breadcrumbs, dropdown_menu, dropdown_menu_item,
    };

    let mut js_app = start(
        r#"
import { mount, View } from 'nsh';
import { Breadcrumbs, BreadcrumbItem, DropdownMenu, Button } from 'astryx-nsh/native';
mount(() => View({style: {width: 360, padding: 16, gap: 12}, children: [
  DropdownMenu({
    button: {label: 'RefMenu', variant: 'primary', size: 'md'},
    items: [{label: 'Item'}]
  }),
  Breadcrumbs({variant: 'supporting', label: 'Trail', children: [
    BreadcrumbItem({
      isCurrent: true,
      children: DropdownMenu({
        button: {label: 'NestedMenu', variant: 'primary', size: 'md'},
        items: [{label: 'Item'}]
      })
    }),
    BreadcrumbItem({
      children: DropdownMenu({
        renderTrigger: (p) => Button({
          label: 'RenderTrig',
          variant: 'primary',
          size: 'md',
          onClick: () => p.onClick({defaultPrevented: false, detail: 1})
        }),
        items: [{label: 'Item'}]
      })
    })
  ]})
]}));
"#,
        Idiom::Desktop,
    )?;
    for name in ["RefMenu", "NestedMenu", "RenderTrig"] {
        js_app.wait_for(&format!("role:button[{name}]"))?;
    }
    let ref_b = js_app.screen().layout("role:button[RefMenu]")?.unwrap().bounds;
    let nested_b = js_app.screen().layout("role:button[NestedMenu]")?.unwrap().bounds;
    let rt_b = js_app.screen().layout("role:button[RenderTrig]")?.unwrap().bounds;
    let ref_s = js_app.screen().span_style("text:RefMenu")?;
    let nested_s = js_app.screen().span_style("text:NestedMenu")?;
    let rt_s = js_app.screen().span_style("text:RenderTrig")?;
    assert_eq!(nested_b.size.height.0, ref_b.size.height.0);
    assert_eq!(rt_b.size.height.0, ref_b.size.height.0);
    assert_eq!(nested_s.color, ref_s.color);
    assert_eq!(nested_s.font_size, ref_s.font_size);
    assert_eq!(rt_s.color, ref_s.color);
    assert_eq!(
        descendant_canvas_sizes(&js_app, "role:button[NestedMenu]")?,
        descendant_canvas_sizes(&js_app, "role:button[RefMenu]")?
    );

    #[component]
    fn PopupNestedMenuRoot() -> impl IntoElement {
        view()
            .w(px(360.))
            .p(px(16.))
            .gap(px(12.))
            .child(
                dropdown_menu()
                    .button(Some(DropdownMenuButtonProps {
                        label: "RefMenu".into(),
                        variant: ButtonVariant::Primary,
                        size: ButtonSize::Md,
                        ..Default::default()
                    }))
                    .child(dropdown_menu_item().label(Some("Sub".into()))),
            )
            .child(
                breadcrumbs()
                    .variant(BreadcrumbsVariant::Supporting)
                    .child(
                        breadcrumb_item()
                            .children(NodeContent::from("Workspace"))
                            .is_current(Some(true))
                            .menu(Some(BreadcrumbMenu::Content(NodeContent::new(|| {
                                view().p(px(8.)).child(
                                    dropdown_menu()
                                        .button(Some(DropdownMenuButtonProps {
                                            label: "PopupMenu".into(),
                                            variant: ButtonVariant::Primary,
                                            size: ButtonSize::Md,
                                            ..Default::default()
                                        }))
                                        .child(dropdown_menu_item().label(Some("Inner".into()))),
                                )
                            })))),
                    ),
            )
    }

    let mut cfg = EngineConfig::new(windowed_root::<PopupNestedMenuRoot>());
    cfg.environment.os = Os::MacOs;
    cfg.environment.idiom = Idiom::Desktop;
    let mut native_app = Headless::start(cfg).map_err(|e| e.to_string())?;
    native_app.wait_for("role:button[Workspace]")?;
    native_app.press("role:button[Workspace]")?;
    native_app.wait_for("role:button[PopupMenu]")?;
    let ref_b = native_app.screen().layout("role:button[RefMenu]")?.unwrap().bounds;
    let pop_b = native_app.screen().layout("role:button[PopupMenu]")?.unwrap().bounds;
    let ref_s = native_app.screen().span_style("text:RefMenu")?;
    let pop_s = native_app.screen().span_style("text:PopupMenu")?;
    assert_eq!(pop_b.size.height.0, ref_b.size.height.0);
    assert_eq!(pop_s.color, ref_s.color);
    assert_eq!(pop_s.font_size, ref_s.font_size);
    assert_eq!(pop_s.font_weight, ref_s.font_weight);
    assert_eq!(
        descendant_canvas_sizes(&native_app, "role:button[PopupMenu]")?,
        descendant_canvas_sizes(&native_app, "role:button[RefMenu]")?
    );
    Ok(())
}

#[test]
fn breadcrumb_menu_trigger_handles_supporting_focus_falsy_icon_and_nontext_label()
-> Result<(), String> {
    for os in [Os::Web, Os::Linux, Os::Windows] {
        let mut config = EngineConfig::new(Bundle::source(
            r#"
import { mount, View } from 'nsh';
import { Breadcrumbs, BreadcrumbItem } from 'astryx-nsh/native';
mount(() => View({style: {width: 360, padding: 16}, children: [
  Breadcrumbs({variant: 'supporting', children: [
    BreadcrumbItem({menu: [{label: 'Open'}], children: 'Projects'})
  ]})
]}));
"#
            .to_owned(),
        ));
        config.ui_sets = vec![astryx_nsh::registry()];
        config.environment.os = os;
        config.environment.idiom = Idiom::Desktop;
        let mut app = Headless::start(config).map_err(|e| e.to_string())?;
        app.wait_for("role:button[Projects]")?;
        app.press_key("tab")?;
        app.wait(Duration::from_millis(150))?;
        let text_nodes = app
            .screen()
            .layout_nodes()
            .into_iter()
            .filter(|n| n.text.as_ref().is_some_and(|t| t.text.text == "Projects"))
            .count();
        assert_eq!(
            text_nodes, 1,
            "{os:?}: untruncated supporting breadcrumb opened a focus tooltip"
        );
    }

    let mut icon_app = start(
        r#"
import { mount, View } from 'nsh';
import { Breadcrumbs, BreadcrumbItem } from 'astryx-nsh/native';
mount(() => View({style: {width: 360, padding: 16, gap: 12}, children: [
  Breadcrumbs({label: 'Clean', children: [
    BreadcrumbItem({menu: [{label: 'A'}], children: 'Clean'})
  ]}),
  Breadcrumbs({label: 'FalseIcon', children: [
    BreadcrumbItem({startIcon: false, menu: [{label: 'A'}], children: 'CleanFalse'})
  ]}),
  Breadcrumbs({label: 'EmptyIcon', children: [
    BreadcrumbItem({startIcon: '', menu: [{label: 'A'}], children: 'CleanEmpty'})
  ]})
]}));
"#,
        Idiom::Desktop,
    )?;
    for name in ["Clean", "CleanFalse", "CleanEmpty"] {
        icon_app.wait_for(&format!("role:button[{name}]"))?;
    }
    let inset = |name: &str| -> Result<f32, String> {
        let btn = icon_app
            .screen()
            .layout(&format!("role:button[{name}]"))?
            .unwrap()
            .bounds;
        let txt = icon_app
            .screen()
            .layout(&format!("text:{name}"))?
            .unwrap()
            .bounds;
        Ok(txt.origin.x.0 - btn.origin.x.0)
    };
    let clean = inset("Clean")?;
    assert!((inset("CleanFalse")? - clean).abs() <= 0.5);
    assert!((inset("CleanEmpty")? - clean).abs() <= 0.5);

    let mut label_app = start(
        r#"
import { mount, Text, View } from 'nsh';
import { Breadcrumbs, BreadcrumbItem } from 'astryx-nsh/native';
mount(() => View({style: {width: 360, padding: 16}, children: [
  Breadcrumbs({label: 'Report path', children: [
    BreadcrumbItem({menu: [{label: 'Q1'}], children: Text({children: 'Quarterly financial report'})})
  ]})
]}));
"#,
        Idiom::Desktop,
    )?;
    label_app.wait_for("text:Quarterly financial report")?;
    label_app.press("role:button")?;
    label_app.wait_for("role:menuitem[Q1]")?;
    let menu_a11y = label_app.screen().accessibility(Some("role:menu"))?;
    assert_eq!(
        menu_a11y.as_ref().and_then(|n| n.label.as_deref()),
        Some("Quarterly financial report")
    );
    Ok(())
}
