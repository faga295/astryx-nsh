#![cfg(not(target_arch = "wasm32"))]

use nsh_core::{
    Color, MountItem, NodeId, ViewKind,
    canvas::{CanvasOp, Paint},
    geometry::{point, px, size},
    platform::{ColorScheme, Idiom, Os},
    prelude::*,
};
use nsh_engine::{Bundle, EngineConfig};
use nsh_testing::{DragOptions, Headless, windowed_root};
use std::{
    collections::HashMap,
    path::Path,
    process::Command,
    sync::{Arc, Mutex},
    time::Duration,
};

type CanvasPaints = Arc<Mutex<HashMap<NodeId, Vec<Color>>>>;

fn extract_colors(ops: &[CanvasOp]) -> Vec<Color> {
    let mut colors = Vec::new();
    for op in ops {
        match op {
            CanvasOp::StrokeStyle(Paint::Color(c)) | CanvasOp::FillStyle(Paint::Color(c)) => {
                if !colors.contains(c) {
                    colors.push(*c);
                }
            }
            _ => {}
        }
    }
    colors
}

fn attach_canvas_observer(app: &mut Headless) -> CanvasPaints {
    let paints: CanvasPaints = Arc::new(Mutex::new(HashMap::new()));
    let tracked = Arc::clone(&paints);
    app.observe(move |_step, batch| {
        let mut map = tracked.lock().unwrap();
        for item in &batch.items {
            match item {
                MountItem::Canvas { id, drawing } => {
                    map.insert(*id, extract_colors(&drawing.ops));
                }
                MountItem::Delete { id } => {
                    map.remove(id);
                }
                _ => {}
            }
        }
    });
    paints
}

fn start_js_with_idiom(
    source: &str,
    dark: bool,
    os: Os,
    idiom: Idiom,
) -> Result<(Headless, CanvasPaints), String> {
    let mut config = EngineConfig::new(Bundle::source(source.to_owned()));
    config.ui_sets = astryx_nsh::package_ui_sets();
    config.environment.os = os;
    config.environment.idiom = idiom;
    config.environment.color_scheme = if dark {
        ColorScheme::Dark
    } else {
        ColorScheme::Light
    };
    config.viewport = size(px(800.), px(1200.));
    let mut app = Headless::start(config).map_err(|error| error.to_string())?;
    let paints = attach_canvas_observer(&mut app);
    Ok((app, paints))
}

fn start_js(source: &str, dark: bool) -> Result<(Headless, CanvasPaints), String> {
    start_js_with_idiom(source, dark, Os::MacOs, Idiom::Desktop)
}

fn fmt_colors(colors: &[Color]) -> String {
    let inner = colors
        .iter()
        .map(|c| format!("#{:08x}", c.0))
        .collect::<Vec<_>>()
        .join(", ");
    format!("[{inner}]")
}

fn descendant_canvases(
    app: &Headless,
    paints: &CanvasPaints,
    selector: &str,
) -> Result<Vec<(NodeId, f32, f32, Vec<Color>)>, String> {
    let root = app.screen().id(selector)?;
    let nodes = app.screen().layout_nodes();
    let map = paints.lock().unwrap();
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
fn issue_80_standalone_and_empty_state_icons_adapt_to_dark_mode_without_breaking_inverse_containers()
-> Result<(), String> {
    let source = r#"
import { mount, View } from 'nsh';
import { Button, EmptyState, Icon, IconButton, NavIcon, Toast } from 'astryx-nsh/native';
mount(() => View({ style: { width: 480, padding: 16, gap: 12 }, children: [
  View({ testID: 'standalone-icon', children: [Icon({ icon: 'search' })] }),
  View({ testID: 'empty-state-wrap', children: [
    EmptyState({
      title: 'No results',
      icon: Icon({ icon: 'search', size: 'lg' })
    })
  ]}),
  Button({
    testID: 'primary-btn',
    label: 'Create',
    variant: 'primary',
    icon: Icon({ icon: 'search' })
  }),
  IconButton({
    testID: 'primary-icon-btn',
    label: 'Settings',
    variant: 'primary',
    icon: Icon({ icon: 'wrench', color: 'inherit' })
  }),
  NavIcon({
    testID: 'nav-icon-elem',
    icon: Icon({ icon: 'search' })
  }),
  Toast({
    testID: 'info-toast',
    type: 'info',
    body: View({ testID: 'toast-icon', children: [Icon({ icon: 'info' })] }),
    isAutoHide: false,
    autoHideDuration: 5000,
    gestureDirection: 1
  })
]}));
"#;

    let white = Color::rgba(255, 255, 255, 255);
    let black = Color::rgba(0, 0, 0, 255);
    let dark_on_accent = Color::rgba(0x11, 0x11, 0x11, 255);
    let dark_surface = Color::rgba(0x26, 0x26, 0x26, 255);

    // Dark mode checks
    let (mut dark_app, dark_paints) = start_js(source, true)?;
    dark_app.wait_for("text:No results")?;
    dark_app.wait(Duration::from_millis(80))?;

    let standalone_dark = descendant_canvases(&dark_app, &dark_paints, "id:standalone-icon")?;
    assert_eq!(standalone_dark.len(), 1, "expected standalone icon SVG");
    assert_eq!(
        standalone_dark[0].3,
        vec![white],
        "standalone <Icon /> in dark mode must paint #ffffff, got {:?}",
        standalone_dark[0].3
    );

    let empty_dark = descendant_canvases(&dark_app, &dark_paints, "id:empty-state-wrap")?;
    assert_eq!(empty_dark.len(), 1, "expected EmptyState icon SVG");
    assert_eq!(
        empty_dark[0].3,
        vec![white],
        "<EmptyState icon={{<Icon />}} /> in dark mode must paint #ffffff, got {:?}",
        empty_dark[0].3
    );

    // Primary Button & IconButton must stay inverse (dark_on_accent on light accent pill) in dark mode
    let primary_btn_dark = descendant_canvases(&dark_app, &dark_paints, "id:primary-btn")?;
    assert_eq!(primary_btn_dark.len(), 1, "expected primary Button icon SVG");
    assert_eq!(
        primary_btn_dark[0].3,
        vec![dark_on_accent],
        "primary Button <Icon /> in dark mode must inherit theme::on_accent (#111111), got {:?}",
        primary_btn_dark[0].3
    );

    let primary_ib_dark = descendant_canvases(&dark_app, &dark_paints, "id:primary-icon-btn")?;
    assert_eq!(
        primary_ib_dark.len(),
        1,
        "expected primary IconButton icon SVG"
    );
    assert_eq!(
        primary_ib_dark[0].3,
        vec![dark_on_accent],
        "primary IconButton <Icon color='inherit' /> in dark mode must inherit theme::on_accent, got {:?}",
        primary_ib_dark[0].3
    );

    // NavIcon must stay inverse (dark_on_accent on light accent circle) in dark mode
    let nav_dark = descendant_canvases(&dark_app, &dark_paints, "id:nav-icon-elem")?;
    assert_eq!(nav_dark.len(), 1, "expected NavIcon icon SVG");
    assert_eq!(
        nav_dark[0].3,
        vec![dark_on_accent],
        "NavIcon <Icon /> in dark mode must inherit theme::on_accent, got {:?}",
        nav_dark[0].3
    );

    // Toast must stay inverse (dark_surface on white inverse_surface) in dark mode
    let toast_dark = descendant_canvases(&dark_app, &dark_paints, "id:toast-icon")?;
    assert_eq!(toast_dark.len(), 1, "expected Toast body icon SVG");
    assert_eq!(
        toast_dark[0].3,
        vec![dark_surface],
        "Toast <Icon /> in dark mode must inherit inverse toast foreground, got {:?}",
        toast_dark[0].3
    );

    // Light mode checks: standalone is black, inverse containers are white
    let (mut light_app, light_paints) = start_js(source, false)?;
    light_app.wait_for("text:No results")?;
    light_app.wait(Duration::from_millis(80))?;

    let standalone_light = descendant_canvases(&light_app, &light_paints, "id:standalone-icon")?;
    assert_eq!(standalone_light[0].3, vec![black]);

    let primary_btn_light = descendant_canvases(&light_app, &light_paints, "id:primary-btn")?;
    assert_eq!(
        primary_btn_light[0].3,
        vec![white],
        "primary Button <Icon /> in light mode must inherit theme::on_accent (#ffffff), got {:?}",
        primary_btn_light[0].3
    );

    let nav_light = descendant_canvases(&light_app, &light_paints, "id:nav-icon-elem")?;
    assert_eq!(
        nav_light[0].3,
        vec![white],
        "NavIcon <Icon /> in light mode must inherit theme::on_accent (#ffffff), got {:?}",
        nav_light[0].3
    );

    let toast_light = descendant_canvases(&light_app, &light_paints, "id:toast-icon")?;
    assert_eq!(
        toast_light[0].3,
        vec![white],
        "Toast <Icon /> in light mode must inherit inverse toast foreground (#ffffff), got {:?}",
        toast_light[0].3
    );

    Ok(())
}

#[test]
fn issue_81_stepper_completed_step_checkmark_uses_inverse_on_accent_in_light_and_dark_modes()
-> Result<(), String> {
    let source = r#"
import { mount, View } from 'nsh';
import { Step, Stepper } from 'astryx-nsh/native';
mount(() => View({ style: { width: 440, padding: 16 }, children: [
  Stepper({
    activeStep: 2,
    onStepClick: () => {},
    children: [
      Step({ step: 0, label: 'Cart' }),
      Step({ step: 1, label: 'Review', isDisabled: true }),
      Step({ step: 2, label: 'Payment' })
    ]
  })
]}));
"#;

    let white = Color::rgba(255, 255, 255, 255);
    let dark_on_accent = Color::rgba(0x11, 0x11, 0x11, 255);

    for (dark, expected_fg) in [(false, white), (true, dark_on_accent)] {
        let mode = if dark { "dark" } else { "light" };
        let (mut app, paints) = start_js(source, dark)?;
        app.wait_for("role:button[Cart, completed]")?;
        app.wait(Duration::from_millis(60))?;

        let enabled_checks =
            descendant_canvases(&app, &paints, "role:button[Cart, completed]")?;
        assert_eq!(
            enabled_checks.len(),
            1,
            "expected completed step checkmark SVG in {mode} mode"
        );
        assert_eq!(
            enabled_checks[0].3,
            vec![expected_fg],
            "Stepper completed checkmark in {mode} mode must use theme::on_accent ({expected_fg:?}), got {:?}",
            enabled_checks[0].3
        );

        let disabled_checks =
            descendant_canvases(&app, &paints, "role:group[Review, completed]")?;
        assert_eq!(
            disabled_checks.len(),
            1,
            "expected disabled completed step checkmark SVG in {mode} mode"
        );
        assert_eq!(
            disabled_checks[0].3,
            vec![expected_fg],
            "Stepper disabled completed checkmark in {mode} mode must use inverse on_accent ({expected_fg:?}), got {:?}",
            disabled_checks[0].3
        );
    }

    Ok(())
}

#[test]
fn issue_84_nav_icon_provides_sm_slot_size_while_honoring_explicit_icon_size()
-> Result<(), String> {
    let source = r#"
import { mount, View } from 'nsh';
import { Icon, NavIcon } from 'astryx-nsh/native';
mount(() => View({ style: { padding: 16, gap: 12 }, children: [
  NavIcon({ testID: 'nav-unsized', icon: Icon({ icon: 'search' }) }),
  NavIcon({ testID: 'nav-explicit-lg', icon: Icon({ icon: 'search', size: 'lg' }) }),
  NavIcon({ testID: 'nav-named', icon: 'search' })
]}));
"#;

    let (mut app, paints) = start_js(source, false)?;
    app.wait_for("id:nav-unsized")?;
    app.wait(Duration::from_millis(60))?;

    let default_sized = descendant_canvases(&app, &paints, "id:nav-unsized")?;
    assert_eq!(
        default_sized.len(),
        1,
        "expected SVG inside unsized NavIcon"
    );
    assert_eq!(
        (default_sized[0].1, default_sized[0].2),
        (20.0, 20.0),
        "unsized <Icon /> inside <NavIcon> must default to 20x20 (md, per #118), got {}x{}",
        default_sized[0].1,
        default_sized[0].2
    );

    let explicit_lg = descendant_canvases(&app, &paints, "id:nav-explicit-lg")?;
    assert_eq!(
        explicit_lg.len(),
        1,
        "expected SVG inside explicit lg NavIcon"
    );
    assert_eq!(
        (explicit_lg[0].1, explicit_lg[0].2),
        (24.0, 24.0),
        "explicit <Icon size='lg' /> inside <NavIcon> must stay 24x24, got {}x{}",
        explicit_lg[0].1,
        explicit_lg[0].2
    );

    let named = descendant_canvases(&app, &paints, "id:nav-named")?;
    assert_eq!(named.len(), 1, "expected SVG inside string-named NavIcon");
    assert_eq!((named[0].1, named[0].2), (20.0, 20.0));

    // Also verify Rust component usage directly
    #[component]
    fn RustNavIcons() -> impl IntoElement {
        view()
            .p(px(16.))
            .gap(px(8.))
            .child(
                astryx_nsh::nav_icon(astryx_nsh::NodeContent::new(|| astryx_nsh::icon("search")))
                    .test_id("rust-nav-unsized"),
            )
            .child(
                astryx_nsh::nav_icon(astryx_nsh::NodeContent::new(|| {
                    astryx_nsh::icon("search").size(astryx_nsh::IconSize::Lg)
                }))
                .test_id("rust-nav-lg"),
            )
    }
    let mut cfg = EngineConfig::new(windowed_root::<RustNavIcons>());
    cfg.environment.os = Os::MacOs;
    cfg.environment.idiom = Idiom::Desktop;
    let mut rust_app = Headless::start(cfg).map_err(|e| e.to_string())?;
    let rust_paints = attach_canvas_observer(&mut rust_app);
    rust_app.wait_for("id:rust-nav-unsized")?;
    rust_app.wait(Duration::from_millis(60))?;

    let rust_unsized = descendant_canvases(&rust_app, &rust_paints, "id:rust-nav-unsized")?;
    assert_eq!(
        (rust_unsized[0].1, rust_unsized[0].2),
        (20.0, 20.0),
        "Rust NavIcon unsized icon must default to 20x20 (md, per #118)"
    );
    let rust_lg = descendant_canvases(&rust_app, &rust_paints, "id:rust-nav-lg")?;
    assert_eq!(
        (rust_lg[0].1, rust_lg[0].2),
        (24.0, 24.0),
        "Rust NavIcon explicit lg icon must stay 24x24"
    );

    Ok(())
}

#[test]
fn issue_86_builtin_icon_set_renders_common_astryx_showcase_icons() -> Result<(), String> {
    let icons = [
        "star",
        "bookmark",
        "notification",
        "tag",
        "download",
        "share",
        "delete",
        "rocket",
        "book",
        "code",
        "shield",
        "edit",
        "archive",
        "settings",
    ];
    let items: Vec<String> = icons
        .iter()
        .map(|name| format!("View({{ testID: 'icon-{name}', children: [Icon({{ icon: '{name}' }})] }})"))
        .collect();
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

    let (mut app, paints) = start_js(&source, true)?;
    app.wait_for("text:icons-ready")?;
    app.wait(Duration::from_millis(60))?;

    let white = Color::rgba(255, 255, 255, 255);
    let mut missing = Vec::new();
    for name in icons {
        let canvases = descendant_canvases(&app, &paints, &format!("id:icon-{name}"))?;
        if canvases.len() != 1 || canvases[0].3 != vec![white] {
            missing.push(format!("{name} => {canvases:?}"));
        }
    }
    assert!(
        missing.is_empty(),
        "missing or unstyled built-in icons: {missing:?}"
    );
    Ok(())
}

#[test]
fn blocking_1_explicit_inherit_and_semantic_containers_preserve_foreground() -> Result<(), String> {
    let source = r#"
import { mount, View, Text as NshText, effect } from 'nsh';
import {
  Banner,
  BreadcrumbItem,
  Breadcrumbs,
  ChatComposer,
  ChatMessage,
  ChatMessageMetadata,
  ChatToolCalls,
  CodeBlock,
  DropdownMenu,
  DropdownMenuItem,
  FieldStatus,
  Icon,
  Link,
  Table,
  TableRowStatusMarker,
  Text,
  Token,
} from 'astryx-nsh/native';

mount(() => {
  const detailPlugin = {
    bindDetailRow: (binding) => {
      effect(() => {
        binding.update({
          expandable: true,
          open: false,
          label: 'RowAlpha',
          clickRow: false,
          muted: false,
        });
      });
      return null;
    },
    onToggleDetail: () => {},
    renderExpanded: () => NshText({ children: 'Expanded' }),
  };

  return View({ style: { width: 760, padding: 12, gap: 8 }, children: [
    View({ testID: 'custom-view-inherit', style: { color: '#e11d48' }, children: [
      Icon({ icon: 'star', color: 'inherit' }),
    ]}),
    View({ testID: 'text-secondary', children: [
      Text({ color: 'secondary', children: [Icon({ icon: 'info', size: 'sm' }), ' Note'] }),
    ]}),
    View({ testID: 'field-status-error', children: [
      FieldStatus({ type: 'error', variant: 'detached', message: 'Invalid email' }),
    ]}),
    View({ testID: 'field-status-warning', children: [
      FieldStatus({ type: 'warning', variant: 'detached', message: 'Check input' }),
    ]}),
    View({ testID: 'field-status-success', children: [
      FieldStatus({ type: 'success', variant: 'detached', message: 'Saved' }),
    ]}),
    View({ testID: 'banner-error', children: [
      Banner({ status: 'error', title: 'Deploy failed', isDismissable: true }),
    ]}),
    View({ testID: 'token-red', children: [
      Token({
        label: 'Bug',
        color: 'red',
        icon: Icon({ icon: 'tag', size: 'xsm' }),
        onRemove: () => {},
      }),
    ]}),
    View({ testID: 'link-secondary-ext', children: [
      Link({
        href: 'https://example.com',
        isExternalLink: true,
        color: 'secondary',
        children: [Icon({ icon: 'download', size: 'sm' }), ' Docs'],
      }),
    ]}),
    View({ testID: 'link-disabled-ext', children: [
      Link({
        href: 'https://example.com',
        isExternalLink: true,
        color: 'disabled',
        children: 'Archived',
      }),
    ]}),
    View({ testID: 'row-status-error', children: [
      TableRowStatusMarker({ value: { status: 'error', label: 'Row failed' } }),
    ]}),
    View({ testID: 'row-status-custom', children: [
      TableRowStatusMarker({ value: { icon: 'star', color: '#e11d48', label: 'Starred' } }),
    ]}),
    Table({
      label: 'DetailTable',
      idKey: 'id',
      columns: [{ key: 'name', header: 'Name' }],
      data: [{ id: '1', name: 'RowAlpha' }],
      plugins: { detail: detailPlugin },
    }),
    View({ testID: 'chat-meta-error', children: [
      ChatMessage({
        sender: 'user',
        metadata: ChatMessageMetadata({ status: 'error' }),
        children: 'Hello',
      }),
    ]}),
    View({ testID: 'chat-tool-calls', children: [
      ChatToolCalls({ calls: [{ name: 'Lookup', resultDetail: 'ok' }] }),
    ]}),
    View({ testID: 'code-block', children: [
      CodeBlock({
        title: 'main.rs',
        code: 'fn main() {}',
        isCollapsible: true,
        collapsibleThreshold: 1,
        hasCopyButton: false,
      }),
    ]}),
    View({ testID: 'chat-composer-error', children: [
      ChatComposer({ status: { type: 'error', message: 'Rate limited' } }),
    ]}),
    View({ testID: 'breadcrumbs', children: [
      Breadcrumbs({
        separator: Icon({ icon: 'chevronRight', size: 'xsm' }),
        children: [
          BreadcrumbItem({
            href: '/home',
            startIcon: Icon({ icon: 'book', size: 'xsm' }),
            children: 'Home',
          }),
          BreadcrumbItem({ isCurrent: true, children: 'Settings' }),
        ],
      }),
    ]}),
    DropdownMenu({
      isMenuOpen: true,
      button: { label: 'Actions' },
      children: [
        DropdownMenuItem({ variant: 'destructive', icon: 'delete', label: 'DeleteStr' }),
        DropdownMenuItem({
          variant: 'destructive',
          icon: Icon({ icon: 'delete', size: 'sm' }),
          label: 'DeleteJsx',
        }),
        DropdownMenuItem({ isDisabled: true, icon: 'archive', label: 'ArchiveDisabled' }),
      ],
    }),
    NshText({ children: 'SEMANTIC_READY' }),
  ]});
});
"#;

    let mut mismatches = Vec::new();
    for dark in [false, true] {
        let mode = if dark { "dark" } else { "light" };
        let (mut app, paints) = start_js(source, dark)?;
        app.wait_for("text:SEMANTIC_READY")?;
        app.wait_for("role:button[Expand RowAlpha]")?;
        app.wait_for("role:menuitem[DeleteStr]")?;
        app.wait(Duration::from_millis(80))?;

        let rose = Color::rgba(0xe1, 0x1d, 0x48, 0xff);
        let secondary_fg = if dark {
            Color::rgba(0x9e, 0x9e, 0x9e, 0xff)
        } else {
            Color::rgba(0x47, 0x47, 0x47, 0xff)
        };
        let on_danger_muted = if dark {
            Color::rgba(0xff, 0xae, 0xa7, 0xff)
        } else {
            Color::rgba(0x76, 0x00, 0x0c, 0xff)
        };
        let on_warning_muted = if dark {
            Color::rgba(0xee, 0xc4, 0x48, 0xff)
        } else {
            Color::rgba(0x4b, 0x39, 0x00, 0xff)
        };
        let on_success_muted = if dark {
            Color::rgba(0x90, 0xca, 0x90, 0xff)
        } else {
            Color::rgba(0x00, 0x49, 0x0b, 0xff)
        };
        let icon_error = if dark {
            Color::rgba(0xff, 0xae, 0xa7, 0xff)
        } else {
            Color::rgba(0xc0, 0x26, 0x2c, 0xff)
        };
        let icon_secondary = if dark {
            Color::rgba(0x9e, 0x9e, 0x9e, 0xff)
        } else {
            Color::rgba(0x6a, 0x6a, 0x6a, 0xff)
        };
        let danger = if dark {
            Color::rgba(0xff, 0x70, 0x5d, 0xff)
        } else {
            Color::rgba(0xc9, 0x30, 0x3a, 0xff)
        };
        let text_disabled = if dark {
            Color::rgba(0x52, 0x52, 0x52, 0xff)
        } else {
            Color::rgba(0x91, 0x91, 0x91, 0xff)
        };
        let syntax_comment = if dark {
            Color::rgba(0xb9, 0xb9, 0xb9, 0xff)
        } else {
            Color::rgba(0x52, 0x52, 0x52, 0xff)
        };
        let tool_secondary = if dark {
            Color::rgba(0x90, 0xca, 0x90, 0xff)
        } else {
            Color::rgba(0x2f, 0x7d, 0x33, 0xff)
        };

        let cases: &[(&str, &str, usize, Color)] = &[
            ("View(color:#e11d48) > Icon(color='inherit')", "id:custom-view-inherit", 0, rose),
            ("Text(color='secondary') > Icon", "id:text-secondary", 0, secondary_fg),
            ("FieldStatus(error, detached) icon", "id:field-status-error", 0, on_danger_muted),
            ("FieldStatus(warning, detached) icon", "id:field-status-warning", 0, on_warning_muted),
            ("FieldStatus(success, detached) icon", "id:field-status-success", 0, on_success_muted),
            ("Banner(error) status icon", "id:banner-error", 0, on_danger_muted),
            ("Banner(error) dismiss icon", "id:banner-error", 1, on_danger_muted),
            ("Token(red) leading icon", "id:token-red", 0, on_danger_muted),
            ("Token(red) remove close icon", "id:token-red", 1, on_danger_muted),
            ("Link(secondary, external) child icon", "id:link-secondary-ext", 0, secondary_fg),
            ("Link(secondary, external) externalLink icon", "id:link-secondary-ext", 1, secondary_fg),
            ("Link(disabled, external) externalLink icon", "id:link-disabled-ext", 0, text_disabled),
            ("TableRowStatusMarker(error)", "id:row-status-error", 0, icon_error),
            ("TableRowStatusMarker(star, #e11d48)", "id:row-status-custom", 0, rose),
            ("TableDetail expand chevron", "role:button[Expand RowAlpha]", 0, icon_secondary),
            ("ChatMessageMetadata(error)", "id:chat-meta-error", 0, danger),
            ("ChatToolCalls status icon", "id:chat-tool-calls", 0, tool_secondary),
            ("CodeBlock collapsible chevron", "id:code-block", 0, syntax_comment),
            ("ChatComposer(error) status icon", "id:chat-composer-error", 1, on_danger_muted),
            ("Breadcrumbs link startIcon", "id:breadcrumbs", 0, secondary_fg),
            ("Breadcrumbs separator icon", "id:breadcrumbs", 1, secondary_fg),
            ("DropdownMenuItem(destructive, icon='delete')", "role:menuitem[DeleteStr]", 0, danger),
            ("DropdownMenuItem(destructive, icon=<Icon />)", "role:menuitem[DeleteJsx]", 0, danger),
            ("DropdownMenuItem(disabled, icon='archive')", "role:menuitem[ArchiveDisabled]", 0, text_disabled),
        ];

        for &(label, selector, idx, expected) in cases {
            let canvases = descendant_canvases(&app, &paints, selector)?;
            let got = canvases.get(idx).map(|c| c.3.as_slice()).unwrap_or(&[]);
            if got != [expected] {
                mismatches.push(format!(
                    "[{mode}] {label}: expected [#{:08x}], got {}",
                    expected.0,
                    fmt_colors(got)
                ));
            }
        }
    }

    // Verify Rust explicit IconColor::Inherit inside a custom colored view in dark mode
    #[component]
    fn RustColoredInheritView() -> impl IntoElement {
        view()
            .p(px(16.))
            .text_color(rgb(0xe11d48))
            .child(astryx_nsh::icon("star").color(astryx_nsh::IconColor::Inherit))
            .test_id("rust-colored-inherit")
    }
    let mut rust_cfg = EngineConfig::new(windowed_root::<RustColoredInheritView>());
    rust_cfg.environment.os = Os::MacOs;
    rust_cfg.environment.idiom = Idiom::Desktop;
    rust_cfg.environment.color_scheme = ColorScheme::Dark;
    let mut rust_app = Headless::start(rust_cfg).map_err(|e| e.to_string())?;
    let rust_paints = attach_canvas_observer(&mut rust_app);
    rust_app.wait_for("id:rust-colored-inherit")?;
    rust_app.wait(Duration::from_millis(60))?;
    let rust_canvases = descendant_canvases(&rust_app, &rust_paints, "id:rust-colored-inherit")?;
    let expected_rose = Color::rgba(0xe1, 0x1d, 0x48, 0xff);
    let rust_got = rust_canvases
        .first()
        .map(|c| c.3.as_slice())
        .unwrap_or(&[]);
    if rust_got != [expected_rose] {
        mismatches.push(format!(
            "[dark] Rust view().text_color(#e11d48) > icon().color(Inherit): expected [#{:08x}], got {}",
            expected_rose.0,
            fmt_colors(rust_got)
        ));
    }

    assert!(
        mismatches.is_empty(),
        "Icon foreground mismatches ({}):\n  {}",
        mismatches.len(),
        mismatches.join("\n  ")
    );
    Ok(())
}

#[test]
fn blocking_1_filled_and_scrim_containers_preserve_high_contrast_icon_foreground()
-> Result<(), String> {
    let source = r#"
import { mount, View, Text as NshText } from 'nsh';
import {
  Badge,
  CheckboxIndicator,
  Icon,
  List,
  ListItem,
  Overlay,
  RadioIndicator,
  StatusDot,
  createSwipe,
} from 'astryx-nsh/native';

mount(() => {
  const swipe = createSwipe({
    trailing: [
      {
        id: 'archive',
        label: 'SwipeArchive',
        variant: 'accent',
        icon: Icon({ icon: 'archive', size: 'sm' }),
        onActivate: () => {},
      },
      {
        id: 'delete',
        label: 'SwipeDelete',
        variant: 'destructive',
        icon: Icon({ icon: 'delete', size: 'sm' }),
        onActivate: () => {},
      },
    ],
  });

  return View({ style: { width: 760, padding: 12, gap: 10 }, children: [
    View({ testID: 'badge-warning', children: [
      Badge({ variant: 'warning', label: 'Warning', icon: Icon({ icon: 'warning', size: 'xsm' }) }),
    ]}),
    View({ testID: 'badge-error', children: [
      Badge({ variant: 'error', label: 'Error', icon: Icon({ icon: 'error', size: 'xsm' }) }),
    ]}),
    View({ testID: 'badge-info', children: [
      Badge({ variant: 'info', label: 'Info', icon: Icon({ icon: 'info', size: 'xsm' }) }),
    ]}),
    View({ testID: 'badge-success', children: [
      Badge({ variant: 'success', label: 'Success', icon: Icon({ icon: 'success', size: 'xsm' }) }),
    ]}),
    View({ testID: 'overlay-dark-scrim', children: [
      Overlay({
        scrim: 'dark',
        isOpen: true,
        content: Icon({ icon: 'star' }),
        children: View({ style: { width: 80, height: 40 } }),
      }),
    ]}),
    View({ testID: 'overlay-light-scrim', children: [
      Overlay({
        scrim: 'light',
        isOpen: true,
        content: Icon({ icon: 'star' }),
        children: View({ style: { width: 80, height: 40 } }),
      }),
    ]}),
    View({ testID: 'checkbox-ind', children: [
      CheckboxIndicator({ state: 'checked', children: Icon({ icon: 'star', size: 'xsm' }) }),
    ]}),
    View({ testID: 'radio-ind', children: [
      RadioIndicator({ state: 'checked', children: Icon({ icon: 'star', size: 'xsm' }) }),
    ]}),
    View({ testID: 'status-dot-accent', children: [
      StatusDot({ variant: 'accent', label: 'Online', icon: Icon({ icon: 'check', size: 'xsm' }) }),
    ]}),
    List({ children: [
      ListItem({ itemKey: 'row-1', label: 'SwipeTargetRow', swipe }),
    ]}),
    NshText({ children: 'FILLED_READY' }),
  ]});
});
"#;

    let mut mismatches = Vec::new();
    for dark in [false, true] {
        let mode = if dark { "dark" } else { "light" };
        let (mut app, paints) = start_js_with_idiom(source, dark, Os::Ios, Idiom::Phone)?;
        app.wait_for("text:FILLED_READY")?;
        app.drag(
            "text:SwipeTargetRow",
            point(px(-160.), px(0.)),
            DragOptions::default(),
        )?;
        app.wait(Duration::from_millis(80))?;

        let on_accent = if dark {
            Color::rgba(0x11, 0x11, 0x11, 0xff)
        } else {
            Color::rgba(0xff, 0xff, 0xff, 0xff)
        };
        let on_warning = Color::rgba(0x11, 0x11, 0x11, 0xff);
        let white = Color::rgba(0xff, 0xff, 0xff, 0xff);
        let dark_ink = Color::rgba(0x11, 0x11, 0x11, 0xff);

        let cases: &[(&str, &str, Color)] = &[
            ("Badge(warning) icon", "id:badge-warning", on_warning),
            ("Badge(error) icon", "id:badge-error", on_accent),
            ("Badge(info) icon", "id:badge-info", on_accent),
            ("Badge(success) icon", "id:badge-success", on_accent),
            ("Overlay(scrim='dark') icon", "id:overlay-dark-scrim", white),
            ("Overlay(scrim='light') icon", "id:overlay-light-scrim", dark_ink),
            ("CheckboxIndicator(checked) icon", "id:checkbox-ind", on_accent),
            ("RadioIndicator(checked) icon", "id:radio-ind", on_accent),
            ("StatusDot(accent) icon", "id:status-dot-accent", on_accent),
            ("ListItem swipe(accent) icon", "role:button[SwipeArchive]", on_accent),
            ("ListItem swipe(destructive) icon", "role:button[SwipeDelete]", on_accent),
        ];

        for &(label, selector, expected) in cases {
            let canvases = descendant_canvases(&app, &paints, selector)?;
            let got = canvases.first().map(|c| c.3.as_slice()).unwrap_or(&[]);
            if got != [expected] {
                mismatches.push(format!(
                    "[{mode}] {label}: expected [#{:08x}], got {}",
                    expected.0,
                    fmt_colors(got)
                ));
            }
        }
    }

    assert!(
        mismatches.is_empty(),
        "Filled/scrim container icon mismatches ({}):\n  {}",
        mismatches.len(),
        mismatches.join("\n  ")
    );
    Ok(())
}

#[test]
fn blocking_1_theme_remapped_icons_and_breadcrumb_menu_preserve_container_foreground()
-> Result<(), String> {
    let source = r#"
import { mount, View, Text } from 'nsh';
import {
  BreadcrumbItem,
  Breadcrumbs,
  Button,
  CheckboxInput,
  ComponentIconProvider,
  Icon,
  NavIcon,
  Step,
  Stepper,
  Toast,
} from 'astryx-nsh/native';

mount(() => ComponentIconProvider({
  customIcons: ['search', 'check'],
  renderIcon: (req) => () => Icon({
    icon: req.name === 'check' ? 'checkDouble' : 'star',
    size: req.size,
  }),
  children: [
    View({ style: { width: 640, padding: 16, gap: 12 }, children: [
      View({ testID: 'themed-standalone', children: [Icon({ icon: 'search' })] }),
      View({ testID: 'themed-error-color', children: [Icon({ icon: 'search', color: 'error' })] }),
      Button({
        testID: 'themed-primary-btn',
        variant: 'primary',
        label: 'Deploy',
        icon: Icon({ icon: 'search' }),
      }),
      NavIcon({
        testID: 'themed-nav-icon',
        icon: Icon({ icon: 'search' }),
      }),
      Stepper({
        activeStep: 1,
        onStepClick: () => {},
        children: [
          Step({ step: 0, label: 'ThemedStepDone' }),
          Step({ step: 1, label: 'ThemedStepActive' }),
        ],
      }),
      Toast({
        type: 'info',
        body: View({ testID: 'themed-toast-icon', children: [Icon({ icon: 'search' })] }),
      }),
      Breadcrumbs({ label: 'Path', children: [
        BreadcrumbItem({
          isCurrent: false,
          startIcon: Icon({ icon: 'book', size: 'sm' }),
          menu: [{ label: 'Workspace A' }],
          children: 'Workspaces',
        }),
        BreadcrumbItem({ isCurrent: true, children: 'Current' }),
      ]}),
      View({ testID: 'checkbox-label-icon', children: [
        CheckboxInput({ label: 'Accept', labelIcon: 'star' }),
      ]}),
      Text({ children: 'REMAPPED_READY' }),
    ]}),
  ],
}));
"#;

    let mut mismatches = Vec::new();
    for dark in [false, true] {
        let mode = if dark { "dark" } else { "light" };
        let (mut app, paints) = start_js(source, dark)?;
        app.wait_for("text:REMAPPED_READY")?;
        app.wait_for("role:button[ThemedStepDone, completed]")?;
        app.wait(Duration::from_millis(80))?;

        let fg = if dark {
            Color::rgba(0xff, 0xff, 0xff, 0xff)
        } else {
            Color::rgba(0x00, 0x00, 0x00, 0xff)
        };
        let icon_error = if dark {
            Color::rgba(0xff, 0xae, 0xa7, 0xff)
        } else {
            Color::rgba(0xc0, 0x26, 0x2c, 0xff)
        };
        let on_accent = if dark {
            Color::rgba(0x11, 0x11, 0x11, 0xff)
        } else {
            Color::rgba(0xff, 0xff, 0xff, 0xff)
        };
        let toast_fg = if dark {
            Color::rgba(0x26, 0x26, 0x26, 0xff)
        } else {
            Color::rgba(0xff, 0xff, 0xff, 0xff)
        };
        let secondary_fg = if dark {
            Color::rgba(0x9e, 0x9e, 0x9e, 0xff)
        } else {
            Color::rgba(0x47, 0x47, 0x47, 0xff)
        };

        let cases: &[(&str, &str, Color)] = &[
            ("Theme-remapped standalone Icon", "id:themed-standalone", fg),
            ("Theme-remapped explicit color='error' Icon", "id:themed-error-color", icon_error),
            ("Theme-remapped Icon inside Button(primary)", "id:themed-primary-btn", on_accent),
            ("Theme-remapped Icon inside NavIcon", "id:themed-nav-icon", on_accent),
            ("Theme-remapped check inside Stepper completed", "role:button[ThemedStepDone, completed]", on_accent),
            ("Theme-remapped Icon inside Toast(info)", "id:themed-toast-icon", toast_fg),
            ("BreadcrumbItem(isCurrent=false, menu) startIcon", "role:button[Workspaces]", secondary_fg),
            ("Checkbox labelIcon='star' dark-mode contrast", "id:checkbox-label-icon", fg),
        ];

        for &(label, selector, expected) in cases {
            let canvases = descendant_canvases(&app, &paints, selector)?;
            let got = canvases.first().map(|c| c.3.as_slice()).unwrap_or(&[]);
            if got != [expected] {
                mismatches.push(format!(
                    "[{mode}] {label}: expected [#{:08x}], got {}",
                    expected.0,
                    fmt_colors(got)
                ));
            }
        }
    }

    assert!(
        mismatches.is_empty(),
        "Theme-remapped / BreadcrumbItem icon mismatches ({}):\n  {}",
        mismatches.len(),
        mismatches.join("\n  ")
    );
    Ok(())
}

#[test]
fn blocking_2_theme_tsx_registers_all_14_new_builtin_icons() -> Result<(), String> {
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
    let transpiled_theme = String::from_utf8(output.stdout).map_err(|e| e.to_string())?;
    let inlined_theme = transpiled_theme
        .replace("export function ", "function ")
        .replace("export { MediaTheme };", "");

    let new_icons = [
        "star",
        "bookmark",
        "notification",
        "tag",
        "download",
        "share",
        "delete",
        "rocket",
        "book",
        "code",
        "shield",
        "edit",
        "archive",
        "settings",
    ];

    let overrides: Vec<String> = new_icons
        .iter()
        .map(|name| format!("{name}: () => Text({{ children: 'CUSTOM-{name}' }})"))
        .collect();
    let rendered_icons: Vec<String> = new_icons
        .iter()
        .map(|name| format!("Icon({{ icon: '{name}' }})"))
        .collect();

    let bundle_source = format!(
        r#"
import {{ mount, Text, effect }} from 'nsh';
import {{ Table }} from 'astryx-nsh/native';
function __jsx(type, props, ...children) {{
  const next = Object.assign({{}}, props || {{}});
  if (children.length === 1) next.children = children[0];
  else if (children.length > 1) next.children = children;
  return type(next);
}}
{inlined_theme}

mount(() => {{
  const custom = defineTheme({{
    name: 'custom-14',
    componentIcons: {{ 'table-row-expand': 'star' }},
    icons: {{
      search: () => Text({{ children: 'CUSTOM-search' }}),
      {overrides}
    }},
  }});
  const builtInExpand = defineTheme({{
    name: 'builtin-star-expand',
    componentIcons: {{ 'table-row-expand': 'star' }},
  }});
  const makeDetailPlugin = (label) => ({{
    bindDetailRow: (binding) => {{
      effect(() => {{
        binding.update({{ expandable: true, open: false, label, clickRow: false, muted: false }});
      }});
      return null;
    }},
    onToggleDetail: () => {{}},
    renderExpanded: () => Text({{ children: 'Expanded' }}),
  }});
  return View({{ style: {{ width: 520, padding: 16, gap: 8 }}, children: [
    Theme({{
      theme: custom,
      children: View({{ style: {{ gap: 4 }}, children: [
        Icon({{ icon: 'search' }}),
        {rendered},
        Table({{
          label: 'CustomExpandTable',
          idKey: 'id',
          columns: [{{ key: 'name', header: 'Name' }}],
          data: [{{ id: '1', name: 'RowCustom' }}],
          plugins: {{ detail: makeDetailPlugin('RowCustom') }},
        }}),
      ]}}),
    }}),
    Theme({{
      theme: builtInExpand,
      children: Table({{
        label: 'BuiltinExpandTable',
        idKey: 'id',
        columns: [{{ key: 'name', header: 'Name' }}],
        data: [{{ id: '1', name: 'RowBuiltin' }}],
        plugins: {{ detail: makeDetailPlugin('RowBuiltin') }},
      }}),
    }}),
    Text({{ children: 'THEME_NEW_ICONS_READY' }})
  ]}});
}});
"#,
        inlined_theme = inlined_theme,
        overrides = overrides.join(",\n      "),
        rendered = rendered_icons.join(",\n        "),
    );

    let (mut app, paints) = start_js(&bundle_source, true)?;
    app.wait_for("text:THEME_NEW_ICONS_READY")?;
    app.wait_for("text:CUSTOM-search")?;
    app.wait_for("role:button[Expand RowCustom]")?;
    app.wait_for("role:button[Expand RowBuiltin]")?;
    app.wait(Duration::from_millis(80))?;

    let mut dropped = Vec::new();
    for name in new_icons {
        if !app.screen().shows(&format!("CUSTOM-{name}")) {
            dropped.push(name);
        }
    }
    assert!(
        dropped.is_empty(),
        "defineTheme dropped {}/14 new built-in icon overrides: {dropped:?}",
        dropped.len()
    );

    // Custom 'table-row-expand': 'star' must render the themed star inside the expand button
    let expand_custom = descendant_canvases(&app, &paints, "role:button[Expand RowCustom]")?;
    assert!(
        expand_custom.is_empty(),
        "expected text override CUSTOM-star inside Expand RowCustom instead of fallback chevronRight SVG"
    );

    // Built-in 'table-row-expand': 'star' without custom icons must render SVG with TableDetail's IconColor::Secondary
    let expand_builtin = descendant_canvases(&app, &paints, "role:button[Expand RowBuiltin]")?;
    let icon_secondary_dark = Color::rgba(0x9e, 0x9e, 0x9e, 0xff);
    assert_eq!(expand_builtin.len(), 1, "expected star SVG inside Expand RowBuiltin");
    assert_eq!(
        expand_builtin[0].3,
        vec![icon_secondary_dark],
        "themed built-in table-row-expand icon must inherit TableDetail secondary color (#9e9e9e), got {:?}",
        expand_builtin[0].3
    );

    Ok(())
}

fn lum(rgba: u32) -> f32 {
    let r = ((rgba >> 24) & 0xff) as f32 / 255.0;
    let g = ((rgba >> 16) & 0xff) as f32 / 255.0;
    let b = ((rgba >> 8) & 0xff) as f32 / 255.0;
    0.2126 * r + 0.7152 * g + 0.0722 * b
}

fn transpile_tsx_file(rel_path: &str, strip_pattern: Option<&str>) -> Result<String, String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let file_path = root.join(rel_path);
    let strip_js = match strip_pattern {
        Some(pat) => format!(".replace(/{pat}/, '')"),
        None => String::new(),
    };
    let transpile_script = format!(
        r#"
import {{ readFileSync }} from 'node:fs';
const raw = readFileSync({:?}, 'utf8'){strip_js};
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
        file_path.to_string_lossy()
    );
    let output = Command::new("bun")
        .arg("-e")
        .arg(&transpile_script)
        .output()
        .map_err(|e| format!("failed to invoke bun: {e}"))?;
    if !output.status.success() {
        return Err(format!(
            "bun transpile failed for {rel_path}: {}",
            String::from_utf8_lossy(&output.stderr)
        ));
    }
    String::from_utf8(output.stdout).map_err(|e| e.to_string())
}

fn inlined_theme_tsx() -> Result<String, String> {
    let transpiled = transpile_tsx_file(
        "src/components/theme.tsx",
        Some(r#"export \{[\s\S]*?\} from "astryx-nsh\/SyntaxTheme";"#),
    )?;
    Ok(transpiled
        .replace("export function ", "function ")
        .replace("export { MediaTheme };", ""))
}

fn inlined_layer_tsx() -> Result<String, String> {
    let transpiled = transpile_tsx_file("src/components/layer.tsx", None)?;
    Ok(transpiled
        .replace("export function ", "function ")
        .replace("export { LayerProvider };", "")
        .replace(
            "import { ToastViewport } from \"astryx-nsh/Toast\";",
            "function ToastViewport(props) { return props.children; }",
        ))
}

#[test]
fn regression_two_tables_under_one_theme_isolate_row_expand_keys() -> Result<(), String> {
    let theme_js = inlined_theme_tsx()?;
    let stateful_source = format!(
        r#"
import {{ mount, Text, effect, signal }} from 'nsh';
import {{ Table }} from 'astryx-nsh/native';
function __jsx(type, props, ...children) {{
  const next = Object.assign({{}}, props || {{}});
  if (children.length === 1) next.children = children[0];
  else if (children.length > 1) next.children = children;
  return type(next);
}}
{theme_js}

mount(() => {{
  const custom = defineTheme({{
    name: 'shared-theme',
    componentIcons: {{
      'table-row-expand': ({{ expanded }}) => ({{
        icon: expanded ? 'arrowDown' : 'star',
      }}),
    }},
    icons: {{
      arrowDown: () => Text({{ children: 'OPEN-GLYPH' }}),
      star: () => Text({{ children: 'CLOSED-GLYPH' }}),
    }},
  }});
  const openA = signal(true);
  const openB = signal(false);
  const makeDetail = (label, openSig) => ({{
    bindDetailRow: (binding) => {{
      effect(() => {{
        binding.update({{
          expandable: true,
          open: openSig(),
          label,
          clickRow: false,
          muted: false,
        }});
      }});
      return null;
    }},
    onToggleDetail: () => openSig.set(!openSig()),
    renderExpanded: () => Text({{ children: `Expanded-${{label}}` }}),
  }});

  return Theme({{
    theme: custom,
    children: View({{ style: {{ width: 520, padding: 16, gap: 12 }}, children: [
      Table({{
        label: 'TableA',
        idKey: 'id',
        columns: [{{ key: 'name', header: 'Name' }}],
        data: [{{ id: '1', name: 'RowA' }}],
        plugins: {{ detail: makeDetail('RowA', openA) }},
      }}),
      Table({{
        label: 'TableB',
        idKey: 'id',
        columns: [{{ key: 'name', header: 'Name' }}],
        data: [{{ id: '1', name: 'RowB' }}],
        plugins: {{ detail: makeDetail('RowB', openB) }},
      }}),
      Text({{ children: 'TWO_TABLES_READY' }}),
    ]}}),
  }});
}});
"#
    );

    let svg_source = format!(
        r#"
import {{ mount, Text, effect }} from 'nsh';
import {{ Table }} from 'astryx-nsh/native';
function __jsx(type, props, ...children) {{
  const next = Object.assign({{}}, props || {{}});
  if (children.length === 1) next.children = children[0];
  else if (children.length > 1) next.children = children;
  return type(next);
}}
{theme_js}

mount(() => {{
  const svgTheme = defineTheme({{
    name: 'shared-svg-theme',
    componentIcons: {{ 'table-row-expand': 'star' }},
  }});
  const makeDetail = (label) => ({{
    bindDetailRow: (binding) => {{
      effect(() => {{
        binding.update({{ expandable: true, open: false, label, clickRow: false, muted: false }});
      }});
      return null;
    }},
    onToggleDetail: () => {{}},
    renderExpanded: () => Text({{ children: 'Expanded' }}),
  }});

  return Theme({{
    theme: svgTheme,
    children: View({{ style: {{ width: 520, padding: 16, gap: 12 }}, children: [
      Table({{
        label: 'SvgTableA',
        idKey: 'id',
        columns: [{{ key: 'name', header: 'Name' }}],
        data: [{{ id: '1', name: 'SvgRowA' }}],
        plugins: {{ detail: makeDetail('SvgRowA') }},
      }}),
      Table({{
        label: 'SvgTableB',
        idKey: 'id',
        columns: [{{ key: 'name', header: 'Name' }}],
        data: [{{ id: '1', name: 'SvgRowB' }}],
        plugins: {{ detail: makeDetail('SvgRowB') }},
      }}),
      Text({{ children: 'SVG_TABLES_READY' }}),
    ]}}),
  }});
}});
"#
    );

    let (mut app, _) = start_js(&stateful_source, true)?;
    app.wait_for("text:TWO_TABLES_READY")?;
    app.wait_for("role:button[Collapse RowA]")?;
    app.wait_for("role:button[Expand RowB]")?;
    app.wait(Duration::from_millis(80))?;
    assert!(app.screen().shows("OPEN-GLYPH"), "TableA must show OPEN-GLYPH");
    assert!(app.screen().shows("CLOSED-GLYPH"), "TableB must show CLOSED-GLYPH");

    let (mut svg_app, svg_paints) = start_js(&svg_source, true)?;
    svg_app.wait_for("text:SVG_TABLES_READY")?;
    svg_app.wait_for("role:button[Expand SvgRowA]")?;
    svg_app.wait_for("role:button[Expand SvgRowB]")?;
    svg_app.wait(Duration::from_millis(80))?;

    let a_canvases = descendant_canvases(&svg_app, &svg_paints, "role:button[Expand SvgRowA]")?;
    let b_canvases = descendant_canvases(&svg_app, &svg_paints, "role:button[Expand SvgRowB]")?;
    assert_eq!(a_canvases.len(), 1, "expected SVG expand glyph in TableA");
    assert_eq!(b_canvases.len(), 1, "expected SVG expand glyph in TableB");
    Ok(())
}

#[test]
fn regression_inline_code_keeps_contrast_inside_icon_inheriting_containers() -> Result<(), String> {
    let source = r#"
import { mount, View, Text as NshText } from 'nsh';
import { Badge, Button, Code, Overlay } from 'astryx-nsh/native';

mount(() => View({ style: { width: 600, padding: 16, gap: 12 }, children: [
  Button({
    variant: 'primary',
    label: 'Run deploy',
    children: ['Run ', Code({ children: 'CODE_BTN' })],
  }),
  Overlay({
    scrim: 'dark',
    isOpen: true,
    content: Code({ children: 'CODE_DARK_OV' }),
    children: View({ style: { width: 120, height: 48 } }),
  }),
  Overlay({
    scrim: 'light',
    isOpen: true,
    content: Code({ children: 'CODE_LIGHT_OV' }),
    children: View({ style: { width: 120, height: 48 } }),
  }),
  Badge({
    variant: 'info',
    label: Code({ children: 'CODE_BADGE' }),
  }),
  NshText({ children: 'CODE_REPRO_READY' }),
]}));
"#;

    let mut failures = Vec::new();
    for dark in [false, true] {
        let mode = if dark { "dark" } else { "light" };
        let (mut app, _) = start_js(source, dark)?;
        app.wait_for("text:CODE_REPRO_READY")?;
        app.wait(Duration::from_millis(80))?;

        for (name, text_sel) in [
            ("Button(primary) > Code", "text:CODE_BTN"),
            ("Overlay(scrim='dark') > Code", "text:CODE_DARK_OV"),
            ("Overlay(scrim='light') > Code", "text:CODE_LIGHT_OV"),
            ("Badge(info) > Code", "text:CODE_BADGE"),
        ] {
            let bg = app
                .screen()
                .view_style(text_sel)?
                .and_then(|s| s.background_color)
                .unwrap_or(0);
            let fg = app.screen().span_style(text_sel)?.color.0;
            let diff = (lum(bg) - lum(fg)).abs();
            if diff < 0.25 {
                failures.push(format!(
                    "[{mode}] {name}: unreadable fg=#{fg:08x} on bg=#{bg:08x} (lum_diff={diff:.3})"
                ));
            }
        }
    }

    assert!(
        failures.is_empty(),
        "Inline <Code> lost contrast inside icon-inheriting containers:\n  {}",
        failures.join("\n  ")
    );
    Ok(())
}

#[test]
fn regression_infotip_and_tooltip_react_to_text_and_link_color_flips() -> Result<(), String> {
    let source = r#"
import { mount, View, Text as NshText, signal } from 'nsh';
import { Button, Icon, InfoTip, Link, Text, Tooltip } from 'astryx-nsh/native';

mount(() => {
  const colorA = signal('secondary');
  const colorB = signal('inherit');
  return View({ style: { width: 640, padding: 16, gap: 12 }, children: [
    Button({
      label: 'FlipColors',
      onClick: () => {
        colorA.set('inherit');
        colorB.set('secondary');
      },
    }),
    View({ testID: 'text-sec-to-inh', children: [
      Text({
        get color() { return colorA(); },
        children: [
          View({ testID: 'a-direct-icon', children: [Icon({ icon: 'star', size: 'sm' })] }),
          View({ testID: 'a-infotip', children: [InfoTip({ content: 'Help A' })] }),
          View({ testID: 'a-tooltip', children: [Tooltip({ content: 'Tip A', children: Icon({ icon: 'book', size: 'sm' }) })] }),
        ],
      }),
    ]}),
    View({ testID: 'text-inh-to-sec', children: [
      Text({
        get color() { return colorB(); },
        children: [
          View({ testID: 'b-direct-icon', children: [Icon({ icon: 'star', size: 'sm' })] }),
          View({ testID: 'b-infotip', children: [InfoTip({ content: 'Help B' })] }),
          View({ testID: 'b-tooltip', children: [Tooltip({ content: 'Tip B', children: Icon({ icon: 'book', size: 'sm' }) })] }),
        ],
      }),
    ]}),
    View({ testID: 'link-sec-to-inh', children: [
      Link({
        href: 'https://example.com',
        get color() { return colorA(); },
        children: [
          View({ testID: 'l-infotip', children: [InfoTip({ content: 'Help L' })] }),
        ],
      }),
    ]}),
    NshText({ children: 'REACTIVE_READY' }),
  ]});
});
"#;

    let (mut app, paints) = start_js(source, true)?;
    app.wait_for("text:REACTIVE_READY")?;
    app.wait(Duration::from_millis(60))?;

    app.press("role:button[FlipColors]")?;
    app.wait(Duration::from_millis(80))?;

    let white = Color::rgba(0xff, 0xff, 0xff, 0xff);
    let secondary_dark = Color::rgba(0x9e, 0x9e, 0x9e, 0xff);

    let a_direct = descendant_canvases(&app, &paints, "id:a-direct-icon")?;
    let a_infotip = descendant_canvases(&app, &paints, "id:a-infotip")?;
    let a_tooltip = descendant_canvases(&app, &paints, "id:a-tooltip")?;
    let b_direct = descendant_canvases(&app, &paints, "id:b-direct-icon")?;
    let b_infotip = descendant_canvases(&app, &paints, "id:b-infotip")?;
    let b_tooltip = descendant_canvases(&app, &paints, "id:b-tooltip")?;
    let l_infotip = descendant_canvases(&app, &paints, "id:l-infotip")?;

    assert_eq!(a_direct[0].3, vec![white]);
    assert_eq!(b_direct[0].3, vec![secondary_dark]);
    assert_eq!(a_infotip[0].3, vec![secondary_dark], "Text(secondary->inherit) InfoTip");
    assert_eq!(a_tooltip[0].3, vec![white], "Text(secondary->inherit) Tooltip");
    assert_eq!(b_infotip[0].3, vec![secondary_dark], "Text(inherit->secondary) InfoTip");
    assert_eq!(b_tooltip[0].3, vec![secondary_dark], "Text(inherit->secondary) Tooltip");
    assert_eq!(l_infotip[0].3, vec![secondary_dark], "Link(secondary->inherit) InfoTip");
    Ok(())
}

#[test]
fn regression_dropdown_menu_button_data_items_and_sibling_rows_inherit_icon_foreground()
-> Result<(), String> {
    let data_menu_source = r#"
import { mount, View, Text as NshText } from 'nsh';
import { DropdownMenu, Icon } from 'astryx-nsh/native';

mount(() => View({ style: { width: 720, padding: 16, gap: 16 }, children: [
  DropdownMenu({
    isMenuOpen: true,
    button: {
      variant: 'primary',
      label: 'PrimaryMenuBtn',
      icon: Icon({ icon: 'star', size: 'sm' }),
    },
    items: [
      {
        id: 'del-jsx',
        label: 'DataDelJsx',
        variant: 'destructive',
        icon: Icon({ icon: 'delete', size: 'sm' }),
      },
      {
        id: 'dis-jsx',
        label: 'DataDisJsx',
        isDisabled: true,
        icon: Icon({ icon: 'archive', size: 'sm' }),
      },
      {
        id: 'sub-data-dis',
        label: 'SubDataDisabled',
        isDisabled: true,
        icon: 'share',
        items: [{ id: 'inner', label: 'Inner' }],
      },
    ],
  }),
  NshText({ children: 'DD_DATA_READY' }),
]}));
"#;

    let compound_menu_source = r#"
import { mount, View, Text as NshText } from 'nsh';
import {
  DropdownMenu,
  DropdownMenuCheckboxItem,
  DropdownMenuRadioGroup,
  DropdownMenuRadioItem,
  DropdownMenuSubMenu,
} from 'astryx-nsh/native';

mount(() => View({ style: { width: 720, padding: 16, gap: 16 }, children: [
  DropdownMenu({
    isMenuOpen: true,
    button: { label: 'CompoundSiblings' },
    children: [
      DropdownMenuSubMenu({
        isDisabled: true,
        icon: 'archive',
        label: 'SubCompoundDisabled',
        children: NshText({ children: 'SubBody' }),
      }),
      DropdownMenuCheckboxItem({
        isDisabled: true,
        value: true,
        icon: 'star',
        label: 'CheckDisabled',
      }),
      DropdownMenuRadioGroup({
        label: 'Group',
        value: 'a',
        children: DropdownMenuRadioItem({
          isDisabled: true,
          value: 'a',
          icon: 'bookmark',
          label: 'RadioDisabled',
        }),
      }),
    ],
  }),
  NshText({ children: 'DD_COMPOUND_READY' }),
]}));
"#;

    let mut mismatches = Vec::new();
    for dark in [false, true] {
        let mode = if dark { "dark" } else { "light" };
        let on_accent = if dark {
            Color::rgba(0x11, 0x11, 0x11, 0xff)
        } else {
            Color::rgba(0xff, 0xff, 0xff, 0xff)
        };
        let danger = if dark {
            Color::rgba(0xff, 0x70, 0x5d, 0xff)
        } else {
            Color::rgba(0xc9, 0x30, 0x3a, 0xff)
        };
        let text_disabled = if dark {
            Color::rgba(0x52, 0x52, 0x52, 0xff)
        } else {
            Color::rgba(0x91, 0x91, 0x91, 0xff)
        };

        let (mut data_app, data_paints) = start_js(data_menu_source, dark)?;
        data_app.wait_for("text:DD_DATA_READY")?;
        data_app.wait_for("role:menuitem[DataDelJsx]")?;
        data_app.wait(Duration::from_millis(80))?;

        let btn_canvases =
            descendant_canvases(&data_app, &data_paints, "role:button[PrimaryMenuBtn]")?;
        if btn_canvases.first().map(|c| c.3.as_slice()) != Some(&[on_accent]) {
            mismatches.push(format!(
                "[{mode}] DropdownMenu primary button JSX icon: expected [#{:08x}], got {}",
                on_accent.0,
                btn_canvases
                    .first()
                    .map(|c| fmt_colors(&c.3))
                    .unwrap_or_default()
            ));
        }

        for (label, sel, expected) in [
            ("DropdownMenu(items) destructive JSX icon", "role:menuitem[DataDelJsx]", danger),
            ("DropdownMenu(items) disabled JSX icon", "role:menuitem[DataDisJsx]", text_disabled),
            ("DropdownMenu(items) disabled submenu icons", "role:menuitem[SubDataDisabled]", text_disabled),
        ] {
            let canvases = descendant_canvases(&data_app, &data_paints, sel)?;
            assert!(!canvases.is_empty(), "expected canvases for {label}");
            for (idx, c) in canvases.iter().enumerate() {
                if c.3 != vec![expected] {
                    mismatches.push(format!(
                        "[{mode}] {label} canvas[{idx}]: expected [#{:08x}], got {}",
                        expected.0,
                        fmt_colors(&c.3)
                    ));
                }
            }
        }

        let (mut comp_app, comp_paints) = start_js(compound_menu_source, dark)?;
        comp_app.wait_for("text:DD_COMPOUND_READY")?;
        comp_app.wait_for("role:menuitem[SubCompoundDisabled]")?;
        comp_app.wait(Duration::from_millis(80))?;

        for (label, sel) in [
            ("DropdownMenuSubMenu(disabled)", "role:menuitem[SubCompoundDisabled]"),
            ("DropdownMenuRadioItem(disabled)", "role:menuitemradio[RadioDisabled]"),
        ] {
            let canvases = descendant_canvases(&comp_app, &comp_paints, sel)?;
            assert!(!canvases.is_empty(), "expected canvases for {label}");
            for (idx, c) in canvases.iter().enumerate() {
                if c.3 != vec![text_disabled] {
                    mismatches.push(format!(
                        "[{mode}] {label} canvas[{idx}]: expected [#{:08x}], got {}",
                        text_disabled.0,
                        fmt_colors(&c.3)
                    ));
                }
            }
        }
        // Checked disabled DropdownMenuCheckboxItem renders CheckboxIndicator's inverse checkmark
        // canvas first (on_accent), followed by the row's disabled leading icon (text_disabled).
        let check_canvases =
            descendant_canvases(&comp_app, &comp_paints, "role:menuitemcheckbox[CheckDisabled]")?;
        assert_eq!(
            check_canvases.len(),
            2,
            "expected CheckboxIndicator checkmark + leading icon for CheckDisabled"
        );
        if check_canvases[0].3 != vec![on_accent] {
            mismatches.push(format!(
                "[{mode}] DropdownMenuCheckboxItem(disabled) indicator canvas[0]: expected [#{:08x}], got {}",
                on_accent.0,
                fmt_colors(&check_canvases[0].3)
            ));
        }
        if check_canvases[1].3 != vec![text_disabled] {
            mismatches.push(format!(
                "[{mode}] DropdownMenuCheckboxItem(disabled) icon canvas[1]: expected [#{:08x}], got {}",
                text_disabled.0,
                fmt_colors(&check_canvases[1].3)
            ));
        }
    }

    assert!(
        mismatches.is_empty(),
        "DropdownMenu icon foreground inheritance failures ({}):\n  {}",
        mismatches.len(),
        mismatches.join("\n  ")
    );
    Ok(())
}

#[test]
fn regression_media_theme_off_and_use_layer_popups_do_not_bleed_container_foreground()
-> Result<(), String> {
    let layer_js = inlined_layer_tsx()?;
    let source = format!(
        r#"
import {{ mount, View, Text as NshText }} from 'nsh';
import {{
  Banner,
  Icon,
  MediaTheme,
  Overlay,
  Text,
}} from 'astryx-nsh/native';
function __jsx(type, props, ...children) {{
  const next = Object.assign({{}}, props || {{}});
  if (children.length === 1) next.children = children[0];
  else if (children.length > 1) next.children = children;
  return type(next);
}}
{layer_js}

mount(() => {{
  const bannerLayer = useLayer({{ mode: 'fixed' }});
  const overlayLayer = useLayer({{ mode: 'fixed' }});
  bannerLayer.show();
  overlayLayer.show();

  return View({{ style: {{ width: 680, padding: 16, gap: 16 }}, children: [
    Overlay({{
      scrim: 'dark',
      isOpen: true,
      content: View({{ children: [
        MediaTheme({{
          mode: 'off',
          children: View({{
            testID: 'media-off-card',
            style: {{ backgroundColor: '#ffffff', padding: 8 }},
            children: [
              Icon({{ icon: 'star', size: 'sm' }}),
              Text({{ children: 'MediaOffText' }}),
            ],
          }}),
        }}),
        overlayLayer.render(
          View({{
            testID: 'layer-in-overlay',
            style: {{ backgroundColor: '#ffffff', padding: 12 }},
            children: [
              Icon({{ icon: 'star', size: 'sm' }}),
              Text({{ children: 'OverlayLayerText' }}),
            ],
          }}),
          {{ x: 20, y: 140, role: 'dialog', 'aria-label': 'Overlay layer' }}
        ),
      ]}}),
      children: View({{ style: {{ width: 200, height: 80 }} }}),
    }}),
    Banner({{
      status: 'error',
      title: 'Deploy failed',
      description: View({{
        children: [
          NshText({{ children: 'Trigger context' }}),
          bannerLayer.render(
            View({{
              testID: 'layer-in-banner',
              style: {{ backgroundColor: '#ffffff', padding: 12 }},
              children: [
                Icon({{ icon: 'info', size: 'sm' }}),
                Text({{ children: 'BannerLayerText' }}),
              ],
            }}),
            {{ x: 20, y: 260, role: 'dialog', 'aria-label': 'Banner layer' }}
          ),
        ],
      }}),
    }}),
    NshText({{ children: 'BLEED_REPRO_READY' }}),
  ]}});
}});
"#
    );

    let (mut app, paints) = start_js(&source, false)?;
    app.wait_for("text:BLEED_REPRO_READY")?;
    app.wait_for("text:BannerLayerText")?;
    app.wait_for("text:OverlayLayerText")?;
    app.wait(Duration::from_millis(80))?;

    let black = Color::rgba(0x00, 0x00, 0x00, 0xff);
    let media_off_icons = descendant_canvases(&app, &paints, "id:media-off-card")?;
    let media_off_text = app.screen().span_style("text:MediaOffText")?.color.0;
    let ov_layer_icons = descendant_canvases(&app, &paints, "id:layer-in-overlay")?;
    let ov_layer_text = app.screen().span_style("text:OverlayLayerText")?.color.0;
    let bn_layer_icons = descendant_canvases(&app, &paints, "id:layer-in-banner")?;
    let bn_layer_text = app.screen().span_style("text:BannerLayerText")?.color.0;

    assert_eq!(media_off_icons[0].3, vec![black], "Overlay > MediaTheme(off) Icon");
    assert_eq!(media_off_text, black.0, "Overlay > MediaTheme(off) Text");
    assert_eq!(ov_layer_icons[0].3, vec![black], "Overlay > useLayer() Icon");
    assert_eq!(ov_layer_text, black.0, "Overlay > useLayer() Text");
    assert_eq!(bn_layer_icons[0].3, vec![black], "Banner(error) > useLayer() Icon");
    assert_eq!(bn_layer_text, black.0, "Banner(error) > useLayer() Text");
    Ok(())
}
