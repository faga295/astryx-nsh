#![cfg(not(target_arch = "wasm32"))]

use astryx_nsh::{
    CodeDiffSource, CodeDiffViewMode, UnifiedDiffFileChange, code_diff, split_unified_diff,
};
use nsh_core::{
    EventKind, EventPayload, MountItem, NodeId, PayloadValue, ViewStyle,
    geometry::{px, size},
    platform::{ColorScheme, Idiom, Os},
    prelude::*,
};
use nsh_engine::{Bundle, EngineConfig};
use nsh_testing::{Headless, windowed_root};
use std::{
    collections::HashMap,
    path::Path,
    process::Command,
    sync::{Arc, Mutex},
    time::Duration,
};

type StyleMap = Arc<Mutex<HashMap<NodeId, ViewStyle>>>;

fn start_js(source: &str, viewport: (f32, f32)) -> Result<(Headless, StyleMap), String> {
    let mut config = EngineConfig::new(Bundle::source(source.to_owned()));
    config.ui_sets = astryx_nsh::package_ui_sets();
    config.environment.os = Os::MacOs;
    config.environment.idiom = Idiom::Desktop;
    config.environment.color_scheme = ColorScheme::Light;
    config.viewport = size(px(viewport.0), px(viewport.1));
    let mut app = Headless::start(config).map_err(|err| err.to_string())?;
    let styles: StyleMap = Arc::new(Mutex::new(HashMap::new()));
    let captured = Arc::clone(&styles);
    app.observe(move |_, batch| {
        let mut map = captured.lock().unwrap();
        for item in &batch.items {
            match item {
                MountItem::ViewStyle { id, style } => {
                    map.insert(*id, (**style).clone());
                }
                MountItem::Delete { id } => {
                    map.remove(id);
                }
                _ => {}
            }
        }
    });
    Ok((app, styles))
}

fn bounds_of(app: &Headless, selector: &str) -> Result<(f32, f32, f32, f32), String> {
    let rect = app
        .screen()
        .layout(selector)?
        .ok_or_else(|| format!("missing layout for {selector}"))?
        .bounds;
    Ok((rect.origin.x.0, rect.origin.y.0, rect.size.width.0, rect.size.height.0))
}

fn run_bun_script(script: &str) -> Result<String, String> {
    let output = Command::new("bun")
        .arg("-e")
        .arg(script)
        .current_dir(Path::new(env!("CARGO_MANIFEST_DIR")))
        .output()
        .map_err(|err| format!("failed to run bun: {err}"))?;
    if !output.status.success() {
        return Err(format!(
            "bun script failed (status {}):\nstdout: {}\nstderr: {}",
            output.status,
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        ));
    }
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_owned())
}

fn input_selector(app: &Headless, selector: &str) -> Result<String, String> {
    for n in 0..4 {
        let candidate = format!("{selector} >> nth={n}");
        if app.screen().input_text(&candidate).ok().flatten().is_some() {
            return Ok(candidate);
        }
    }
    Ok(selector.to_owned())
}

fn dispatch_selection(
    app: &mut Headless,
    selector: &str,
    start: u32,
    end: u32,
) -> Result<(), String> {
    let sel = input_selector(app, selector)?;
    let id = app.screen().id(&sel)?;
    app.engine().control().dispatch_event(
        id,
        EventKind::SelectionChange,
        EventPayload::Map(vec![
            ("start", PayloadValue::Number(f64::from(start))),
            ("end", PayloadValue::Number(f64::from(end))),
        ]),
    );
    app.settle();
    Ok(())
}

#[test]
fn code_diff_split_unified_diff_and_rust_unified_split_modes() -> Result<(), String> {
    let multi_patch = "\
diff --git a/src/app.rs b/src/app.rs
index 1111111..2222222 100644
--- a/src/app.rs
+++ b/src/app.rs
@@ -1,2 +1,2 @@
-let count = 1;
+let count = 2;
 let done = true;
diff --git a/src/new_file.rs b/src/new_file.rs
new file mode 100644
--- /dev/null
+++ b/src/new_file.rs
@@ -0,0 +1,2 @@
+pub fn hi() {}
+pub fn bye() {}
diff --git a/src/old_file.rs b/src/old_file.rs
deleted file mode 100644
--- a/src/old_file.rs
+++ /dev/null
@@ -1 +0,0 @@
-pub fn gone() {}
diff --git a/src/before.rs b/src/after.rs
similarity index 100%
rename from src/before.rs
rename to src/after.rs
diff --git a/assets/logo.png b/assets/logo.png
GIT binary patch
literal 4
LcmZQz
";

    let files = split_unified_diff(multi_patch);
    assert_eq!(files.len(), 5, "expected 5 diff entries, got {files:?}");

    assert_eq!(files[0].change, UnifiedDiffFileChange::Modified);
    assert_eq!(files[0].path.as_deref(), Some("src/app.rs"));
    assert_eq!((files[0].added, files[0].removed), (1, 1));

    assert_eq!(files[1].change, UnifiedDiffFileChange::Added);
    assert_eq!(files[1].path.as_deref(), Some("src/new_file.rs"));
    assert_eq!(files[1].old_path, None);
    assert_eq!((files[1].added, files[1].removed), (2, 0));

    assert_eq!(files[2].change, UnifiedDiffFileChange::Deleted);
    assert_eq!(files[2].path, None);
    assert_eq!(files[2].old_path.as_deref(), Some("src/old_file.rs"));
    assert_eq!((files[2].added, files[2].removed), (0, 1));

    assert_eq!(files[3].change, UnifiedDiffFileChange::Renamed);
    assert_eq!(files[3].old_path.as_deref(), Some("src/before.rs"));
    assert_eq!(files[3].path.as_deref(), Some("src/after.rs"));

    assert_eq!(files[4].change, UnifiedDiffFileChange::Binary);
    assert_eq!(files[4].path.as_deref(), Some("assets/logo.png"));

    #[component]
    fn RustDiffScene() -> impl IntoElement {
        let first_patch = "\
diff --git a/src/app.rs b/src/app.rs
index 1111111..2222222 100644
--- a/src/app.rs
+++ b/src/app.rs
@@ -1,2 +1,2 @@
-let count = 1;
+let count = 2;
 let done = true;
";
        view()
            .gap(px(12.))
            .child(
                code_diff()
                    .source(CodeDiffSource::Patch {
                        patch: first_patch.into(),
                        path: Some("src/app.rs".into()),
                        old_path: None,
                    })
                    .view_mode(CodeDiffViewMode::Unified)
                    .collapsible(true),
            )
            .child(
                code_diff()
                    .source(CodeDiffSource::Text {
                        before: Some("const value = 1;\n".into()),
                        after: Some("const value = 2;\nconst extra = true;\n".into()),
                        path: Some("src/calc.ts".into()),
                        old_path: None,
                        context_lines: Some(3.0),
                    })
                    .view_mode(CodeDiffViewMode::Split)
                    .collapsible(true),
            )
    }

    let mut config = EngineConfig::new(windowed_root::<RustDiffScene>());
    config.environment.os = Os::MacOs;
    config.environment.idiom = Idiom::Desktop;
    config.viewport = size(px(1000.), px(800.));
    let mut app = Headless::start(config).map_err(|err| err.to_string())?;

    let unified_toggle = "role:button[src/app.rs]";
    let split_toggle = "role:button[src/calc.ts]";
    app.wait_for(unified_toggle)?;
    app.wait_for(split_toggle)?;
    app.wait_for("text:+1")?;
    app.wait_for("text:−1")?;
    app.wait_for("text:+2")?;
    app.wait_for("text:let count = 2;")?;
    app.wait_for("text:const extra = true;")?;

    assert_eq!(
        app.screen().accessibility(Some(unified_toggle))?.and_then(|state| state.expanded),
        Some(true)
    );
    app.press(unified_toggle)?;
    app.settle();
    assert_eq!(
        app.screen().accessibility(Some(unified_toggle))?.and_then(|state| state.expanded),
        Some(false)
    );
    app.press(unified_toggle)?;
    app.settle();
    assert_eq!(
        app.screen().accessibility(Some(unified_toggle))?.and_then(|state| state.expanded),
        Some(true)
    );
    Ok(())
}

#[test]
fn code_diff_tsx_unified_split_source_stats_and_collapsible() -> Result<(), String> {
    let source = r#"
import { mount, signal, View, Text } from 'nsh';
import { Button, CodeDiff, splitUnifiedDiff } from 'astryx-nsh/native';

const multiPatch = [
  'diff --git a/src/a.ts b/src/a.ts',
  '--- a/src/a.ts',
  '+++ b/src/a.ts',
  '@@ -1 +1 @@',
  '-export const a = 1;',
  '+export const a = 2;',
  'diff --git a/src/b.ts b/src/b.ts',
  'new file mode 100644',
  '--- /dev/null',
  '+++ b/src/b.ts',
  '@@ -0,0 +1 @@',
  '+export const b = true;',
  '',
].join('\n');

const files = splitUnifiedDiff(multiPatch);

mount(() => {
  const mode = signal('unified');
  return View({
    style: { gap: 12, padding: 12 },
    children: [
      Text({ children: `splitCount:${files.length}:${files[0].change}:${files[1].change}` }),
      Button({
        label: 'Toggle mode',
        onClick: () => mode.set(mode() === 'unified' ? 'split' : 'unified'),
      }),
      CodeDiff({
        source: { before: 'const oldVal = 1;\n', after: 'const newVal = 2;\n', path: 'demo.ts' },
        get viewMode() { return mode(); },
        collapsible: true,
      }),
      CodeDiff({
        source: files[0],
        viewMode: 'split',
        collapsible: { defaultIsOpen: false },
      }),
    ],
  });
});
"#;

    let (mut app, _styles) = start_js(source, (1000.0, 800.0))?;
    app.wait_for("text:splitCount:2:modified:added")?;
    app.wait_for("role:button[demo.ts]")?;
    app.wait_for("role:button[src/a.ts]")?;
    assert_eq!(
        app.screen().accessibility(Some("role:button[demo.ts]"))?.and_then(|state| state.expanded),
        Some(true)
    );
    assert_eq!(
        app.screen().accessibility(Some("role:button[src/a.ts]"))?.and_then(|state| state.expanded),
        Some(false)
    );
    app.press("role:button[Toggle mode]")?;
    app.settle();
    app.wait_for("text:+1")?;
    app.wait_for("text:−1")?;
    app.press("role:button[demo.ts]")?;
    app.settle();
    assert_eq!(
        app.screen().accessibility(Some("role:button[demo.ts]"))?.and_then(|state| state.expanded),
        Some(false)
    );
    Ok(())
}

#[test]
fn rich_text_named_plugins_table_merge_and_extension_helpers() -> Result<(), String> {
    let source = r#"
import { mount, signal, View, Text } from 'nsh';
import {
  Button,
  RichTextEditor,
  RichTextEditorAutoLinkPlugin,
  RichTextEditorLinkPopoverPlugin,
  RichTextEditorSelectionToolbar,
  RichTextEditorTablePlugin,
  RichTextEditorToolbar,
  RichTextView,
} from 'astryx-nsh/native';

function makeMergedTable(label) {
  return JSON.stringify({
    root: {
      type: 'root',
      version: 1,
      children: [{
        type: 'table',
        version: 1,
        children: [
          {
            type: 'tablerow',
            version: 1,
            children: [{
              type: 'tablecell',
              headerState: 1,
              colSpan: 2,
              rowSpan: 1,
              version: 1,
              children: [{ type: 'paragraph', version: 1, children: [{ type: 'text', text: label, version: 1 }] }],
            }],
          },
          {
            type: 'tablerow',
            version: 1,
            children: [
              {
                type: 'tablecell',
                headerState: 0,
                colSpan: 1,
                rowSpan: 1,
                version: 1,
                children: [{ type: 'paragraph', version: 1, children: [{ type: 'text', text: 'A', version: 1 }] }],
              },
              {
                type: 'tablecell',
                headerState: 0,
                colSpan: 1,
                rowSpan: 1,
                version: 1,
                children: [{ type: 'paragraph', version: 1, children: [{ type: 'text', text: 'B', version: 1 }] }],
              },
            ],
          },
        ],
      }],
    },
  });
}

const PLUGIN_OFF = Object.freeze({ __astryxRichTextPluginOff: true });

mount(() => {
  const report = signal('idle');
  let editorHandle = null;

  return View({
    style: { gap: 12, padding: 12 },
    children: [
      RichTextEditor({
        label: 'Merged editor',
        defaultValue: '# NotHeading',
        toolbar: RichTextEditorToolbar({ label: 'Formatting bar' }),
        handleRef: (ref) => { editorHandle = ref; },
        plugins: {
          autoLink: RichTextEditorAutoLinkPlugin({ isEnabled: true }),
          table: RichTextEditorTablePlugin({ hasCellMerge: true }),
          linkPopover: RichTextEditorLinkPopoverPlugin({ hasNewTabLinks: true }),
          selectionToolbar: RichTextEditorSelectionToolbar({ hasNewTabLinks: true }),
          markdownShortcuts: PLUGIN_OFF,
        },
      }),
      RichTextView({
        value: makeMergedTable('MergedHeader'),
        plugins: {
          table: RichTextEditorTablePlugin({ hasCellMerge: true }),
        },
      }),
      RichTextView({
        value: makeMergedTable('SplitHeader'),
        plugins: {
          table: RichTextEditorTablePlugin({ hasCellMerge: false }),
        },
      }),
      Button({
        label: 'Inspect editor',
        onClick: () => {
          const parsed = JSON.parse(editorHandle.getJson());
          const firstBlock = parsed.root.children[0];
          report.set(`block:${firstBlock.type}:${firstBlock.children[0].text}`);
        },
      }),
      Text({ get children() { return report(); } }),
    ],
  });
});
"#;

    let (mut app, _styles) = start_js(source, (1000.0, 900.0))?;
    app.wait_for("role:button[Inspect editor]")?;
    app.wait_for("role:toolbar[Formatting bar]")?;
    app.wait_for("role:columnheader[MergedHeader]")?;
    app.wait_for("role:columnheader[SplitHeader]")?;
    app.press("role:button[Inspect editor]")?;
    app.settle();
    app.wait_for("text:block:paragraph:# NotHeading")?;
    let merged_header = bounds_of(&app, "role:columnheader[MergedHeader]")?;
    let split_header = bounds_of(&app, "role:columnheader[SplitHeader]")?;
    assert!(
        merged_header.2 > split_header.2 * 1.5,
        "expected merged colSpan=2 header to be wider than split colSpan=1 header: merged={merged_header:?}, split={split_header:?}"
    );

    let helper_output = run_bun_script(
        r#"
import { readFileSync } from 'node:fs';
const raw = readFileSync('src/components/rich-text.tsx', 'utf8');
const stripped = raw
  .replace(/import\s+type\s+\{[\s\S]*?\}\s+from\s+"nsh";/g, '')
  .replace(/import\s+\{[\s\S]*?\}\s+from\s+"astryx-nsh\/native";/g, `
    const RichTextEditor = () => null;
    const RichTextEditorAutoLinkPlugin = () => null;
    const RichTextEditorLinkPopoverPlugin = () => null;
    const RichTextEditorSelectionToolbar = () => null;
    const RichTextEditorTablePlugin = () => null;
    const RichTextEditorToolbar = () => null;
    const RichTextView = () => null;
    const displayUrl = (u) => u;
    const editorStateJsonToMarkdown = (j) => j;
    const isOpenableUrl = () => true;
    const markdownToEditorStateJson = (m) => m;
    const sanitizeUrl = (u) => u;
    const toLinkHref = (u) => u;
    const validateUrl = () => true;
  `);
const transpiler = new Bun.Transpiler({ loader: 'ts' });
const code = transpiler.transformSync(stripped);
const mod = await import(`data:text/javascript;base64,${Buffer.from(code).toString('base64')}`);
const okExt = mod.createRichTextExtension({ name: 'callout' });
let threw = false;
try {
  mod.createRichTextExtension({ name: 'bad', transform: () => {} });
} catch (err) {
  threw = err instanceof mod.RichTextExtensionError && err.capability === 'transform';
}
console.log(JSON.stringify({
  name: okExt.name,
  threw,
  off: Boolean(mod.RICHTEXT_PLUGIN_OFF.__astryxRichTextPluginOff),
}));
"#,
    )?;
    assert_eq!(helper_output, r#"{"name":"callout","threw":true,"off":true}"#);
    Ok(())
}

#[test]
fn table_grid_accessibility_and_sort_button_data_attributes() -> Result<(), String> {
    let source = r#"
import { mount, signal, View } from 'nsh';
import { Table, useTableSortable } from 'astryx-nsh/native';

const rows = [
  { id: 'r1', name: 'Bravo', score: 20 },
  { id: 'r2', name: 'Alpha', score: 10 },
];

const columns = [
  {
    key: 'name',
    header: 'Name',
    sortable: {
      sortKey: 'name',
      buttonDataAttributes: {
        'data-testid': 'sort-name-btn',
        'data-astryx-ignored': 'no',
      },
    },
  },
  { key: 'score', header: 'Score', align: 'end' },
];

const gridAccessibility = {
  mode: 'grid',
  plugin: () => ({ rowModel: 'flat' }),
};

mount(() => {
  const sort = signal([]);
  return View({
    style: { padding: 12 },
    children: Table({
      label: 'Grid parity table',
      data: rows,
      columns,
      idKey: 'id',
      accessibility: gridAccessibility,
      plugins: {
        sort: useTableSortable({
          get sort() { return sort(); },
          onSortChange: (next) => sort.set(next),
        }),
      },
    }),
  });
});
"#;

    let (mut app, _styles) = start_js(source, (800.0, 600.0))?;
    app.wait_for("role:grid[Grid parity table]")?;
    app.wait_for("id:sort-name-btn")?;
    app.press("id:sort-name-btn")?;
    app.settle();
    let sort_a11y = app.screen().accessibility(Some("id:sort-name-btn"))?;
    assert!(sort_a11y.is_some(), "expected sortable button accessibility node");
    app.wait_for("text:Alpha")?;

    let helper_output = run_bun_script(
        r#"
import { tableAccessibilityGrid } from './src/components/table/accessibility.ts';
const plugin = tableAccessibilityGrid.plugin();
const tableProps = plugin.transformTable({ htmlProps: { id: 't1' } });
const rowProps = plugin.transformBodyRow({ htmlProps: {} }, {}, 0, { kind: 'product' });
console.log(JSON.stringify({
  mode: tableAccessibilityGrid.mode,
  role: tableProps.htmlProps.role,
  tabIndex: rowProps.htmlProps.tabIndex,
}));
"#,
    )?;
    assert_eq!(helper_output, r#"{"mode":"grid","role":"grid","tabIndex":-1}"#);
    Ok(())
}

#[test]
fn app_shell_hidden_regions_keep_nav_mounted_and_hidden() -> Result<(), String> {
    let source = r#"
import { mount, signal, View, Text } from 'nsh';
import { AppShell, Button, SideNav, SideNavItem, TopNav } from 'astryx-nsh/native';

mount(() => {
  const hidden = signal(['topNav', 'sideNav']);
  return AppShell({
    get hiddenRegions() { return hidden(); },
    topNav: TopNav({
      title: 'Workspace',
      children: Text({ children: 'TopNavSentinel' }),
    }),
    sideNav: SideNav({
      label: 'Primary navigation',
      children: SideNavItem({ label: 'Dashboard' }),
    }),
    children: View({
      style: { padding: 12, gap: 8 },
      children: [
        Text({ children: 'MainContent' }),
        Button({
          label: 'Show regions',
          onClick: () => hidden.set([]),
        }),
      ],
    }),
  });
});
"#;

    let (mut app, _styles) = start_js(source, (1280.0, 800.0))?;
    app.wait_for("text:MainContent")?;
    assert!(
        !app.screen().matches("text:TopNavSentinel")?,
        "hidden topNav must be excluded from accessibility tree"
    );
    assert!(
        !app.screen().matches("text:Dashboard")?,
        "hidden sideNav must be excluded from accessibility tree"
    );
    app.press("role:button[Show regions]")?;
    app.settle();
    app.wait_for("text:TopNavSentinel")?;
    app.wait_for("text:Dashboard")?;
    Ok(())
}

#[test]
fn selector_render_trigger_preserves_popup_wiring_and_selection() -> Result<(), String> {
    let source = r#"
import { mount, signal, View, Text } from 'nsh';
import { Selector } from 'astryx-nsh/native';

mount(() => {
  const picked = signal('alpha');
  return View({
    style: { padding: 16, gap: 8 },
    children: [
      Selector({
        label: 'Environment',
        options: [
          { value: 'alpha', label: 'Alpha' },
          { value: 'beta', label: 'Beta' },
        ],
        get value() { return picked(); },
        onChange: (next) => picked.set(next),
        renderTrigger: (triggerProps) => View({
          testID: 'custom-trigger',
          ref: triggerProps.ref,
          role: triggerProps.role || 'button',
          accessibilityLabel: `${triggerProps['aria-label']}: ${picked()}`,
          accessibilityExpanded: triggerProps['aria-expanded'],
          onPress: triggerProps.onClick,
          onFocus: triggerProps.onFocus,
          children: Text({ get children() { return `Trigger:${picked()}`; } }),
        }),
      }),
      Text({ get children() { return `Picked:${picked()}`; } }),
    ],
  });
});
"#;

    let (mut app, _styles) = start_js(source, (800.0, 600.0))?;
    app.wait_for("id:custom-trigger")?;
    app.wait_for("text:Picked:alpha")?;
    app.press("id:custom-trigger")?;
    app.settle();
    app.wait_for("text:Beta")?;
    app.press("text:Beta")?;
    app.settle();
    app.wait_for("text:Picked:beta")?;
    Ok(())
}

#[test]
fn radio_list_is_clearable_and_file_input_sizes() -> Result<(), String> {
    let source = r#"
import { mount, signal, View, Text } from 'nsh';
import { FileInput, RadioList, RadioListItem } from 'astryx-nsh/native';

mount(() => {
  const clearableVal = signal('one');
  const fixedVal = signal('one');
  return View({
    style: { padding: 16, gap: 12 },
    children: [
      RadioList({
        label: 'Clearable choices',
        isClearable: true,
        get value() { return clearableVal(); },
        onChange: (next) => clearableVal.set(next),
        children: [
          RadioListItem({ value: 'one', label: 'ClearOne' }),
          RadioListItem({ value: 'two', label: 'ClearTwo' }),
        ],
      }),
      Text({ get children() { return `clearable:${clearableVal() || 'empty'}`; } }),
      RadioList({
        label: 'Fixed choices',
        isClearable: false,
        get value() { return fixedVal(); },
        onChange: (next) => fixedVal.set(next),
        children: [
          RadioListItem({ value: 'one', label: 'FixedOne' }),
        ],
      }),
      Text({ get children() { return `fixed:${fixedVal() || 'empty'}`; } }),
      FileInput({ label: 'Small file', size: 'sm', isLabelHidden: true, testID: 'fi-sm' }),
      FileInput({ label: 'Medium file', size: 'md', isLabelHidden: true, testID: 'fi-md' }),
      FileInput({ label: 'Large file', size: 'lg', isLabelHidden: true, testID: 'fi-lg' }),
    ],
  });
});
"#;

    let (mut app, _styles) = start_js(source, (800.0, 600.0))?;
    app.wait_for("text:clearable:one")?;
    app.press("role:radio[ClearOne]")?;
    app.settle();
    app.wait_for("text:clearable:empty")?;

    app.press("role:radio[FixedOne]")?;
    app.settle();
    app.wait_for("text:fixed:one")?;

    let sm = bounds_of(&app, "id:fi-sm")?;
    let md = bounds_of(&app, "id:fi-md")?;
    let lg = bounds_of(&app, "id:fi-lg")?;
    assert!((sm.3 - 28.0).abs() <= 1.0, "expected sm FileInput height ~28, got {sm:?}");
    assert!((md.3 - 32.0).abs() <= 1.0, "expected md FileInput height ~32, got {md:?}");
    assert!((lg.3 - 36.0).abs() <= 1.0, "expected lg FileInput height ~36, got {lg:?}");
    Ok(())
}

#[test]
fn tooltip_max_width_and_use_tooltip_hook() -> Result<(), String> {
    let source = r#"
import { mount, View, Text } from 'nsh';
import { Button, Tooltip } from 'astryx-nsh/native';

const longText = 'Long tooltip content designed to verify maxWidth constraints across valid and invalid lengths.';

mount(() => {
  return View({
    style: { padding: 40, gap: 40 },
    children: [
      Tooltip({
        isOpen: true,
        maxWidth: 180,
        content: Text({ children: longText, testID: 'tip-custom' }),
        children: Button({ label: 'Custom trigger' }),
      }),
      Tooltip({
        isOpen: true,
        maxWidth: -10,
        content: Text({ children: longText, testID: 'tip-fallback' }),
        children: Button({ label: 'Fallback trigger' }),
      }),
    ],
  });
});
"#;

    let (mut app, _styles) = start_js(source, (1000.0, 800.0))?;
    app.wait_for("id:tip-custom")?;
    app.wait_for("id:tip-fallback")?;
    app.wait(Duration::from_millis(20))?;
    let custom_bounds = bounds_of(&app, "id:tip-custom")?;
    let fallback_bounds = bounds_of(&app, "id:tip-fallback")?;
    assert!(
        custom_bounds.2 <= 181.0,
        "expected custom tooltip maxWidth <= 180, got {custom_bounds:?}"
    );
    assert!(
        fallback_bounds.2 > 180.0 && fallback_bounds.2 <= 301.0,
        "expected invalid maxWidth to fall back to 300px, got {fallback_bounds:?}"
    );

    let hook_output = run_bun_script(
        r#"
import { readFileSync } from 'node:fs';
const raw = readFileSync('src/components/tooltip.tsx', 'utf8');
const stripped = raw
  .replace(/import\s+\{[\s\S]*?\}\s+from\s+"nsh";/, `
    const cleanups = [];
    const cleanup = (fn) => cleanups.push(fn);
    const signal = (init) => {
      let val = init;
      const getter = () => val;
      getter.set = (next) => { val = next; };
      return getter;
    };
    const __jsx = (type, props) => ({ type, props });
  `)
  .replace(/import\s+\{[\s\S]*?\}\s+from\s+"astryx-nsh\/native";/, `
    const NativeTooltip = (props) => props;
  `);
const transpiler = new Bun.Transpiler({
  loader: 'tsx',
  tsconfig: JSON.stringify({ compilerOptions: { jsx: 'react', jsxFactory: '__jsx' } }),
});
const code = transpiler.transformSync(stripped);
const mod = await import(`data:text/javascript;base64,${Buffer.from(code).toString('base64')}`);
let shown = 0;
let hidden = 0;
const tip = mod.useTooltip({
  clickTrigger: 'toggle',
  maxWidth: 220,
  onShow: () => { shown += 1; },
  onHide: () => { hidden += 1; },
});
const initExpanded = tip.triggerProps['aria-expanded'];
tip.triggerProps.onClick();
const afterClick = tip.isOpen;
const afterClickExpanded = tip.triggerProps['aria-expanded'];
let prevented = false;
tip.triggerProps.onKeyDown({ key: 'Escape', preventDefault: () => { prevented = true; } });
const afterEscape = tip.isOpen;
const el = tip.renderTooltip('hello');
const disabledTip = mod.useTooltip({ clickTrigger: 'toggle', isEnabled: false });
disabledTip.show();
console.log(JSON.stringify({
  hasDesc: typeof tip.describedBy === 'string' && tip.describedBy.startsWith('astryx-tooltip-desc-'),
  initExpanded,
  afterClick,
  afterClickExpanded,
  prevented,
  afterEscape,
  shown,
  hidden,
  maxWidth: el.props.maxWidth,
  disabledOpen: disabledTip.isOpen,
}));
"#,
    )?;
    assert_eq!(
        hook_output,
        r#"{"hasDesc":true,"initExpanded":false,"afterClick":true,"afterClickExpanded":true,"prevented":true,"afterEscape":false,"shown":1,"hidden":1,"maxWidth":220,"disabledOpen":false}"#
    );
    Ok(())
}

#[test]
fn selectable_card_label_field_selects_on_focus() -> Result<(), String> {
    let source = r#"
import { mount, signal, View, Text } from 'nsh';
import { SelectableCard, TextInput } from 'astryx-nsh/native';

mount(() => {
  const selected = signal(false);
  const note = signal('');
  return View({
    style: { padding: 16, gap: 12 },
    children: [
      SelectableCard({
        label: 'Custom plan',
        get isSelected() { return selected(); },
        onChange: (next) => selected.set(next),
        labelField: TextInput({
          label: 'Plan name',
          get value() { return note(); },
          onChange: (next) => note.set(next),
        }),
        children: Text({ children: 'Plan details' }),
      }),
      Text({ get children() { return `selected:${selected()}`; } }),
    ],
  });
});
"#;

    let (mut app, _styles) = start_js(source, (800.0, 600.0))?;
    app.wait_for("text:selected:false")?;
    app.wait_for("role:textbox[Plan name]")?;
    app.press("role:textbox[Plan name]")?;
    app.settle();
    app.wait_for("text:selected:true")?;
    Ok(())
}

#[test]
fn tablist_and_switch_do_not_speak_raw_aria_describedby_ids() -> Result<(), String> {
    let source = r#"
import { mount, signal, View } from 'nsh';
import { TabList, Tab, Switch } from 'astryx-nsh/native';

mount(() => {
  const tab = signal('a');
  const on = signal(false);
  return View({
    style: { padding: 16, gap: 12 },
    children: [
      TabList({
        accessibilityLabel: 'Settings tabs',
        role: 'tablist',
        ariaDescription: 'Helpful description',
        ariaDescribedby: 'raw-tabs-help-id',
        get value() { return tab(); },
        onChange: (next) => tab.set(next),
        children: [
          Tab({ value: 'a', label: 'Alpha' }),
          Tab({ value: 'b', label: 'Beta' }),
        ],
      }),
      Switch({
        label: 'Alerts',
        description: 'Email notifications',
        ariaDescribedby: 'raw-switch-help-id',
        get isChecked() { return on(); },
        onChange: (next) => on.set(next),
      }),
    ],
  });
});
"#;

    let (mut app, _styles) = start_js(source, (800.0, 600.0))?;
    app.wait_for("role:tablist")?;
    app.wait_for("role:switch[Alerts]")?;

    let tablist_desc = app
        .screen()
        .accessibility_description("role:tablist")?
        .unwrap_or_default();
    let switch_desc = app
        .screen()
        .accessibility_description("role:switch[Alerts]")?
        .unwrap_or_default();
    assert!(
        !tablist_desc.contains("raw-tabs-help-id"),
        "TabList must not speak raw aria-describedby IDREF; got: {tablist_desc:?}"
    );
    assert!(
        !switch_desc.contains("raw-switch-help-id"),
        "Switch must not speak raw aria-describedby IDREF; got: {switch_desc:?}"
    );
    assert!(
        tablist_desc.contains("Helpful description"),
        "TabList must keep ariaDescription; got: {tablist_desc:?}"
    );
    assert!(
        switch_desc.contains("Email notifications"),
        "Switch must keep description; got: {switch_desc:?}"
    );
    Ok(())
}

#[test]
fn richtext_selection_toolbar_formats_selected_line_not_last_line() -> Result<(), String> {
    let source = r#"
import { mount, signal, View, Text } from 'nsh';
import {
  RichTextEditor,
  RichTextEditorToolbar,
  RichTextEditorSelectionToolbar,
} from 'astryx-nsh/native';

mount(() => {
  const latest = signal('');
  return View({
    style: { padding: 16, paddingTop: 120, gap: 8 },
    children: [
      RichTextEditor({
        label: 'Notes',
        defaultValue: JSON.stringify({
          root: {
            type: 'root',
            version: 1,
            children: [
              { type: 'paragraph', version: 1, children: [{ type: 'text', version: 1, text: 'first line', format: 0 }] },
              { type: 'paragraph', version: 1, children: [{ type: 'text', version: 1, text: 'second line', format: 0 }] },
            ],
          },
        }),
        onChange: (next) => latest.set(next),
        toolbar: RichTextEditorToolbar({ label: 'Editor bar' }),
        plugins: {
          selectionToolbar: RichTextEditorSelectionToolbar({}),
        },
      }),
      Text({ get children() { return `JSON:${latest()}`; } }),
    ],
  });
});
"#;

    let (mut app, _styles) = start_js(source, (900.0, 600.0))?;
    app.wait_for("label:Notes")?;
    app.press("label:Notes")?;
    app.settle();
    // Select "first" (0..5) on line 1 while line 2 is "second line".
    dispatch_selection(&mut app, "label:Notes", 0, 5)?;
    app.wait_for("role:button[Bold] >> nth=1")?;
    app.press("role:button[Bold] >> nth=1")?;
    app.settle();

    let texts: Vec<String> = app.screen().texts().into_iter().map(str::to_owned).collect();
    let json_raw = texts
        .iter()
        .find(|t| t.starts_with("JSON:"))
        .map(|t| t.trim_start_matches("JSON:"))
        .unwrap_or_default();
    let doc: serde_json::Value = serde_json::from_str(json_raw)
        .map_err(|err| format!("invalid editor JSON `{json_raw}`: {err}"))?;
    let paragraphs = doc["root"]["children"]
        .as_array()
        .ok_or_else(|| format!("missing root.children in {doc}"))?;
    assert_eq!(paragraphs.len(), 2, "expected 2 paragraphs: {doc}");
    let line1 = paragraphs[0]["children"]
        .as_array()
        .ok_or_else(|| format!("missing line 1 children: {doc}"))?;
    assert_eq!(line1[0]["text"], "first");
    assert_eq!(line1[0]["format"], 1, "selected word on line 1 must be bold");
    assert_eq!(line1[1]["text"], " line");
    assert_eq!(line1[1]["format"], 0, "unselected suffix on line 1 must stay unformatted");
    let line2 = paragraphs[1]["children"]
        .as_array()
        .ok_or_else(|| format!("missing line 2 children: {doc}"))?;
    assert_eq!(line2[0]["text"], "second line");
    assert_eq!(line2[0]["format"], 0, "line 2 must remain unformatted");
    Ok(())
}

#[test]
fn richtext_link_popover_and_selection_toolbar_stay_mounted_on_descendant_focus() -> Result<(), String> {
    let source = r#"
import { mount, View } from 'nsh';
import {
  RichTextEditor,
  RichTextEditorLinkPopoverPlugin,
  RichTextEditorSelectionToolbar,
} from 'astryx-nsh/native';

mount(() => {
  return View({
    style: { padding: 16, paddingTop: 120, gap: 8 },
    children: [
      RichTextEditor({
        label: 'Doc',
        defaultValue: JSON.stringify({
          root: {
            type: 'root',
            version: 1,
            children: [
              {
                type: 'paragraph',
                version: 1,
                children: [
                  {
                    type: 'link',
                    url: 'https://example.com',
                    version: 1,
                    children: [{ type: 'text', version: 1, text: 'Visit', format: 0 }],
                  },
                ],
              },
            ],
          },
        }),
        plugins: {
          linkPopover: RichTextEditorLinkPopoverPlugin({}),
          selectionToolbar: RichTextEditorSelectionToolbar({}),
        },
      }),
    ],
  });
});
"#;

    let (mut app, _styles) = start_js(source, (900.0, 600.0))?;
    app.wait_for("label:Doc")?;
    app.press("label:Doc")?;
    app.settle();
    // Move caret inside `[Visit](https://example.com)` so the link popover opens.
    dispatch_selection(&mut app, "label:Doc", 2, 2)?;
    app.wait_for("role:button[Edit link]")?;

    // Move focus into the popover via Alt+F10, then Tab to its child controls.
    app.press_key("alt+f10")?;
    app.settle();
    app.press_key("tab")?;
    app.settle();
    assert!(
        app.screen().id("role:button[Edit link]").is_ok(),
        "LinkPopover must stay mounted when focus moves to its child button"
    );

    // Escape dismisses LinkPopover and restores focus to the editor; then select text for SelectionToolbar.
    app.press_key("escape")?;
    app.settle();
    dispatch_selection(&mut app, "label:Doc", 1, 6)?;
    app.wait_for("role:button[Bold]")?;
    app.press_key("alt+f10")?;
    app.settle();
    app.press_key("tab")?;
    app.settle();
    assert!(
        app.screen().id("role:button[Bold]").is_ok(),
        "SelectionToolbar must stay mounted when focus moves to its child button"
    );
    Ok(())
}

#[test]
fn richtext_plugin_off_disables_list_and_table() -> Result<(), String> {
    let source = r#"
import { mount, signal, View, Text } from 'nsh';
import {
  RichTextView,
  RichTextEditor,
  RichTextEditorToolbar,
} from 'astryx-nsh/native';

const OFF = Object.freeze({ __astryxRichTextPluginOff: true });
const tableDoc = JSON.stringify({
  root: {
    type: 'root',
    version: 1,
    children: [
      {
        type: 'table',
        version: 1,
        children: [
          {
            type: 'tablerow',
            version: 1,
            children: [
              { type: 'tablecell', headerState: 1, version: 1, children: [{ type: 'paragraph', version: 1, children: [{ type: 'text', version: 1, text: 'ColA', format: 0 }] }] },
              { type: 'tablecell', headerState: 1, version: 1, children: [{ type: 'paragraph', version: 1, children: [{ type: 'text', version: 1, text: 'ColB', format: 0 }] }] },
            ],
          },
        ],
      },
    ],
  },
});

mount(() => {
  const emitted = signal('');
  return View({
    style: { padding: 16, gap: 12 },
    children: [
      RichTextView({
        value: tableDoc,
        plugins: { table: OFF },
      }),
      RichTextEditor({
        label: 'NoListOrTable',
        plugins: { list: OFF, table: OFF },
        onChange: (next) => emitted.set(next),
        toolbar: RichTextEditorToolbar({ label: 'No list bar' }),
      }),
      Text({ get children() { return `EMIT:${emitted()}`; } }),
    ],
  });
});
"#;

    let (mut app, _styles) = start_js(source, (900.0, 700.0))?;
    app.wait_for("label:NoListOrTable")?;
    assert!(
        app.screen().texts().iter().any(|t| t.contains("ColA")),
        "RichTextView must still display plain table cell text when table plugin is disabled"
    );
    assert!(
        app.screen().id("role:table").is_err(),
        "RichTextView must not render a table role when plugins.table is disabled"
    );
    app.press("label:NoListOrTable")?;
    app.settle();
    app.type_text("label:NoListOrTable", "- item one")?;
    app.settle();
    let texts: Vec<String> = app.screen().texts().into_iter().map(str::to_owned).collect();
    let emit = texts
        .iter()
        .find(|t| t.starts_with("EMIT:"))
        .cloned()
        .unwrap_or_default();
    assert!(
        !emit.contains(r#""type":"list""#),
        "RichTextEditor must not emit list nodes when plugins.list is disabled; got: {emit}"
    );
    Ok(())
}

#[test]
fn table_wrapper_resolves_plugin_default_accessibility_and_warns_on_conflict() -> Result<(), String> {
    let output = run_bun_script(
        r#"
import { readFileSync } from "node:fs";
const accRaw = readFileSync("src/components/table/accessibility.ts", "utf8");
const baseRaw = readFileSync("src/components/table/base-plugins.ts", "utf8");
const viewRaw = readFileSync("src/components/table/table-view.tsx", "utf8");
const warnings = [];
const origWarn = console.warn;
console.warn = (...args) => warnings.push(args.map(String).join(" "));
try {
  const transpiler = new Bun.Transpiler({
    loader: "tsx",
    tsconfig: JSON.stringify({ compilerOptions: { jsx: "react", jsxFactory: "__jsx" } }),
  });
  const accCode = transpiler.transformSync(accRaw.replace(/import\s+type\s+[\s\S]*?;\n/g, ""));
  const accMod = await import(`data:text/javascript;base64,${Buffer.from(accCode).toString("base64")}`);
  globalThis.__t_acc = accMod;
  const baseCode = transpiler.transformSync(
    baseRaw
      .replace(/import\s+type\s+[\s\S]*?;\n/g, "")
      .replace(/import\s+\{[\s\S]*?\}\s+from\s+"astryx-nsh\/native";/, `const tablePluginSlots = () => ["stickyColumns","columnResize","sortable","pagination"];`)
      .replace(/import\s+\{[\s\S]*?\}\s+from\s+"\.\/accessibility";/, `const nameTablePlugin = globalThis.__t_acc.nameTablePlugin;`)
  );
  const baseMod = await import(`data:text/javascript;base64,${Buffer.from(baseCode).toString("base64")}`);
  globalThis.__t_base = baseMod;
  const viewCode = transpiler.transformSync(
    viewRaw
      .replace(/import\s+\{\s*computed\s*\}\s+from\s+"nsh";/, `const computed = (fn) => () => fn(); const __jsx = (type, props) => ({ type, props });`)
      .replace(/import\s+\{[\s\S]*?\}\s+from\s+"astryx-nsh\/native";/, `const NativeTable = (props) => props;`)
      .replace(/import\s+\{[\s\S]*?\}\s+from\s+"\.\/base-plugins";/, `const orderedPlugins = globalThis.__t_base.orderedPlugins;`)
      .replace(/import\s+\{[\s\S]*?\}\s+from\s+"\.\/accessibility";/, `const { describeTableAccessibilitySource, resolveTableAccessibility } = globalThis.__t_acc;`)
      .replace(/import\s+type\s+[\s\S]*?;\n/g, "")
      .replace(/import\s+"\.\.\/web-attributes";/, "")
  );
  const viewMod = await import(`data:text/javascript;base64,${Buffer.from(viewCode).toString("base64")}`);

  const pluginGrid = { accessibility: { defaultModule: accMod.tableAccessibilityGrid } };
  const pluginTree = { accessibility: { defaultModule: { mode: "treeGrid", plugin: () => ({}) } } };

  const conflict = viewMod.Table({
    label: "T",
    data: [{ id: 1 }],
    columns: [{ key: "id", header: "ID" }],
    idKey: "id",
    plugins: { first: pluginGrid, second: pluginTree },
  });
  const optOut = viewMod.Table({
    label: "T",
    data: [{ id: 1 }],
    columns: [{ key: "id", header: "ID" }],
    idKey: "id",
    accessibility: null,
    plugins: { first: pluginGrid },
  });
  console.log(JSON.stringify({
    conflictMode: conflict.props.accessibility?.mode ?? null,
    optOutMode: optOut.props.accessibility ?? null,
    warningCount: warnings.length,
    hasConflictMsg: warnings.some((w) => w.includes('"first"') && w.includes('"second"') && w.includes("grid") && w.includes("treeGrid")),
  }));
} finally {
  console.warn = origWarn;
}
"#,
    )?;
    assert_eq!(
        output,
        r#"{"conflictMode":"grid","optOutMode":null,"warningCount":1,"hasConflictMsg":true}"#
    );
    Ok(())
}

#[test]
fn use_tooltip_reactive_options_and_anchored_hover_focus() -> Result<(), String> {
    let output = run_bun_script(
        r#"
import { readFileSync } from "node:fs";
const raw = readFileSync("src/components/tooltip.tsx", "utf8");
const stripped = raw
  .replace(/import\s+\{[\s\S]*?\}\s+from\s+"nsh";/, `
    export const __cleanups = [];
    const cleanup = (fn) => __cleanups.push(fn);
    const signal = (init) => {
      let val = init;
      const getter = () => val;
      getter.set = (next) => { val = next; };
      return getter;
    };
    const __jsx = (type, props) => ({ type, props });
  `)
  .replace(/import\s+\{[\s\S]*?\}\s+from\s+"astryx-nsh\/native";/, `
    const NativeTooltip = (props) => props;
  `);
const transpiler = new Bun.Transpiler({
  loader: "tsx",
  tsconfig: JSON.stringify({ compilerOptions: { jsx: "react", jsxFactory: "__jsx" } }),
});
const code = transpiler.transformSync(stripped);
const mod = await import(`data:text/javascript;base64,${Buffer.from(code).toString("base64")}`);

let enabled = true;
let controlled = undefined;
let placement = "above";
let clickTrigger = "none";
const tip = mod.useTooltip({
  get isEnabled() { return enabled; },
  get isOpen() { return controlled; },
  get placement() { return placement; },
  get clickTrigger() { return clickTrigger; },
  delay: 0,
});
const noneHasOnClick = tip.triggerProps.onClick !== undefined;
const noneExpanded = tip.triggerProps["aria-expanded"] ?? null;
clickTrigger = "toggle";
const toggleHasOnClick = typeof tip.triggerProps.onClick === "function";
const toggleInitExpanded = tip.triggerProps["aria-expanded"];
tip.triggerProps.onClick();
const toggleAfterClickExpanded = tip.triggerProps["aria-expanded"];
tip.hide();
const fakeAnchor = { id: 42 };
tip.triggerProps.ref(fakeAnchor);
tip.triggerProps.onMouseEnter();
const hoveredOpen = tip.isOpen;
const el1 = tip.renderTooltip("Tip");
tip.triggerProps.onFocus();
const focusedOpen = tip.isOpen;
tip.triggerProps.onBlur();
const blurredOpen = tip.isOpen;
enabled = false;
placement = "below";
const el2 = tip.renderTooltip("Tip");
const delayCleanupsStart = mod.__cleanups.length;
const delayTip = mod.useTooltip({ delay: 50 });
const registeredCleanup = mod.__cleanups.length - delayCleanupsStart;
delayTip.triggerProps.onMouseEnter();
for (const fn of mod.__cleanups.slice(delayCleanupsStart)) fn();
await new Promise((resolve) => setTimeout(resolve, 80));
console.log(JSON.stringify({
  hasRef: typeof tip.triggerProps.ref === "function",
  noneHasOnClick,
  noneExpanded,
  toggleHasOnClick,
  toggleInitExpanded,
  toggleAfterClickExpanded,
  hoveredOpen,
  anchorForwarded: el1.props.anchorRef === fakeAnchor,
  focusedOpen,
  blurredOpen,
  disabledOpen: tip.isOpen,
  updatedEnabled: el2.props.isEnabled,
  updatedPlacement: el2.props.placement,
  registeredCleanup,
  delayedAfterCleanupOpen: delayTip.isOpen,
}));
"#,
    )?;
    assert_eq!(
        output,
        r#"{"hasRef":true,"noneHasOnClick":false,"noneExpanded":null,"toggleHasOnClick":true,"toggleInitExpanded":false,"toggleAfterClickExpanded":true,"hoveredOpen":true,"anchorForwarded":true,"focusedOpen":true,"blurredOpen":false,"disabledOpen":false,"updatedEnabled":false,"updatedPlacement":"below","registeredCleanup":1,"delayedAfterCleanupOpen":false}"#
    );
    Ok(())
}

#[test]
fn selectable_card_label_field_host_hides_counter_without_affecting_body() -> Result<(), String> {
    let source = r#"
import { mount, signal, View } from 'nsh';
import { LabelFieldHost, SelectableCard, TextArea } from 'astryx-nsh/native';

mount(() => {
  const selected = signal(false);
  return View({
    style: { padding: 16, gap: 12 },
    children: [
      SelectableCard({
        label: 'Plan',
        get isSelected() { return selected(); },
        onChange: (next) => selected.set(next),
        labelField: LabelFieldHost({
          children: TextArea({
            label: 'Header note',
            maxLength: 50,
            value: '',
            onChange: () => {},
          }),
        }),
        children: TextArea({
          label: 'Body note',
          maxLength: 80,
          value: '',
          onChange: () => {},
        }),
      }),
    ],
  });
});
"#;

    let (mut app, _styles) = start_js(source, (800.0, 600.0))?;
    app.wait_for("role:textbox[Header note]")?;
    app.wait_for("role:textbox[Body note]")?;
    assert!(
        !app.screen().shows("0/50"),
        "TextArea inside SelectableCard labelField must suppress its character counter"
    );
    assert!(
        app.screen().shows("0/80"),
        "TextArea inside SelectableCard body children must keep its character counter"
    );
    Ok(())
}

#[test]
fn selector_render_trigger_keeps_host_wrappers_stable_across_open_and_navigation() -> Result<(), String> {
    let source = r#"
import { mount, signal, View } from 'nsh';
import { Button, Selector } from 'astryx-nsh/native';

mount(() => {
  const picked = signal('alpha');
  return View({
    style: { padding: 16, gap: 8 },
    children: [
      Selector({
        label: 'Env',
        hasSearch: false,
        options: [
          { value: 'alpha', label: 'Alpha' },
          { value: 'beta', label: 'Beta' },
        ],
        get value() { return picked(); },
        onChange: (next) => picked.set(next),
        renderTrigger: (p) =>
          Button({
            testID: 'sel-btn',
            label: 'Pick',
            onClick: p.onClick,
          }),
      }),
    ],
  });
});
"#;

    let (mut app, _styles) = start_js(source, (800.0, 600.0))?;
    app.wait_for("id:sel-btn")?;
    let chain_of = |a: &Headless| -> Result<Vec<NodeId>, String> {
        let id = a.screen().id("id:sel-btn")?;
        let nodes = a.screen().layout_nodes();
        let mut chain = vec![id];
        let mut cur = nodes.iter().find(|n| n.id == id).map(|n| n.parent);
        for _ in 0..4 {
            if let Some(cid) = cur {
                chain.push(cid);
                cur = nodes.iter().find(|n| n.id == cid).map(|n| n.parent);
            } else {
                break;
            }
        }
        Ok(chain)
    };

    let before = chain_of(&app)?;
    app.press("id:sel-btn")?;
    app.settle();
    app.wait_for("role:option[Alpha]")?;
    let after_open = chain_of(&app)?;
    app.press_key("down")?;
    app.settle();
    let after_down = chain_of(&app)?;

    // The trigger Button and its outer host_ref / bind_trigger wrappers must not be recreated.
    assert_eq!(
        before, after_open,
        "Entire trigger + wrapper NodeId chain must stay stable on open"
    );
    assert_eq!(
        before, after_down,
        "Entire trigger + wrapper NodeId chain must stay stable on ArrowDown"
    );
    Ok(())
}

#[test]
fn selector_nested_explicit_popover_updates_aria_expanded() -> Result<(), String> {
    let source = r#"
import { mount, signal, Text, View } from 'nsh';
import { Button, Popover, Selector } from 'astryx-nsh/native';

mount(() => {
  const picked = signal('alpha');
  return View({
    style: { padding: 16, gap: 8 },
    children: [
      Selector({
        label: 'Env',
        hasSearch: false,
        options: [
          { value: 'alpha', label: 'Alpha' },
          { value: 'beta', label: 'Beta' },
        ],
        get value() { return picked(); },
        onChange: (next) => picked.set(next),
        renderTrigger: (p) =>
          Button({
            testID: 'sel-btn',
            label: 'Pick',
            onClick: p.onClick,
          }),
        renderOption: (opt) =>
          opt.value === 'alpha'
            ? View({
                style: { flexDirection: 'row', alignItems: 'center', gap: 8 },
                children: [
                  Text({ children: opt.label }),
                  Popover({
                    content: 'Nested body',
                    children: (t) =>
                      View({
                        testID: 'nested-pop-state',
                        role: 'button',
                        accessibilityLabel: 'Nested popover state',
                        get accessibilityState() { return { expanded: t['aria-expanded'] }; },
                        style: { flexDirection: 'row', alignItems: 'center', gap: 4 },
                        children: [
                          Button({
                            testID: 'nested-pop-btn',
                            label: 'Details',
                            ref: t.ref,
                            onClick: t.onClick,
                          }),
                          Text({ get children() { return `nested-exp=${t['aria-expanded']}`; } }),
                        ],
                      }),
                  }),
                ],
              })
            : Text({ children: opt.label }),
      }),
    ],
  });
});
"#;

    let (mut app, _styles) = start_js(source, (800.0, 600.0))?;
    app.wait_for("id:sel-btn")?;
    app.press("id:sel-btn")?;
    app.settle();
    app.wait_for("id:nested-pop-btn")?;
    app.wait_for("text:nested-exp=false")?;
    assert_eq!(
        app.screen()
            .accessibility(Some("id:nested-pop-state"))?
            .and_then(|state| state.expanded),
        Some(false)
    );

    app.press("id:nested-pop-btn")?;
    app.settle();
    app.wait_for("text:Nested body")?;
    app.wait_for("text:nested-exp=true")?;
    assert_eq!(
        app.screen()
            .accessibility(Some("id:nested-pop-state"))?
            .and_then(|state| state.expanded),
        Some(true)
    );

    app.press_key("escape")?;
    app.wait_for_gone("text:Nested body", Duration::from_secs(2))?;
    app.wait_for("text:nested-exp=false")?;
    assert_eq!(
        app.screen()
            .accessibility(Some("id:nested-pop-state"))?
            .and_then(|state| state.expanded),
        Some(false)
    );
    Ok(())
}

#[test]
fn popover_explicit_js_trigger_stays_mounted_and_updates_aria_expanded() -> Result<(), String> {
    let source = r#"
import { mount, Text, View } from 'nsh';
import { Button, Popover } from 'astryx-nsh/native';

mount(() => {
  return View({
    style: { padding: 16, gap: 8 },
    children: [
      Popover({
        content: 'Explicit body',
        children: (t) =>
          View({
            testID: 'pop-state',
            role: 'button',
            accessibilityLabel: 'Popover state',
            get accessibilityState() { return { expanded: t['aria-expanded'] }; },
            style: { flexDirection: 'row', alignItems: 'center', gap: 4 },
            children: [
              Button({
                testID: 'pop-btn',
                label: 'Toggle',
                ref: t.ref,
                onClick: t.onClick,
              }),
              Text({ get children() { return `pop-exp=${t['aria-expanded']}`; } }),
            ],
          }),
      }),
    ],
  });
});
"#;

    let (mut app, _styles) = start_js(source, (800.0, 600.0))?;
    app.wait_for("id:pop-btn")?;
    app.wait_for("text:pop-exp=false")?;
    let chain_of = |a: &Headless| -> Result<Vec<NodeId>, String> {
        let id = a.screen().id("id:pop-btn")?;
        let nodes = a.screen().layout_nodes();
        let mut chain = vec![id];
        let mut cur = nodes.iter().find(|n| n.id == id).map(|n| n.parent);
        for _ in 0..4 {
            if let Some(cid) = cur {
                chain.push(cid);
                cur = nodes.iter().find(|n| n.id == cid).map(|n| n.parent);
            } else {
                break;
            }
        }
        Ok(chain)
    };

    let before = chain_of(&app)?;
    assert_eq!(
        app.screen()
            .accessibility(Some("id:pop-state"))?
            .and_then(|state| state.expanded),
        Some(false)
    );

    app.press("id:pop-btn")?;
    app.settle();
    app.wait_for("text:Explicit body")?;
    app.wait_for("text:pop-exp=true")?;
    assert_eq!(
        app.screen()
            .accessibility(Some("id:pop-state"))?
            .and_then(|state| state.expanded),
        Some(true)
    );
    assert_eq!(
        before,
        chain_of(&app)?,
        "Plain JS Popover trigger + wrapper NodeId chain must stay stable on open"
    );

    app.press_key("escape")?;
    app.wait_for_gone("text:Explicit body", Duration::from_secs(2))?;
    app.wait_for("text:pop-exp=false")?;
    assert_eq!(
        app.screen()
            .accessibility(Some("id:pop-state"))?
            .and_then(|state| state.expanded),
        Some(false)
    );
    assert_eq!(
        before,
        chain_of(&app)?,
        "Plain JS Popover trigger + wrapper NodeId chain must stay stable on close"
    );
    Ok(())
}

#[test]
fn multi_selector_render_trigger_keeps_host_wrappers_stable_across_open() -> Result<(), String> {
    let source = r#"
import { mount, signal, View } from 'nsh';
import { Button, MultiSelector } from 'astryx-nsh/native';

mount(() => {
  const picked = signal(['alpha']);
  return View({
    style: { padding: 16, gap: 8 },
    children: [
      MultiSelector({
        label: 'Tags',
        hasSearch: false,
        options: [
          { value: 'alpha', label: 'Alpha' },
          { value: 'beta', label: 'Beta' },
        ],
        get value() { return picked(); },
        onChange: (next) => picked.set(next),
        renderTrigger: (p) =>
          Button({
            testID: 'multi-sel-btn',
            label: 'Pick tags',
            onClick: p.onClick,
          }),
      }),
    ],
  });
});
"#;

    let (mut app, _styles) = start_js(source, (800.0, 600.0))?;
    app.wait_for("id:multi-sel-btn")?;
    let chain_of = |a: &Headless| -> Result<Vec<NodeId>, String> {
        let id = a.screen().id("id:multi-sel-btn")?;
        let nodes = a.screen().layout_nodes();
        let mut chain = vec![id];
        let mut cur = nodes.iter().find(|n| n.id == id).map(|n| n.parent);
        for _ in 0..4 {
            if let Some(cid) = cur {
                chain.push(cid);
                cur = nodes.iter().find(|n| n.id == cid).map(|n| n.parent);
            } else {
                break;
            }
        }
        Ok(chain)
    };

    let before = chain_of(&app)?;
    app.press("id:multi-sel-btn")?;
    app.settle();
    app.wait_for("role:option[Alpha]")?;
    let after_open = chain_of(&app)?;
    app.press_key("down")?;
    app.settle();
    let after_down = chain_of(&app)?;

    assert_eq!(
        before, after_open,
        "MultiSelector trigger + wrapper NodeId chain must stay stable on open"
    );
    assert_eq!(
        before, after_down,
        "MultiSelector trigger + wrapper NodeId chain must stay stable on ArrowDown"
    );
    Ok(())
}
