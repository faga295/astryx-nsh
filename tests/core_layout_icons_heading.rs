#![cfg(not(target_arch = "wasm32"))]

use nsh_core::{
    MountItem, NodeId, ViewKind,
    canvas::{CanvasOp, Paint},
    geometry::{px, size},
    platform::{ColorScheme, Idiom, Os},
};
use nsh_engine::{Bundle, EngineConfig};
use nsh_testing::Headless;
use std::{
    collections::HashMap,
    path::Path,
    process::Command,
    sync::{Arc, Mutex},
    time::Duration,
};

#[derive(Default, Clone)]
struct CanvasInfo {
    has_fill: bool,
    has_stroke: bool,
}

type CanvasMap = Arc<Mutex<HashMap<NodeId, CanvasInfo>>>;

fn start_js(source: &str, width: f32, height: f32) -> Result<(Headless, CanvasMap), String> {
    let mut config = EngineConfig::new(Bundle::source(source.to_owned()));
    config.ui_sets = astryx_nsh::package_ui_sets();
    config.environment.os = Os::MacOs;
    config.environment.idiom = Idiom::Desktop;
    config.environment.color_scheme = ColorScheme::Light;
    config.environment.window = size(px(width), px(height));
    config.viewport = size(px(width), px(height));
    let mut app = Headless::start(config).map_err(|error| error.to_string())?;
    let canvases: CanvasMap = Arc::new(Mutex::new(HashMap::new()));
    let tracked = Arc::clone(&canvases);
    app.observe(move |_step, batch| {
        let mut map = tracked.lock().unwrap();
        for item in &batch.items {
            match item {
                MountItem::Canvas { id, drawing } => {
                    let mut info = CanvasInfo::default();
                    for op in &drawing.ops {
                        match op {
                            CanvasOp::FillStyle(Paint::Color(_)) | CanvasOp::Fill(_, _) => {
                                info.has_fill = true;
                            }
                            CanvasOp::StrokeStyle(Paint::Color(_)) | CanvasOp::Stroke(_) => {
                                info.has_stroke = true;
                            }
                            _ => {}
                        }
                    }
                    map.insert(*id, info);
                }
                MountItem::Delete { id } => {
                    map.remove(id);
                }
                _ => {}
            }
        }
    });
    app.set_viewport(size(px(width), px(height)))?;
    Ok((app, canvases))
}

fn descendant_canvases(
    app: &Headless,
    canvases: &CanvasMap,
    selector: &str,
) -> Result<Vec<(NodeId, f32, f32, CanvasInfo)>, String> {
    let root = app.screen().id(selector)?;
    let nodes = app.screen().layout_nodes();
    let map = canvases.lock().unwrap();
    let mut out = Vec::new();
    for node in &nodes {
        if node.kind != ViewKind::Canvas {
            continue;
        }
        let mut cursor = Some(node.id);
        while let Some(id) = cursor {
            if id == root {
                out.push((
                    node.id,
                    node.bounds.size.width.0,
                    node.bounds.size.height.0,
                    map.get(&node.id).cloned().unwrap_or_default(),
                ));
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
fn issue_99_components_respect_parent_flex_centering_and_stretch() -> Result<(), String> {
    let source = r#"
import { mount, View } from 'nsh';
import {
  Button, CodeBlock, Heading, HoverCard, Kbd,
  SegmentedControl, SegmentedControlItem, Stack, Text, Thumbnail, Toast, Tooltip, VStack
} from 'astryx-nsh/native';

function stage(id, child) {
  return View({
    testID: id,
    style: {
      width: 600,
      height: 220,
      flexDirection: 'row',
      alignItems: 'center',
      justifyContent: 'center',
      padding: 24,
    },
    children: [child],
  });
}

mount(() => View({
  style: { width: 640, gap: 12 },
  children: [
    stage('stage-btn', Button({ testID: 'center-btn', label: 'Action' })),
    stage('stage-tooltip', Tooltip({ content: 'Hint', children: Button({ testID: 'center-tooltip-btn', label: 'Hover me' }) })),
    stage('stage-hovercard', HoverCard({ content: Text({ children: 'Card' }), children: Button({ testID: 'center-hover-btn', label: '@user' }) })),
    stage('stage-toast', Toast({ testID: 'center-toast', body: 'Saved', isAutoHide: false })),
    stage('stage-kbd', Kbd({ testID: 'center-kbd', keys: 'mod+k' })),
    stage('stage-codeblock', CodeBlock({ testID: 'center-codeblock', code: 'const x = 1;', language: 'typescript' })),
    stage('stage-thumbnail', Thumbnail({ testID: 'center-thumbnail', label: 'Preview' })),
    stage('stage-segmented', SegmentedControl({
      testID: 'center-segmented',
      label: 'Mode',
      value: 'a',
      children: [
        SegmentedControlItem({ value: 'a', label: 'One' }),
        SegmentedControlItem({ value: 'b', label: 'Two' }),
      ],
    })),
    stage('stage-text', Text({ testID: 'center-text', children: 'Centered text' })),
    stage('stage-heading', Heading({ testID: 'center-heading', level: 4, children: 'Centered heading' })),

    VStack({
      testID: 'vstack-stretch',
      width: 400,
      gap: 8,
      children: [
        Button({ testID: 'stretch-btn', label: 'Apply' }),
      ],
    }),

    View({
      testID: 'vstack-center',
      style: { width: 400 },
      children: [
        Stack({
          direction: 'vertical',
          width: 400,
          gap: 8,
          hAlign: 'center',
          children: [
            Heading({ testID: 'stack-h4', level: 4, children: 'Centered content' }),
            Text({ testID: 'stack-text', children: '1 : 1' }),
            Button({ testID: 'stack-btn', label: 'Open gallery' }),
            SegmentedControl({
              testID: 'stack-seg-auto',
              label: 'Auto mode',
              value: 'en',
              children: [
                SegmentedControlItem({ value: 'en', label: 'EN' }),
                SegmentedControlItem({ value: 'zh', label: 'ZH' }),
              ],
            }),
            SegmentedControl({
              testID: 'stack-seg-fill',
              label: 'Fill mode',
              value: 'en',
              layout: 'fill',
              children: [
                SegmentedControlItem({ value: 'en', label: 'EN' }),
                SegmentedControlItem({ value: 'zh', label: 'ZH' }),
              ],
            }),
          ],
        }),
      ],
    }),
  ],
}));
"#;

    let (mut app, _) = start_js(source, 700., 3600.)?;
    app.wait_for("id:stack-seg-fill")?;
    app.wait(Duration::from_millis(80))?;

    for (stage_id, child_id) in [
        ("id:stage-btn", "id:center-btn"),
        ("id:stage-tooltip", "id:center-tooltip-btn"),
        ("id:stage-hovercard", "id:center-hover-btn"),
        ("id:stage-toast", "id:center-toast"),
        ("id:stage-kbd", "id:center-kbd"),
        ("id:stage-codeblock", "id:center-codeblock"),
        ("id:stage-thumbnail", "id:center-thumbnail"),
        ("id:stage-segmented", "id:center-segmented"),
        ("id:stage-text", "id:center-text"),
        ("id:stage-heading", "id:center-heading"),
    ] {
        let stage = app
            .screen()
            .layout(stage_id)?
            .ok_or_else(|| format!("missing {stage_id}"))?
            .bounds;
        let child = app
            .screen()
            .layout(child_id)?
            .ok_or_else(|| format!("missing {child_id}"))?
            .bounds;
        let stage_cy = stage.origin.y.0 + stage.size.height.0 / 2.0;
        let child_cy = child.origin.y.0 + child.size.height.0 / 2.0;
        assert!(
            (stage_cy - child_cy).abs() <= 2.0,
            "{child_id} did not vertically center inside {stage_id}: stage={stage:?} (cy={stage_cy}), child={child:?} (cy={child_cy})"
        );
    }

    let stretch_btn = app
        .screen()
        .layout("id:stretch-btn")?
        .ok_or("missing stretch-btn")?
        .bounds;
    assert!(
        (stretch_btn.size.width.0 - 400.0).abs() <= 2.0,
        "Button inside default VStack must stretch to 400pt, got {:?}",
        stretch_btn
    );

    let vstack_center = app
        .screen()
        .layout("id:vstack-center")?
        .ok_or("missing vstack-center")?
        .bounds;
    let stack_cx = vstack_center.origin.x.0 + vstack_center.size.width.0 / 2.0;

    for (child_id, max_intrinsic_w) in [
        ("id:stack-h4", 260.0_f32),
        ("id:stack-text", 120.0_f32),
        ("id:stack-btn", 220.0_f32),
        ("id:stack-seg-auto", 260.0_f32),
    ] {
        let child = app
            .screen()
            .layout(child_id)?
            .ok_or_else(|| format!("missing {child_id}"))?
            .bounds;
        let child_cx = child.origin.x.0 + child.size.width.0 / 2.0;
        assert!(
            child.size.width.0 < max_intrinsic_w,
            "{child_id} stretched instead of keeping intrinsic width inside hAlign='center' Stack: {child:?}"
        );
        assert!(
            (child_cx - stack_cx).abs() <= 2.0,
            "{child_id} did not horizontally center inside hAlign='center' Stack (cx={stack_cx}): {child:?} (child_cx={child_cx})"
        );
    }

    let fill_seg = app
        .screen()
        .layout("id:stack-seg-fill")?
        .ok_or("missing stack-seg-fill")?
        .bounds;
    assert!(
        (fill_seg.size.width.0 - 400.0).abs() <= 2.0,
        "SegmentedControl layout='fill' must still stretch to 400pt, got {:?}",
        fill_seg
    );

    Ok(())
}

#[test]
fn issue_100_missing_builtin_icons_render_and_register_in_theme() -> Result<(), String> {
    let added_icons = [
        "scissors",
        "cut",
        "clipboard",
        "paste",
        "arrowLeft",
        "bookmarkFilled",
        "speaker",
        "volume",
        "audio",
        "folder",
        "helpCircle",
        "help",
        "userCircle",
        "apps",
        "grid",
        "layoutGrid",
        "user",
        "person",
        "refresh",
        "rotateCcw",
        "thumbsUp",
        "thumbsDown",
    ];

    let mut items: Vec<String> = added_icons
        .iter()
        .map(|name| format!("View({{ testID: 'icon-{name}', children: [Icon({{ icon: '{name}' }})] }})"))
        .collect();
    items.push("View({ testID: 'icon-bookmark-outline', children: [Icon({ icon: 'bookmark' })] })".into());

    let source = format!(
        r#"
import {{ mount, Text, View }} from 'nsh';
import {{ Icon }} from 'astryx-nsh/native';
mount(() => View({{ style: {{ padding: 16, flexDirection: 'row', flexWrap: 'wrap', gap: 8 }}, children: [
  {},
  Text({{ children: 'icons-ready' }})
]}}));
"#,
        items.join(",\n  ")
    );

    let (mut app, canvases) = start_js(&source, 800., 600.)?;
    app.wait_for("icons-ready")?;
    app.wait(Duration::from_millis(60))?;

    for name in added_icons {
        let found = descendant_canvases(&app, &canvases, &format!("id:icon-{name}"))?;
        assert_eq!(
            found.len(),
            1,
            "built-in icon {name:?} failed to render an SVG canvas"
        );
        assert_eq!(
            (found[0].1, found[0].2),
            (20.0, 20.0),
            "built-in icon {name:?} should default to 20x20, got {}x{}",
            found[0].1,
            found[0].2
        );
        assert!(
            found[0].3.has_stroke || found[0].3.has_fill,
            "built-in icon {name:?} produced no paint ops"
        );
    }

    let filled = descendant_canvases(&app, &canvases, "id:icon-bookmarkFilled")?;
    assert!(
        filled[0].3.has_fill,
        "bookmarkFilled must paint a filled bookmark path"
    );
    let outline = descendant_canvases(&app, &canvases, "id:icon-bookmark-outline")?;
    assert!(
        !outline[0].3.has_fill && outline[0].3.has_stroke,
        "outline bookmark must paint stroke only"
    );

    // Verify src/components/theme.tsx registers every new built-in icon in iconNames
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let theme_tsx_path = root.join("src/components/theme.tsx");
    let transpile_script = format!(
        r#"
import {{ readFileSync }} from 'node:fs';
const raw = readFileSync({:?}, 'utf8')
  .replace(/export \{{[\s\S]*?\}} from "astryx-nsh\/SyntaxTheme";/, '');
const transpiler = new Bun.Transpiler({{
  loader: 'tsx',
  tsconfig: JSON.stringify({{
    compilerOptions: {{
      jsx: 'react',
      jsxFactory: '__jsx',
    }}
  }})
}});
console.log(transpiler.transformSync(raw));
"#,
        theme_tsx_path.to_string_lossy()
    );
    let output = Command::new("bun")
        .arg("-e")
        .arg(&transpile_script)
        .output()
        .map_err(|e| format!("failed to invoke bun: {e}"))?;
    if !output.status.success() {
        return Err(format!(
            "bun transpile failed: {}",
            String::from_utf8_lossy(&output.stderr)
        ));
    }
    let transpiled = String::from_utf8(output.stdout).map_err(|e| e.to_string())?;
    let inlined = transpiled
        .replace("export function ", "function ")
        .replace("export { MediaTheme };", "");
    let overrides: Vec<String> = added_icons
        .iter()
        .map(|name| format!("{name}: () => Text({{ children: 'THEME-{name}' }})"))
        .collect();
    let rendered: Vec<String> = added_icons
        .iter()
        .map(|name| format!("Icon({{ icon: '{name}' }})"))
        .collect();
    let theme_bundle = format!(
        r#"
import {{ mount, Text }} from 'nsh';
function __jsx(type, props, ...children) {{
  const next = Object.assign({{}}, props || {{}});
  if (children.length === 1) next.children = children[0];
  else if (children.length > 1) next.children = children;
  return type(next);
}}
{inlined}
mount(() => {{
  const custom = defineTheme({{
    name: 'issue-100',
    icons: {{
      {}
    }}
  }});
  return Theme({{
    theme: custom,
    children: [
      {},
      Text({{ children: 'theme-ready' }})
    ]
  }});
}});
"#,
        overrides.join(",\n      "),
        rendered.join(",\n      ")
    );

    let (mut theme_app, _) = start_js(&theme_bundle, 800., 600.)?;
    theme_app.wait_for("theme-ready")?;
    theme_app.wait(Duration::from_millis(60))?;
    let texts = theme_app.screen().texts();
    let missing: Vec<&str> = added_icons
        .into_iter()
        .filter(|name| !texts.iter().any(|t| *t == format!("THEME-{name}")))
        .collect();
    assert!(
        missing.is_empty(),
        "theme.tsx iconNames dropped new built-in icon overrides: {missing:?}"
    );

    Ok(())
}

#[test]
fn issue_101_tsx_icon_inside_button_icon_button_and_toggle_button_respects_slot_size()
-> Result<(), String> {
    let source = r#"
import { mount, signal, View } from 'nsh';
import { Button, Icon, IconButton, ToggleButton } from 'astryx-nsh/native';

mount(() => {
  const pressed = signal(false);
  const dynamicSize = signal('md');
  return View({
    style: { padding: 16, gap: 12 },
    children: [
      View({ testID: 'standalone-icon', children: [Icon({ icon: 'wrench' })] }),
      Button({ testID: 'btn-sm', size: 'sm', label: 'Small', icon: Icon({ icon: 'wrench' }) }),
      Button({ testID: 'btn-md', size: 'md', label: 'Medium', icon: Icon({ icon: 'wrench' }) }),
      Button({ testID: 'btn-lg', size: 'lg', label: 'Large', icon: Icon({ icon: 'wrench' }) }),
      IconButton({ testID: 'icon-btn-md', label: 'Settings', icon: Icon({ icon: 'wrench' }) }),
      IconButton({ testID: 'icon-btn-lg', size: 'lg', label: 'Large settings', icon: Icon({ icon: 'wrench' }) }),
      IconButton({ testID: 'icon-btn-explicit-lg', label: 'Explicit', icon: Icon({ icon: 'wrench', size: 'lg' }) }),
      ToggleButton({
        testID: 'toggle-btn',
        label: 'Bookmark',
        get isPressed() { return pressed(); },
        onPressedChange: (next) => pressed.set(next),
        icon: Icon({ icon: 'bookmark' }),
        pressedIcon: Icon({ icon: 'bookmarkFilled' }),
      }),
      Button({
        testID: 'dynamic-btn',
        get size() { return dynamicSize(); },
        label: 'Grow',
        icon: Icon({ icon: 'wrench' }),
        onClick: () => dynamicSize.set('lg'),
      }),
    ],
  });
});
"#;

    let (mut app, canvases) = start_js(source, 800., 800.)?;
    app.wait_for("id:dynamic-btn")?;
    app.wait(Duration::from_millis(80))?;

    let expect_size = |app: &Headless, id: &str, expected: f32, context: &str| -> Result<(), String> {
        let found = descendant_canvases(app, &canvases, id)?;
        assert_eq!(found.len(), 1, "{context}: expected 1 SVG canvas inside {id}, got {}", found.len());
        assert_eq!(
            (found[0].1, found[0].2),
            (expected, expected),
            "{context}: expected {expected}x{expected} inside {id}, got {}x{}",
            found[0].1,
            found[0].2
        );
        Ok(())
    };

    expect_size(&app, "id:standalone-icon", 20.0, "standalone Icon")?;
    expect_size(&app, "id:btn-sm", 16.0, "Button size='sm'")?;
    expect_size(&app, "id:btn-md", 16.0, "Button size='md'")?;
    expect_size(&app, "id:btn-lg", 20.0, "Button size='lg'")?;
    expect_size(&app, "id:icon-btn-md", 16.0, "IconButton default size='md'")?;
    expect_size(&app, "id:icon-btn-lg", 20.0, "IconButton size='lg'")?;
    expect_size(&app, "id:icon-btn-explicit-lg", 24.0, "IconButton with explicit Icon size='lg'")?;
    expect_size(&app, "id:toggle-btn", 16.0, "ToggleButton unpressed icon")?;
    expect_size(&app, "id:dynamic-btn", 16.0, "Dynamic Button initial size='md'")?;

    app.press("role:button[Bookmark]")?;
    app.wait(Duration::from_millis(80))?;
    expect_size(&app, "id:toggle-btn", 16.0, "ToggleButton pressedIcon")?;

    app.press("role:button[Grow]")?;
    app.wait(Duration::from_millis(80))?;
    expect_size(&app, "id:dynamic-btn", 20.0, "Dynamic Button updated size='lg'")?;

    Ok(())
}

#[test]
fn issue_102_heading_default_font_weights_match_upstream() -> Result<(), String> {
    let source = r#"
import { mount, View } from 'nsh';
import { Heading } from 'astryx-nsh/native';

mount(() => View({
  style: { padding: 16, gap: 8 },
  children: [
    Heading({ level: 1, children: 'Heading Level 1' }),
    Heading({ level: 2, children: 'Heading Level 2' }),
    Heading({ level: 3, children: 'Heading Level 3' }),
    Heading({ level: 4, children: 'Heading Level 4' }),
    Heading({ level: 5, children: 'Heading Level 5' }),
    Heading({ level: 6, children: 'Heading Level 6' }),
    Heading({ level: 4, weight: 'normal', children: 'Normal Weight Override' }),
  ],
}));
"#;

    let (mut app, _) = start_js(source, 800., 600.)?;
    app.wait_for("Normal Weight Override")?;

    for (label, expected_size, expected_weight) in [
        ("Heading Level 1", 24.0_f32, 600_u16),
        ("Heading Level 2", 20.0, 600),
        ("Heading Level 3", 17.0, 700),
        ("Heading Level 4", 14.0, 700),
        ("Heading Level 5", 12.0, 600),
        ("Heading Level 6", 10.0, 600),
        ("Normal Weight Override", 14.0, 400),
    ] {
        let style = app.screen().span_style(&format!("text:{label}"))?;
        assert_eq!(
            style.font_size,
            px(expected_size),
            "{label} font_size mismatch"
        );
        assert_eq!(
            style.font_weight,
            expected_weight,
            "{label} font_weight mismatch: expected {expected_weight}, got {}",
            style.font_weight
        );
    }

    Ok(())
}

#[test]
fn issue_99_segmented_control_hugs_items_in_default_column_and_row() -> Result<(), String> {
    let source = r#"
import { mount, View } from 'nsh';
import { HStack, SegmentedControl, SegmentedControlItem, VStack } from 'astryx-nsh/native';

mount(() => View({
  style: { width: 500, padding: 20, gap: 20 },
  children: [
    VStack({
      width: 400,
      children: [
        SegmentedControl({
          testID: 'seg-auto-col',
          label: 'Mode col',
          value: 'grid',
          children: [
            SegmentedControlItem({ testID: 'seg-col-1', value: 'grid', label: 'Grid' }),
            SegmentedControlItem({ testID: 'seg-col-2', value: 'list', label: 'List' }),
          ],
        }),
      ],
    }),
    HStack({
      width: 400,
      height: 100,
      children: [
        SegmentedControl({
          testID: 'seg-auto-row',
          label: 'Mode row',
          value: 'grid',
          children: [
            SegmentedControlItem({ testID: 'seg-row-1', value: 'grid', label: 'Grid' }),
            SegmentedControlItem({ testID: 'seg-row-2', value: 'list', label: 'List' }),
          ],
        }),
      ],
    }),
  ],
}));
"#;
    let (mut app, _) = start_js(source, 500., 400.)?;
    app.wait_for("id:seg-row-2")?;
    app.wait(Duration::from_millis(80))?;

    let seg_col = app.screen().layout("id:seg-auto-col")?.unwrap().bounds;
    let col_item_1 = app.screen().layout("id:seg-col-1")?.unwrap().bounds;
    let col_item_2 = app.screen().layout("id:seg-col-2")?.unwrap().bounds;
    let items_span =
        (col_item_2.origin.x.0 + col_item_2.size.width.0) - col_item_1.origin.x.0;

    let seg_row = app.screen().layout("id:seg-auto-row")?.unwrap().bounds;
    let row_item_1 = app.screen().layout("id:seg-row-1")?.unwrap().bounds;

    assert!(
        seg_col.size.width.0 <= items_span + 8.0
            && seg_row.size.height.0 <= row_item_1.size.height.0 + 8.0,
        "SegmentedControl default layout stretched its track: col={seg_col:?} (items_span={items_span}pt), row={seg_row:?} (item_h={}pt)",
        row_item_1.size.height.0
    );
    Ok(())
}

#[test]
fn issue_99_code_block_preserves_fit_content_width_and_row_height() -> Result<(), String> {
    let source = r#"
import { mount, View } from 'nsh';
import { CodeBlock, VStack } from 'astryx-nsh/native';

mount(() => View({
  style: { width: 760, padding: 20, gap: 20 },
  children: [
    VStack({
      width: 700,
      gap: 12,
      children: [
        CodeBlock({ testID: 'cb-default-col', code: 'const x = 1;', language: 'typescript' }),
        CodeBlock({ testID: 'cb-fit-col', width: 'fit-content', code: 'const x = 1;', language: 'typescript' }),
        CodeBlock({ testID: 'cb-full-col', width: '100%', code: 'const x = 1;', language: 'typescript' }),
      ],
    }),
    View({
      style: { flexDirection: 'row', width: 700, height: 220 },
      children: [
        CodeBlock({ testID: 'cb-row', code: 'const x = 1;', language: 'typescript' }),
      ],
    }),
    VStack({
      width: 250,
      children: [
        CodeBlock({ testID: 'cb-narrow', code: 'const x = 1;', language: 'typescript' }),
      ],
    }),
  ],
}));
"#;
    let (mut app, _) = start_js(source, 800., 800.)?;
    app.wait_for("id:cb-narrow")?;
    app.wait(Duration::from_millis(80))?;

    let cb_default = app.screen().layout("id:cb-default-col")?.unwrap().bounds;
    let cb_fit = app.screen().layout("id:cb-fit-col")?.unwrap().bounds;
    let cb_full = app.screen().layout("id:cb-full-col")?.unwrap().bounds;
    let cb_row = app.screen().layout("id:cb-row")?.unwrap().bounds;
    let cb_narrow = app.screen().layout("id:cb-narrow")?.unwrap().bounds;

    assert!(
        cb_default.size.width.0 < 500.0
            && cb_fit.size.width.0 < 500.0
            && (cb_full.size.width.0 - 700.0).abs() <= 2.0
            && cb_row.size.height.0 < 140.0
            && cb_narrow.size.width.0 <= 252.0,
        "CodeBlock violated fit-content / narrow / row height: default={cb_default:?}, fit={cb_fit:?}, full={cb_full:?}, row={cb_row:?}, narrow={cb_narrow:?}"
    );
    Ok(())
}

#[test]
fn issue_99_hover_layer_hugs_trigger_without_phantom_hover_or_offset_anchor() -> Result<(), String> {
    let source = r#"
import { mount, View } from 'nsh';
import { Avatar, HoverCard, Icon, IconButton, Text, Timestamp, Tooltip, VStack } from 'astryx-nsh/native';

mount(() => View({
  style: { width: 800, height: 600, position: 'relative' },
  children: [
    View({ testID: 'outside', style: { position: 'absolute', left: 10, top: 10, width: 20, height: 20 } }),
    View({
      style: { position: 'absolute', left: 160, top: 40 },
      children: [
        VStack({
          width: 400,
          gap: 4,
          children: [
            Tooltip({
              content: 'TIP_ICON_BTN',
              delay: 0,
              hideDelay: 0,
              placement: 'below',
              alignment: 'center',
              children: IconButton({
                testID: 'ib',
                label: 'Info button',
                icon: Icon({ icon: 'info' }),
              }),
            }),
            Tooltip({
              content: 'TIP_SHORT_TEXT',
              delay: 0,
              hideDelay: 0,
              placement: 'below',
              alignment: 'center',
              children: Text({ testID: 'short-txt', children: 'Short' }),
            }),
            HoverCard({
              content: Text({ children: 'HC_AVATAR' }),
              delay: 0,
              hideDelay: 0,
              placement: 'below',
              alignment: 'center',
              children: Avatar({ testID: 'av', name: 'Jane Doe' }),
            }),
            Timestamp({
              value: '2026-01-01T12:00:00Z',
              format: 'relative',
              hasTooltip: true,
            }),
          ],
        }),
      ],
    }),
    View({ testID: 'empty-right-of-ib', style: { position: 'absolute', left: 460, top: 50, width: 10, height: 10, pointerEvents: 'none' } }),
    View({ testID: 'empty-right-of-text', style: { position: 'absolute', left: 460, top: 92, width: 10, height: 10, pointerEvents: 'none' } }),
    View({ testID: 'empty-right-of-av', style: { position: 'absolute', left: 460, top: 136, width: 10, height: 10, pointerEvents: 'none' } }),
    View({ testID: 'empty-right-of-ts', style: { position: 'absolute', left: 460, top: 180, width: 10, height: 10, pointerEvents: 'none' } }),
  ],
}));
"#;
    let (mut app, _) = start_js(source, 800., 600.)?;
    app.wait_for("id:av")?;
    app.wait(Duration::from_millis(80))?;

    app.hover("id:empty-right-of-ib")?;
    app.wait(Duration::from_millis(80))?;
    assert!(!app.screen().shows("TIP_ICON_BTN"), "phantom hover opened Tooltip on IconButton");

    app.hover("id:empty-right-of-text")?;
    app.wait(Duration::from_millis(80))?;
    assert!(!app.screen().shows("TIP_SHORT_TEXT"), "phantom hover opened Tooltip on Text");

    app.hover("id:empty-right-of-av")?;
    app.wait(Duration::from_millis(80))?;
    assert!(!app.screen().shows("HC_AVATAR"), "phantom hover opened HoverCard on Avatar");

    app.hover("id:empty-right-of-ts")?;
    app.wait(Duration::from_millis(400))?;
    assert!(!app.screen().shows("UTC"), "phantom hover opened Timestamp HoverCard");

    // Hovering the real Text trigger opens Tooltip centered over the text (not shifted across 400pt).
    let txt = app.screen().layout("id:short-txt")?.unwrap().bounds;
    let txt_cx = txt.origin.x.0 + txt.size.width.0 / 2.0;
    app.hover("id:short-txt")?;
    app.wait(Duration::from_millis(80))?;
    assert!(app.screen().shows("TIP_SHORT_TEXT"), "hovering real Text trigger must open Tooltip");
    let tip = app.screen().layout("text:TIP_SHORT_TEXT")?.unwrap().bounds;
    let tip_cx = tip.origin.x.0 + tip.size.width.0 / 2.0;
    assert!(
        (tip_cx - txt_cx).abs() <= 16.0,
        "Tooltip overlay drifted from Short text trigger: txt={txt:?} (cx={txt_cx}), tip={tip:?} (cx={tip_cx})"
    );
    Ok(())
}

#[test]
fn issue_99_heading_justify_works_in_start_aligned_container() -> Result<(), String> {
    let source = r#"
import { mount, View } from 'nsh';
import { Heading, VStack } from 'astryx-nsh/native';

mount(() => View({
  style: { width: 500, padding: 20 },
  children: [
    VStack({
      width: 400,
      hAlign: 'start',
      gap: 8,
      children: [
        Heading({ testID: 'h-center', level: 2, justify: 'center', children: 'Title' }),
        Heading({ testID: 'h-end', level: 2, justify: 'end', children: 'Title' }),
        Heading({ testID: 'h-inline-center', level: 2, display: 'inline', justify: 'center', children: 'Title' }),
      ],
    }),
  ],
}));
"#;
    let (mut app, _) = start_js(source, 500., 400.)?;
    app.wait_for("id:h-inline-center")?;
    app.wait(Duration::from_millis(80))?;

    let h_center = app.screen().layout("id:h-center")?.unwrap().bounds;
    let h_end = app.screen().layout("id:h-end")?.unwrap().bounds;
    let h_inline = app.screen().layout("id:h-inline-center")?.unwrap().bounds;

    assert!(
        (h_center.size.width.0 - 400.0).abs() <= 2.0
            && (h_end.size.width.0 - 400.0).abs() <= 2.0
            && h_inline.size.width.0 < 120.0,
        "Heading justify/display mismatch in hAlign='start' VStack: center={h_center:?}, end={h_end:?}, inline={h_inline:?}"
    );
    Ok(())
}

#[test]
fn issue_99_hover_layer_preserves_stretching_and_percent_width_children() -> Result<(), String> {
    let source = r#"
import { mount, View } from 'nsh';
import {
  Button, Card, CodeBlock, Divider, HoverCard, ProgressBar,
  SegmentedControl, SegmentedControlItem, Skeleton, Text, TextInput,
  Tooltip, VStack
} from 'astryx-nsh/native';

mount(() => View({
  style: { width: 500, padding: 20 },
  children: [
    VStack({
      width: 400,
      gap: 4,
      children: [
        Tooltip({
          testID: 'tip-btn',
          content: 'Requires selection',
          delay: 0,
          children: Button({ testID: 'wrapped-btn', isDisabled: true, label: 'Apply' }),
        }),
        Tooltip({
          testID: 'tip-btn-self-stretch',
          class: 'self-stretch',
          content: 'Caller self-stretch override',
          children: Button({ testID: 'wrapped-btn-stretch', isDisabled: true, label: 'Apply' }),
        }),
        Tooltip({
          testID: 'tip-seg-fill',
          content: 'Switch mode',
          children: SegmentedControl({
            testID: 'wrapped-seg-fill',
            label: 'Mode',
            value: 'a',
            layout: 'fill',
            children: [
              SegmentedControlItem({ value: 'a', label: 'One' }),
              SegmentedControlItem({ value: 'b', label: 'Two' }),
            ],
          }),
        }),
        Tooltip({
          testID: 'tip-progress',
          content: '65% complete',
          children: ProgressBar({ testID: 'wrapped-progress', label: 'Upload', isLabelHidden: true, value: 65 }),
        }),
        Tooltip({
          testID: 'tip-input',
          content: 'Locked field',
          children: TextInput({ testID: 'wrapped-input', label: 'Email', width: '100%', isDisabled: true }),
        }),
        HoverCard({
          testID: 'hc-card',
          content: Text({ children: 'Preview' }),
          children: Card({ testID: 'wrapped-card', width: '100%', children: Text({ children: 'Card body' }) }),
        }),
        Tooltip({
          testID: 'tip-cb100',
          content: 'Code tip',
          children: CodeBlock({ testID: 'wrapped-cb100', width: '100%', code: 'const x = 1;' }),
        }),
        Tooltip({
          testID: 'tip-skeleton',
          content: 'Loading',
          children: Skeleton({ testID: 'wrapped-skeleton', width: '100%', height: 20 }),
        }),
        Tooltip({
          testID: 'tip-divider',
          content: 'Section break',
          children: Divider({ testID: 'wrapped-divider' }),
        }),
      ],
    }),
  ],
}));
"#;

    let (mut app, _) = start_js(source, 600., 1200.)?;
    app.wait_for("id:wrapped-cb100")?;
    app.wait(Duration::from_millis(80))?;

    for (id, label) in [
        ("id:wrapped-btn", "wrapped_btn"),
        ("id:wrapped-btn-stretch", "wrapped_btn_stretch"),
        ("id:wrapped-seg-fill", "wrapped_seg_fill"),
        ("id:wrapped-progress", "wrapped_progress"),
        ("id:wrapped-input", "wrapped_input"),
        ("id:wrapped-card", "wrapped_card"),
        ("id:wrapped-cb100", "wrapped_cb100"),
        ("id:wrapped-skeleton", "wrapped_skeleton"),
        ("id:wrapped-divider", "wrapped_divider"),
    ] {
        let w = app
            .screen()
            .layout(id)?
            .map_or(0.0, |node| node.bounds.size.width.0);
        assert!(
            (w - 400.0).abs() <= 2.0,
            "{label} collapsed inside HoverLayer: width={w}pt (expected 400pt)"
        );
    }

    app.hover("id:wrapped-btn")?;
    app.wait(Duration::from_millis(80))?;
    assert!(
        app.screen().shows("Requires selection"),
        "hovering disabled Button inside BoxNone Tooltip must open Tooltip"
    );
    Ok(())
}

#[test]
fn issue_99_hover_layer_single_root_preserves_caller_layout_and_anchor() -> Result<(), String> {
    let source = r#"
import { mount, View } from 'nsh';
import { Button, HoverCard, Text, Tooltip } from 'astryx-nsh/native';

mount(() => View({
  style: { width: 600, padding: 20, gap: 24 },
  children: [
    Tooltip({
      testID: 'tip-row',
      class: 'flex-row items-center gap-2',
      content: 'TIP_ROW',
      delay: 0,
      children: [
        View({ testID: 'row-icon', style: { width: 16, height: 16 } }),
        Text({ testID: 'row-label', children: 'Help label' }),
      ],
    }),
    View({
      style: { position: 'relative' },
      children: [
        Tooltip({
          testID: 'tip-tall',
          style: { width: 240, height: 80 },
          content: 'TIP_TALL_OPEN',
          delay: 0,
          hideDelay: 0,
          placement: 'below',
          alignment: 'center',
          children: Button({ testID: 'tall-btn', label: 'Action' }),
        }),
        View({ testID: 'hover-tall-upper', style: { position: 'absolute', left: 115, top: 12, width: 10, height: 10, pointerEvents: 'none' } }),
      ],
    }),
    View({
      style: { position: 'relative' },
      children: [
        HoverCard({
          testID: 'hc-padded',
          style: { padding: 20, pointerEvents: 'auto' },
          content: Text({ children: 'HC_PADDED_OPEN' }),
          delay: 0,
          hideDelay: 0,
          children: Text({ testID: 'hc-badge', children: 'Badge' }),
        }),
        View({ testID: 'hover-hc-padding', style: { position: 'absolute', left: 4, top: 4, width: 8, height: 8, pointerEvents: 'none' } }),
      ],
    }),
  ],
}));
"#;

    let (mut app, _) = start_js(source, 600., 600.)?;
    app.wait_for("id:hc-badge")?;
    app.wait(Duration::from_millis(80))?;

    let row_icon = app.screen().layout("id:row-icon")?.unwrap().bounds;
    let row_label = app.screen().layout("id:row-label")?.unwrap().bounds;
    let tip_tall = app.screen().layout("id:tip-tall")?.unwrap().bounds;
    let tip_tall_bottom = tip_tall.origin.y.0 + tip_tall.size.height.0;

    app.hover("id:hover-tall-upper")?;
    app.wait(Duration::from_millis(80))?;
    let overlay = app.screen().layout("text:TIP_TALL_OPEN")?.unwrap().bounds;

    app.hover("id:hover-hc-padding")?;
    app.wait(Duration::from_millis(80))?;
    let opened_on_padding = app.screen().shows("HC_PADDED_OPEN");

    assert!(
        row_label.origin.x.0 >= row_icon.origin.x.0 + row_icon.size.width.0,
        "Tooltip class='flex-row' must lay out children horizontally: icon={row_icon:?}, label={row_label:?}"
    );
    assert!(
        overlay.origin.y.0 >= tip_tall_bottom,
        "Tooltip placement='below' must anchor below explicit 80pt root: bottom={tip_tall_bottom}, overlay={overlay:?}"
    );
    assert!(
        opened_on_padding,
        "HoverCard with caller pointerEvents='auto' + padding must open when hovering padding"
    );
    Ok(())
}

#[test]
fn issue_99_heading_justify_preserves_row_centering_and_explicit_start_in_end_column()
-> Result<(), String> {
    let source = r#"
import { mount, View } from 'nsh';
import { Heading, VStack } from 'astryx-nsh/native';

function stage(id, child) {
  return View({
    testID: id,
    style: {
      width: 600,
      height: 160,
      flexDirection: 'row',
      alignItems: 'center',
      justifyContent: 'center',
      padding: 20,
    },
    children: [child],
  });
}

mount(() => View({
  style: { width: 640, padding: 20, gap: 16 },
  children: [
    stage('stage-h-start', Heading({ testID: 'h-row-start', level: 4, children: 'Centered heading' })),
    stage('stage-h-center', Heading({ testID: 'h-row-center', level: 4, justify: 'center', children: 'Centered heading' })),
    stage('stage-h-end', Heading({ testID: 'h-row-end', level: 4, justify: 'end', children: 'Centered heading' })),
    VStack({
      width: 400,
      hAlign: 'end',
      gap: 4,
      children: [
        Heading({ testID: 'h-col-explicit-start', level: 3, justify: 'start', children: 'ExplicitStart' }),
        Heading({ testID: 'h-col-explicit-center', level: 3, justify: 'center', children: 'ExplicitCenter' }),
      ],
    }),
  ],
}));
"#;

    let (mut app, _) = start_js(source, 700., 900.)?;
    app.wait_for("id:h-col-explicit-center")?;
    app.wait(Duration::from_millis(80))?;

    let stage_center = app.screen().layout("id:stage-h-center")?.unwrap().bounds;
    let h_row_start = app.screen().layout("id:h-row-start")?.unwrap().bounds;
    let h_row_center = app.screen().layout("id:h-row-center")?.unwrap().bounds;
    let h_row_end = app.screen().layout("id:h-row-end")?.unwrap().bounds;
    let h_col_start = app.screen().layout("id:h-col-explicit-start")?.unwrap().bounds;
    let h_col_center = app.screen().layout("id:h-col-explicit-center")?.unwrap().bounds;

    let stage_center_cy = stage_center.origin.y.0 + stage_center.size.height.0 / 2.0;
    let glyph_center_cy = h_row_center.origin.y.0 + h_row_center.size.height.0 / 2.0;

    assert!(
        (h_row_center.size.height.0 - h_row_start.size.height.0).abs() <= 2.0
            && (h_row_end.size.height.0 - h_row_start.size.height.0).abs() <= 2.0
            && (glyph_center_cy - stage_center_cy).abs() <= 2.0
            && (h_col_start.origin.x.0 - h_col_center.origin.x.0).abs() <= 2.0
            && (h_col_start.size.width.0 - 400.0).abs() <= 2.0,
        "Heading justify failed: row_start={h_row_start:?}, row_center={h_row_center:?} (cy={glyph_center_cy} vs {stage_center_cy}), row_end={h_row_end:?}, col_start={h_col_start:?}, col_center={h_col_center:?}"
    );
    Ok(())
}

#[test]
fn issue_99_segmented_control_fill_in_row_centers_vertically_and_fills_width() -> Result<(), String> {
    let source = r#"
import { mount, View } from 'nsh';
import { SegmentedControl, SegmentedControlItem } from 'astryx-nsh/native';

mount(() => View({
  style: { width: 640, padding: 20, gap: 16 },
  children: [
    View({
      testID: 'stage-seg-fill',
      style: {
        width: 600,
        height: 160,
        flexDirection: 'row',
        alignItems: 'center',
        justifyContent: 'center',
        padding: 20,
      },
      children: [
        SegmentedControl({
          testID: 'seg-row-fill',
          label: 'Fill in row',
          value: 'a',
          layout: 'fill',
          children: [
            SegmentedControlItem({ value: 'a', label: 'One' }),
            SegmentedControlItem({ value: 'b', label: 'Two' }),
          ],
        }),
      ],
    }),
  ],
}));
"#;

    let (mut app, _) = start_js(source, 700., 300.)?;
    app.wait_for("id:seg-row-fill")?;
    app.wait(Duration::from_millis(80))?;

    let stage = app.screen().layout("id:stage-seg-fill")?.unwrap().bounds;
    let seg_row_fill = app.screen().layout("id:seg-row-fill")?.unwrap().bounds;
    let stage_cy = stage.origin.y.0 + stage.size.height.0 / 2.0;
    let seg_cy = seg_row_fill.origin.y.0 + seg_row_fill.size.height.0 / 2.0;

    assert!(
        (seg_cy - stage_cy).abs() <= 2.0 && (seg_row_fill.size.width.0 - 560.0).abs() <= 2.0,
        "SegmentedControl layout='fill' in row broke: {seg_row_fill:?} (cy={seg_cy} vs {stage_cy}, expected width=560)"
    );
    Ok(())
}

#[test]
fn issue_99_code_block_width_keywords_auto_and_trimmed_fit_content() -> Result<(), String> {
    let source = r#"
import { mount, View } from 'nsh';
import { CodeBlock, VStack } from 'astryx-nsh/native';

mount(() => View({
  style: { width: 640, padding: 20 },
  children: [
    VStack({
      width: 600,
      gap: 4,
      children: [
        CodeBlock({ testID: 'cb-default', code: 'const x = 1;' }),
        CodeBlock({ testID: 'cb-auto', width: 'auto', code: 'const x = 1;' }),
        CodeBlock({ testID: 'cb-padded-fit', width: ' fit-content ', code: 'const x = 1;' }),
      ],
    }),
  ],
}));
"#;

    let (mut app, _) = start_js(source, 700., 500.)?;
    app.wait_for("id:cb-padded-fit")?;
    app.wait(Duration::from_millis(80))?;

    let cb_default = app.screen().layout("id:cb-default")?.unwrap().bounds;
    let cb_auto = app.screen().layout("id:cb-auto")?.unwrap().bounds;
    let cb_padded_fit = app.screen().layout("id:cb-padded-fit")?.unwrap().bounds;

    assert!(
        (cb_auto.size.width.0 - 600.0).abs() <= 2.0
            && (cb_padded_fit.size.width.0 - cb_default.size.width.0).abs() <= 2.0,
        "CodeBlock width keywords broken: default={}, auto={}, padded_fit={}",
        cb_default.size.width.0,
        cb_auto.size.width.0,
        cb_padded_fit.size.width.0
    );
    Ok(())
}
