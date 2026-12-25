#![cfg(not(target_arch = "wasm32"))]

use astryx_nsh::{
    CodeDiffSource, CodeDiffViewMode, UnifiedDiffFileChange, code_diff, split_unified_diff,
};
use nsh_core::{
    MountItem, NodeId, ViewStyle,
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
