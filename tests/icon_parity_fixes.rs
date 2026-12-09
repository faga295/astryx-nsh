#![cfg(not(target_arch = "wasm32"))]

use nsh_core::{
    Color, MountItem, NodeId, ViewKind,
    canvas::{CanvasOp, Paint},
    platform::{ColorScheme, Idiom, Os},
    prelude::*,
};
use nsh_engine::{Bundle, EngineConfig};
use nsh_testing::{Headless, windowed_root};
use std::{
    collections::HashMap,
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

fn start_js(source: &str, dark: bool) -> Result<(Headless, CanvasPaints), String> {
    let mut config = EngineConfig::new(Bundle::source(source.to_owned()));
    config.ui_sets = vec![astryx_nsh::registry()];
    config.environment.os = Os::MacOs;
    config.environment.idiom = Idiom::Desktop;
    config.environment.color_scheme = if dark {
        ColorScheme::Dark
    } else {
        ColorScheme::Light
    };
    let mut app = Headless::start(config).map_err(|error| error.to_string())?;
    let paints = attach_canvas_observer(&mut app);
    Ok((app, paints))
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
        (16.0, 16.0),
        "unsized <Icon /> inside <NavIcon> must default to 16x16 (sm), got {}x{}",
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
    assert_eq!((named[0].1, named[0].2), (16.0, 16.0));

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
        (16.0, 16.0),
        "Rust NavIcon unsized icon must default to 16x16"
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
