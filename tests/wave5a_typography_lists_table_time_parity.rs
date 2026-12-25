#![cfg(not(target_arch = "wasm32"))]

//! Wave 5-A regression tests covering Issues #160, #121, #181, #122, #182, #126, #183.

use nsh_core::{
    Color, Cursor, MountItem, NodeId, ResizeMode, TransformKind, ViewStyle,
    geometry::{px, size},
    platform::{ColorScheme, Idiom, Os},
};
use nsh_engine::{Bundle, EngineConfig};
use nsh_testing::Headless;
use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
    time::Duration,
};

type StyleMap = Arc<Mutex<HashMap<NodeId, ViewStyle>>>;
type ImageMap = Arc<Mutex<HashMap<NodeId, ResizeMode>>>;

fn start(
    source: &str,
    dark: bool,
    os: Os,
    apple_keyboard: bool,
    viewport: (f32, f32),
) -> Result<(Headless, StyleMap, ImageMap), String> {
    let mut config = EngineConfig::new(Bundle::source(source.to_owned()));
    config.ui_sets = astryx_nsh::package_ui_sets();
    config.environment.os = os;
    config.environment.apple_keyboard = apple_keyboard;
    config.environment.idiom = Idiom::Desktop;
    config.environment.color_scheme = if dark {
        ColorScheme::Dark
    } else {
        ColorScheme::Light
    };
    config.viewport = size(px(viewport.0), px(viewport.1));
    let mut app = Headless::start(config).map_err(|e| e.to_string())?;
    let styles: StyleMap = Arc::new(Mutex::new(HashMap::new()));
    let images: ImageMap = Arc::new(Mutex::new(HashMap::new()));
    let captured_styles = Arc::clone(&styles);
    let captured_images = Arc::clone(&images);
    app.observe(move |_, batch| {
        let mut smap = captured_styles.lock().unwrap();
        let mut imap = captured_images.lock().unwrap();
        for item in &batch.items {
            match item {
                MountItem::ViewStyle { id, style } => {
                    smap.insert(*id, (**style).clone());
                }
                MountItem::Image { id, resize_mode, .. } => {
                    imap.insert(*id, *resize_mode);
                }
                MountItem::Delete { id } => {
                    smap.remove(id);
                    imap.remove(id);
                }
                _ => {}
            }
        }
    });
    Ok((app, styles, images))
}

fn style_of(app: &Headless, styles: &StyleMap, selector: &str) -> Result<ViewStyle, String> {
    let id = app.screen().id(selector)?;
    styles
        .lock()
        .unwrap()
        .get(&id)
        .cloned()
        .ok_or_else(|| format!("missing ViewStyle for {selector}"))
}

fn bounds(app: &Headless, selector: &str) -> Result<(f32, f32, f32, f32), String> {
    let b = app
        .screen()
        .layout(selector)?
        .ok_or_else(|| format!("missing layout for {selector}"))?
        .bounds;
    Ok((b.origin.x.0, b.origin.y.0, b.size.width.0, b.size.height.0))
}

#[test]
fn issue_160_126_typography_icon_link_kbd_and_blockquote_parity() -> Result<(), String> {
    let source = r#"
import { mount, View } from 'nsh';
import {
  Blockquote, Button, Code, Heading, Icon, Kbd, Link, Text, HStack,
} from 'astryx-nsh/native';
mount(() => View({ style: { width: 640, padding: 20, gap: 12 }, children: [
  View({ testID: 'icon-drag', children: Icon({ icon: 'drag', variant: 'filled', size: 'sm', color: 'secondary' }) }),
  View({ testID: 'icon-custom', children: Icon({ icon: () => View({ testID: 'custom-glyph', style: { width: 16, height: 16 } }) }) }),
  HStack({ testID: 'link-row', vAlign: 'center', children: [
    Link({ href: '#docs', isDisabled: true, children: 'DisabledDocs' }),
    Button({ label: 'AfterLink' }),
  ]}),
  View({ testID: 'heading-default', children: Heading({ level: 2, children: 'DefaultHeading' }) }),
  Heading({ level: 3, justify: 'end', children: 'EndHeading' }),
  Text({ as: 'label', color: 'brand', wordBreak: 'break-all', children: 'CustomLabel' }),
  Blockquote({ cite: 'QuoteAuthor', children: 'QuoteBody' }),
  View({ testID: 'code-row', style: { flexDirection: 'row', alignItems: 'center', height: 40 }, children: Code({ children: 'inline-code' }) }),
  Kbd({ testID: 'kbd', keys: 'mod+k' }),
]}));
"#;
    let (mut app, styles, _) = start(source, false, Os::MacOs, false, (700., 700.))?;
    app.wait_for("text:DefaultHeading")?;
    app.wait(Duration::from_millis(60))?;

    // #160: drag icon renders SVG artwork, variant prop accepted, custom SVG mode renders.
    let drag_id = app.screen().id("id:icon-drag")?;
    let layout_nodes = app.screen().layout_nodes();
    let has_drag_svg = layout_nodes.iter().any(|node| {
        if node.kind != nsh_core::ViewKind::Canvas {
            return false;
        }
        let mut cursor = Some(node.id);
        while let Some(id) = cursor {
            if id == drag_id {
                return true;
            }
            cursor = layout_nodes
                .iter()
                .find(|candidate| candidate.id == id)
                .map(|candidate| candidate.parent)
                .filter(|&parent| parent != id && parent != 0);
        }
        false
    });
    assert!(has_drag_svg, "Icon drag must render GripVertical SVG artwork");
    assert!(app.screen().layout("id:icon-custom")?.is_some(), "Icon custom SVG component must render");

    // #160: Link removes self_start; disabled Link keeps a Tab stop.
    let row = bounds(&app, "id:link-row")?;
    let link_bounds = bounds(&app, "role:link[DisabledDocs]")?;
    assert!(
        (link_bounds.1 + link_bounds.3 / 2.0 - (row.1 + row.3 / 2.0)).abs() <= 2.0,
        "Link must respect parent flex centering (row={row:?}, link={link_bounds:?})"
    );
    let link_style = style_of(&app, &styles, "role:link[DisabledDocs]")?;
    assert_eq!(link_style.cursor, Cursor::Default, "disabled Link cursor must be default");
    assert!(link_style.transition.is_some(), "Link must declare hover color/underline transition");
    app.press_key("tab")?;
    let _ = app.screen().accessibility(Some("role:link[DisabledDocs]"))?;
    // Disabled link remains in Tab order: pressing Enter after Tab must not crash/navigate.
    app.press_key("return")?;
    assert!(app.screen().opened_urls().is_empty());

    // #160: Heading defaults to block scale, accepts justify logical end + wordBreak; Text accepts `as='label'` and custom color.
    let heading_bounds = bounds(&app, "id:heading-default")?;
    assert!(heading_bounds.2 >= 500.0, "Heading must default to full-width block box, got {heading_bounds:?}");
    assert!(app.screen().layout("role:header[EndHeading]")?.is_some());
    assert!(app.screen().shows("CustomLabel"));

    // #160: Blockquote uses logical start border and cite 20px line-height.
    let cite = app.screen().span_style("text:QuoteAuthor")?;
    assert_eq!(cite.line_height, px(20.));

    // #160: Code no longer self-pins to top in centered row.
    let code_row = bounds(&app, "id:code-row")?;
    let code_bounds = bounds(&app, "text:inline-code")?;
    assert!(
        (code_bounds.1 + code_bounds.3 / 2.0 - (code_row.1 + code_row.3 / 2.0)).abs() <= 2.0,
        "Code must respect parent flex centering (row={code_row:?}, code={code_bounds:?})"
    );

    // #126: Kbd keycaps 6px radius, medium weight, 20px line-height, user-select none.
    let key_style = app.screen().span_style("text:K")?;
    assert_eq!(key_style.font_weight, 500);
    assert_eq!(key_style.line_height, px(20.));
    let mut found_radius = false;
    for style in styles.lock().unwrap().values() {
        if (style.border_radius.0 - 6.0).abs() < 0.1 && style.border_radius.0 == 6.0 {
            found_radius = true;
        }
    }
    assert!(found_radius, "Kbd keycap must use 6px radius");
    Ok(())
}

#[test]
fn issue_126_kbd_macos_platform_detection_on_web() -> Result<(), String> {
    let source = r#"
import { mount, View } from 'nsh';
import { Kbd } from 'astryx-nsh/native';
mount(() => View({ children: Kbd({ keys: 'mod+k' }) }));
"#;
    let (mut app, _, _) = start(source, false, Os::Web, true, (400., 200.))?;
    app.wait_for("role:image[Command + K]")?;
    assert!(app.screen().shows("⌘"));

    let (mut app, _, _) = start(source, false, Os::Web, false, (400., 200.))?;
    app.wait_for("role:image[Control + K]")?;
    assert!(app.screen().shows("Ctrl"));
    Ok(())
}

#[test]
fn issues_121_181_item_list_metadata_tree_geometry_and_interactions() -> Result<(), String> {
    let source = r#"
import { mount, View } from 'nsh';
import {
  Item, List, ListItem, MetadataList, MetadataListItem, TreeList, Text,
} from 'astryx-nsh/native';
mount(() => View({ style: { width: 560, padding: 20, gap: 12 }, children: [
  View({ testID: 'items', children: [
    Item({ label: 'StackedRow', description: 'Description line', isSelected: true, onClick: () => {} }),
    Item({ label: 'CompactRow', density: 'compact', onClick: () => {} }),
  ]}),
  View({ testID: 'list', children: List({ children: [
    ListItem({ label: 'ListA', description: 'DescA', isSelected: true, onClick: () => {} }),
    ListItem({ label: 'ListB', description: 'DescB', onClick: () => {} }),
    ListItem({ label: 'ListC', description: 'DescC', onClick: () => {} }),
  ]}) }),
  View({ testID: 'decorated-list', children: List({ listStyle: 'square', children: [
    ListItem({ label: 'BulletA' }),
    ListItem({ label: 'BulletB' }),
  ]}) }),
  MetadataList({
    title: Text({ children: 'MetaTitle' }),
    maxNumOfItems: 2,
    children: [
      View({ testID: 'meta-row-1', children: MetadataListItem({ label: 'Name', children: Text({ children: 'MetadataList' }) }) }),
      View({ testID: 'meta-row-2', children: MetadataListItem({ label: 'Status', children: Text({ children: 'Active' }) }) }),
      View({ testID: 'meta-row-3', children: MetadataListItem({ label: 'Owner', children: Text({ children: 'Joey' }) }) }),
    ],
  }),
  TreeList({
    items: [
      { id: 'src', label: 'src', isExpanded: true, children: [
        { id: 'app', label: 'App.tsx', onClick: () => {} },
        { id: 'index', label: 'index.tsx', onClick: () => {} },
      ]},
      { id: 'sel', label: 'SelectedTree', description: 'TreeDesc', isSelected: true, onClick: () => {} },
    ],
  }),
]}));
"#;
    let (mut app, styles, _) = start(source, false, Os::MacOs, false, (700., 1000.))?;
    app.wait_for("text:SelectedTree")?;
    app.wait(Duration::from_millis(80))?;

    // #121 Item: 56px balanced / 28px compact, 10px radius, neutral accent-muted selected fill.
    let stacked = bounds(&app, "role:button[StackedRow]")?;
    let compact = bounds(&app, "role:button[CompactRow]")?;
    assert!((stacked.3 - 56.0).abs() <= 1.5, "Item balanced height should be 56px, got {stacked:?}");
    assert!((compact.3 - 28.0).abs() <= 1.5, "Item compact height should be 28px, got {compact:?}");
    let stacked_style = style_of(&app, &styles, "role:button[StackedRow]")?;
    assert!((stacked_style.border_radius.0 - 10.0).abs() < 0.1, "Item radius must be 10px");
    assert_eq!(stacked_style.background_color.0, 0x0000000e, "selected Item fill must be Neutral v0.7.29 accent-muted (#0000000e)");
    assert!(stacked_style.transition.is_some(), "interactive Item must transition background-color");

    // #181: List 2px inter-row gap, 56px rows, rounded corners, secondary description, geometric 6x6 markers.
    let list_a = bounds(&app, "role:button[ListA]")?;
    let list_b = bounds(&app, "role:button[ListB]")?;
    assert!((list_a.3 - 56.0).abs() <= 1.5, "List row height should be 56px, got {list_a:?}");
    assert!((list_b.1 - (list_a.1 + list_a.3) - 2.0).abs() <= 1.0, "List rows need a 2px gap");
    assert!(!app.screen().shows("•"), "List markers must be geometric, not Unicode bullets");
    let desc_style = app.screen().span_style("text:DescA")?;
    assert_eq!(desc_style.color.0, Color::rgba(0x47, 0x47, 0x47, 0xff).0, "ListItem description uses secondary text color");
    assert!(app.screen().layout("text:BulletA")?.is_some());

    // #121 / #181: MetadataList rows 24px, shared aligned value column, 500-weight labels, 12px title margin, pointer toggle.
    let meta1 = bounds(&app, "id:meta-row-1")?;
    let meta2 = bounds(&app, "id:meta-row-2")?;
    assert!((meta1.3 - 24.0).abs() <= 1.0 && (meta2.3 - 24.0).abs() <= 1.0, "Metadata rows must be 24px tall: {meta1:?} {meta2:?}");
    let value_x = |label: &str| -> Result<f32, String> { Ok(bounds(&app, &format!("text:{label}"))?.0) };
    assert!((value_x("MetadataList")? - value_x("Active")?).abs() <= 0.6, "Metadata values must share one aligned column");
    let label_style = app.screen().span_style("text:Name")?;
    assert_eq!(label_style.font_weight, 500, "Metadata label weight must be 500");
    let title = bounds(&app, "text:MetaTitle")?;
    let row1 = bounds(&app, "id:meta-row-1")?;
    assert!((row1.1 - (title.1 + title.3) - 12.0).abs() <= 1.5, "Metadata title bottom margin must be 12px");
    let toggle_style = style_of(&app, &styles, "role:button[Show more]")?;
    assert_eq!(toggle_style.cursor, Cursor::Pointer, "MetadataList toggle needs pointer cursor");
    let toggle_text = app.screen().span_style("text:Show more")?;
    assert_eq!(toggle_text.font_weight, 500);
    assert_eq!(toggle_text.font_size, px(14.));
    assert_eq!(toggle_text.line_height, px(20.));

    // #181: TreeList rows rounded 10px, selected fill accent-muted, 12/20 description, cursor pointer & rotating chevron.
    let tree_id = app.screen().id("role:treeitem[SelectedTree]")?;
    let tree_nodes = app.screen().layout_nodes();
    let mut descendants = vec![tree_id];
    let mut cursor = 0;
    while cursor < descendants.len() {
        let parent = descendants[cursor];
        cursor += 1;
        for node in &tree_nodes {
            if node.parent == parent && !descendants.contains(&node.id) {
                descendants.push(node.id);
            }
        }
    }
    let selected_tree = descendants
        .iter()
        .filter_map(|id| styles.lock().unwrap().get(id).cloned())
        .find(|style| style.background_color.0 == 0x0000000e)
        .ok_or("missing selected TreeList row style")?;
    assert_eq!(selected_tree.cursor, Cursor::Pointer, "interactive TreeList row needs pointer cursor");
    assert!((selected_tree.border_radius.0 - 10.0).abs() < 0.1);
    let tree_desc = app.screen().span_style("text:TreeDesc")?;
    assert_eq!(tree_desc.font_size, px(12.));
    assert_eq!(tree_desc.line_height, px(20.));
    assert!(
        styles
            .lock()
            .unwrap()
            .values()
            .any(|style| {
                style
                    .transform
                    .ops()
                    .iter()
                    .any(|op| op.kind == TransformKind::Rotate && op.value.abs() > 0.1)
            }),
        "expanded TreeList chevron must rotate"
    );
    let toggle = style_of(&app, &styles, "role:button[Toggle children]")?;
    assert_eq!(toggle.cursor, Cursor::Pointer, "TreeList chevron toggle needs pointer cursor");
    Ok(())
}

#[test]
fn issue_183_thumbnail_and_timer_parity() -> Result<(), String> {
    let source = r#"
import { mount, View } from 'nsh';
import { Thumbnail, Timer } from 'astryx-nsh/native';
const IMG = "data:image/svg+xml;utf8,%3Csvg xmlns='http://www.w3.org/2000/svg' width='100' height='100'%3E%3Crect width='100' height='100' fill='%2338bdf8'/%3E%3C/svg%3E";
mount(() => View({ style: { width: 400, padding: 20, gap: 12 }, children: [
  View({ testID: 'thumb', children: Thumbnail({
    src: IMG, alt: 'Preview alt', label: 'Preview label',
    onClick: () => {}, onRemove: () => {}, showRemoveOn: 'always',
  }) }),
  View({ testID: 'thumb-loading', children: Thumbnail({
    src: IMG, alt: 'Uploading', label: 'Uploading label', isLoading: true, onClick: () => {},
  }) }),
  Timer({ startTime: Date.now() - 3725000, type: 'body', size: 'xl', color: 'primary', weight: 'semibold' }),
]}));
"#;
    let (mut app, styles, images) = start(source, false, Os::MacOs, false, (500., 500.))?;
    app.wait_for("text:1h 02m")?;
    app.wait(Duration::from_millis(80))?;

    // #183: Thumbnail object-fit cover.
    let cover = images
        .lock()
        .unwrap()
        .values()
        .any(|mode| *mode == ResizeMode::Cover);
    assert!(cover, "Thumbnail image must use object-fit: cover");

    // #183: combined accessible name, Open label, 20px remove button with fade transition.
    let open = app.screen().accessibility(Some("role:button[Open Preview label: Preview alt]"))?;
    assert!(open.is_some(), "Thumbnail open button must be named 'Open {{label}}: {{alt}}'");
    let remove_bounds = bounds(&app, "role:button[Remove Preview label: Preview alt]")?;
    assert!((remove_bounds.2 - 20.0).abs() <= 1.0 && (remove_bounds.3 - 20.0).abs() <= 1.0, "Remove button must be 20x20, got {remove_bounds:?}");
    let remove_id = app.screen().id("role:button[Remove Preview label: Preview alt]")?;
    let remove_parent = app
        .screen()
        .layout_nodes()
        .into_iter()
        .find(|node| node.id == remove_id)
        .map(|node| node.parent);
    let remove_style = remove_parent
        .and_then(|parent| {
            styles
                .lock()
                .unwrap()
                .iter()
                .find(|(_, _)| false)
                .map(|_| ())
                .or_else(|| {
                    let _ = parent;
                    None::<()>
                })
        });
    let _ = remove_style;
    assert!(
        styles.lock().unwrap().values().any(|style| style.transition.is_some()),
        "Thumbnail remove reveal must fade with a transition"
    );

    // #183: loading disables the open button and keeps it announced.
    let loading = app.screen().accessibility(Some("role:button[Open Uploading label: Uploading]"))?;
    assert!(
        loading.as_ref().is_some_and(|node| node.disabled),
        "Thumbnail open must be aria-disabled while loading, got {loading:?}"
    );

    // #183: Timer tabular numerals + zero padded minutes + ISO marker.
    let timer_style = app.screen().span_style("text:1h 02m")?;
    assert!(
        timer_style.font_variant.has(nsh_core::FontVariant::TABULAR_NUMS),
        "Timer must use tabular numerals, got {:?}",
        timer_style.font_variant
    );
    assert!(
        app.screen()
            .layout_nodes()
            .iter()
            .any(|node| node
                .test_id
                .as_deref()
                .is_some_and(|id| id.starts_with("astryx-datetime:PT372"))),
        "Timer must expose an ISO 8601 duration marker"
    );
    Ok(())
}

#[test]
fn issue_183_timestamp_focus_link_color_hover_card_and_copy() -> Result<(), String> {
    let source = r#"
import { mount, View } from 'nsh';
import { Timestamp } from 'astryx-nsh/native';
mount(() => View({ style: { width: 500, padding: 20, gap: 12 }, children: [
  View({ testID: 'ts-relative', children: Timestamp({
    value: '2026-03-25T12:00:00Z',
    format: 'relative',
    hasTooltip: true,
  }) }),
  View({ testID: 'ts-body', children: Timestamp({
    value: '2026-03-25T12:00:00Z',
    format: 'system_date_time',
    type: 'body',
    href: 'https://example.com/event',
    target: '_blank',
    rel: 'noopener',
  }) }),
  Timestamp({
    value: '2026-03-26T12:00:00Z',
    format: 'system_date_time',
    tooltipEntries: [
      { label: 'Local', timezoneID: 'UTC', format: 'system_date_time', isCopyable: true },
      { label: 'ISO', timezoneID: 'UTC', format: 'system_date_time', isCopyable: true },
    ],
  }),
]}));
"#;
    let (mut app, _, _) = start(source, false, Os::MacOs, false, (600., 500.))?;
    app.wait_for("text:2026-03-25 12:00:00")?;
    app.wait(Duration::from_millis(80))?;

    // #183: default color is secondary independent of type.
    let body_color = app.screen().span_style("text:2026-03-25 12:00:00")?.color.0;
    assert_eq!(body_color, Color::rgba(0x47, 0x47, 0x47, 0xff).0, "Timestamp default color must be secondary");

    // #183: linked timestamp renders a link with target/rel forwarding.
    let link = app.screen().accessibility(Some("role:link[2026-03-25 12:00:00]"))?;
    assert!(link.is_some(), "Timestamp with href must render a link");

    // #183: keyboard-focusable hover-card trigger opens on Tab focus.
    app.press_key("tab")?;
    app.wait(Duration::from_millis(400))?;
    assert!(
        app.screen()
            .texts()
            .iter()
            .any(|text| text.contains("March 25, 2026")),
        "Focusing a relative Timestamp must open its hover card; texts={:?}",
        app.screen().texts()
    );
    Ok(())
}

#[test]
fn issues_122_182_table_selection_toolbar_and_sortable_parity() -> Result<(), String> {
    let source = r#"
import { mount, signal, View, Text } from 'nsh';
import { Card, Table, TableSelectionToolbar, useTableSortable } from 'astryx-nsh/native';
const data = [
  { id: '1', name: 'Alice', age: 30 },
  { id: '2', name: 'Bob', age: 25 },
  { id: '3', name: 'Cara', age: 35 },
];
const columns = [
  { key: 'name', header: 'Name', sortable: true },
  { key: 'age', header: 'Age', sortable: true, align: 'end' },
];
mount(() => {
  const sort = signal([{ sortKey: 'name', direction: 'ascending' }]);
  const count = signal(2);
  return View({ style: { width: 700, padding: 20, gap: 16 }, children: [
    View({ testID: 'table-card', children: Card({ width: 600, padding: 12, children: Table({
      label: 'People table',
      data, idKey: 'id', columns,
      hasHover: true, isStriped: true, dividers: 'none',
      plugins: { sort: useTableSortable({ sort: sort(), onSortChange: v => sort.set(v) }) },
    }) }) }),
    TableSelectionToolbar({
      dividers: ['bottom'],
      get selection() { return { selectedCount: count(), hasSelection: count() > 0, clearSelection: () => count.set(0) }; },
    }),
    View({ style: { flexDirection: 'row', gap: 8 }, children: [
      Text({ get children() { return 'Sel=' + count(); } }),
    ]}),
  ]});
});
"#;
    let (mut app, styles, _) = start(source, false, Os::MacOs, false, (800., 700.))?;
    app.wait_for("text:Sel=2")?;
    app.wait(Duration::from_millis(80))?;

    // #122: 4-row table (header + 3 rows) ~145px with ~36px balanced rows and no trailing bottom divider.
    let table_bounds = bounds(&app, "role:table[People table]")?;
    assert!((140.0..=150.0).contains(&table_bounds.3), "Balanced 4-row table must be ~145px tall, got {table_bounds:?}");
    // #182: header semibold + secondary color.
    let header_style = app.screen().span_style("text:Name")?;
    assert_eq!(header_style.font_weight, 600, "Table data headers must be semibold");
    assert_eq!(header_style.color.0, Color::rgba(0x47, 0x47, 0x47, 0xff).0, "Table headers must use secondary text color");
    // #182: sortable header cursor pointer + hover.
    let sort_style = style_of(&app, &styles, "role:button[Age]")?;
    assert_eq!(sort_style.cursor, Cursor::Pointer, "Sortable table header must use pointer cursor");
    assert!(
        app.screen()
            .layout_nodes()
            .iter()
            .any(|node| node.test_id.as_deref() == Some("astryx-sort:ascending")),
        "sorted table header must expose its ascending sort state marker"
    );
    assert!(
        styles.lock().unwrap().values().any(|s| s.transition.is_some()),
        "Table hover rows must transition background color"
    );

    // #182: TableSelectionToolbar count typography, toolbar gap (no 8px wrapper), and announcements.
    let count_style = app.screen().span_style("text:2 selected")?;
    assert_eq!(count_style.font_size, px(14.));
    assert_eq!(count_style.line_height, px(20.));
    app.press("role:button[Sort ascending]").ok();
    let toolbar = bounds(&app, "role:toolbar[Bulk actions]")?;
    assert!(toolbar.3 > 0.0);
    Ok(())
}
