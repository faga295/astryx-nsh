#![cfg(not(target_arch = "wasm32"))]

use astryx_nsh::{ButtonSize, ButtonVariant, NodeContent, button, card, overlay, v_stack};
use nsh_core::{
    Color, MountItem, NodeId, ViewKind, ViewStyle,
    canvas::{CanvasOp, Paint},
    geometry::{Edges, Points, Size, px},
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

type PaintMap = Arc<Mutex<HashMap<NodeId, Vec<Color>>>>;
type StyleMap = Arc<Mutex<HashMap<NodeId, ViewStyle>>>;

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

fn start_observed(
    source: &str,
    dark: bool,
    width: f32,
    height: f32,
) -> Result<(Headless, StyleMap, PaintMap), String> {
    start_observed_with_insets(source, dark, width, height, Edges::default())
}

fn start_observed_with_insets(
    source: &str,
    dark: bool,
    width: f32,
    height: f32,
    insets: Edges<Points>,
) -> Result<(Headless, StyleMap, PaintMap), String> {
    let mut config = EngineConfig::new(Bundle::source(source.to_owned()));
    config.environment.os = Os::MacOs;
    config.environment.idiom = Idiom::Desktop;
    config.environment.color_scheme = if dark {
        ColorScheme::Dark
    } else {
        ColorScheme::Light
    };
    config.environment.safe_area = insets;
    config.environment.window = Size {
        width: px(width),
        height: px(height),
    };
    config.viewport = Size {
        width: px(width),
        height: px(height),
    };
    config.ui_sets = vec![astryx_nsh::registry()];
    let mut app = Headless::start(config).map_err(|e| e.to_string())?;
    let styles: StyleMap = Arc::new(Mutex::new(HashMap::new()));
    let paints: PaintMap = Arc::new(Mutex::new(HashMap::new()));
    let styles_ref = styles.clone();
    let paints_ref = paints.clone();
    app.observe(move |_, batch| {
        let mut style_map = styles_ref.lock().unwrap();
        let mut paint_map = paints_ref.lock().unwrap();
        for item in &batch.items {
            match item {
                MountItem::ViewStyle { id, style } => {
                    style_map.insert(*id, (**style).clone());
                }
                MountItem::Canvas { id, drawing } => {
                    paint_map.insert(*id, extract_colors(&drawing.ops));
                }
                MountItem::Delete { id } => {
                    style_map.remove(id);
                    paint_map.remove(id);
                }
                _ => {}
            }
        }
    });
    app.set_viewport(Size {
        width: px(width),
        height: px(height),
    })?;
    Ok((app, styles, paints))
}

fn view_style_for(app: &Headless, styles: &StyleMap, selector: &str) -> Result<ViewStyle, String> {
    let id = app.screen().id(selector)?;
    styles
        .lock()
        .unwrap()
        .get(&id)
        .cloned()
        .ok_or_else(|| format!("missing ViewStyle for {selector} (id={id})"))
}

fn resolved_corners(style: &ViewStyle) -> (f32, f32, f32, f32) {
    let base = style.border_radius.0;
    (
        style.corner_radius.top_left.map_or(base, |p| p.0),
        style.corner_radius.top_right.map_or(base, |p| p.0),
        style.corner_radius.bottom_right.map_or(base, |p| p.0),
        style.corner_radius.bottom_left.map_or(base, |p| p.0),
    )
}

fn descendant_canvas_colors(
    app: &Headless,
    paints: &PaintMap,
    selector: &str,
) -> Result<Vec<Color>, String> {
    let root_id = app.screen().id(selector)?;
    let nodes = app.screen().layout_nodes();
    let map = paints.lock().unwrap();
    let mut colors = Vec::new();
    for node in &nodes {
        if node.kind != ViewKind::Canvas {
            continue;
        }
        let mut cursor = Some(node.id);
        let mut inside = false;
        while let Some(id) = cursor {
            if id == root_id {
                inside = true;
                break;
            }
            cursor = nodes
                .iter()
                .find(|candidate| candidate.id == id)
                .map(|candidate| candidate.parent)
                .filter(|&parent| parent != id && parent != 0);
        }
        if !inside {
            continue;
        }
        if let Some(found) = map.get(&node.id) {
            for color in found {
                if !colors.contains(color) {
                    colors.push(*color);
                }
            }
        }
    }
    Ok(colors)
}

fn transpile_component_tsx(
    relative_path: &str,
    body_marker: &str,
    export_decl: &str,
) -> Result<String, String> {
    let tsx_path = Path::new(env!("CARGO_MANIFEST_DIR")).join(relative_path);
    let script = format!(
        "const src = await Bun.file({:?}).text(); \
         const t = new Bun.Transpiler({{ loader: 'tsx', tsconfig: {{ compilerOptions: {{ jsx: 'react', jsxFactory: '__jsx', jsxFragmentFactory: '__frag' }} }} }}); \
         process.stdout.write(t.transformSync(src));",
        tsx_path.to_string_lossy()
    );
    let output = Command::new("bun")
        .arg("-e")
        .arg(&script)
        .output()
        .map_err(|e| format!("failed to invoke bun: {e}"))?;
    if !output.status.success() {
        return Err(format!(
            "bun transpile failed: {}",
            String::from_utf8_lossy(&output.stderr)
        ));
    }
    let transpiled = String::from_utf8(output.stdout).map_err(|e| e.to_string())?;
    let body = transpiled
        .find(body_marker)
        .map(|idx| &transpiled[idx..])
        .ok_or_else(|| format!("unexpected {relative_path} transpiled output:\n{transpiled}"))?;
    Ok(body.replace(
        &format!("export {export_decl}"),
        export_decl,
    ))
}

fn transpile_media_scope_tsx() -> Result<String, String> {
    let raw = transpile_component_tsx(
        "src/components/media-scope.tsx",
        "function wrapMediaScope",
        "function wrapMediaScope",
    )?;
    Ok(raw.replace("export function resetMediaScope", "function resetMediaScope"))
}

fn transpile_overlay_tsx() -> Result<String, String> {
    let media_scope = transpile_media_scope_tsx()?;
    let overlay = transpile_component_tsx(
        "src/components/overlay.tsx",
        "export function Overlay",
        "function Overlay",
    )?;
    Ok(format!("{media_scope}\n{overlay}"))
}

fn transpile_popover_tsx() -> Result<String, String> {
    transpile_component_tsx(
        "src/components/popover.tsx",
        "export function Popover",
        "function Popover",
    )
}

fn transpile_hover_card_tsx() -> Result<String, String> {
    transpile_component_tsx(
        "src/components/hover-card.tsx",
        "export function HoverCard",
        "function HoverCard",
    )
}

#[component]
fn RustOverlayDarkScrimScene() -> impl IntoElement {
    view().p(px(16.)).child(
        overlay()
            .align(Align::Center)
            .content(NodeContent::new(|| {
                v_stack().gap(2.0).child(
                    button("Rust gallery")
                        .variant(ButtonVariant::Secondary)
                        .size(ButtonSize::Sm),
                )
            }))
            .children(Some(NodeContent::new(|| {
                card()
                    .width(astryx_nsh::CodeBlockLength::Points(320.))
                    .children(Some(NodeContent::new(|| {
                        button("Rust under")
                            .variant(ButtonVariant::Secondary)
                            .size(ButtonSize::Sm)
                    })))
            }))),
    )
}

#[test]
fn issue_109_overlay_scrim_applies_media_theme_to_nested_buttons_and_isolates_children()
-> Result<(), String> {
    let overlay_js = transpile_overlay_tsx()?;
    let source = format!(
        r#"
import {{ computed, mount, signal, untracked, View, Text as NshText }} from 'nsh';
import {{
  Button, Card, MediaTheme, Overlay as NativeOverlay, Text, VStack
}} from 'astryx-nsh/native';
function __jsx(type, props, ...children) {{
  const next = Object.assign({{}}, props || {{}});
  if (children.length === 1) next.children = children[0];
  else if (children.length > 1) next.children = children;
  return type(next);
}}
{overlay_js}

mount(() => {{
  const clicks = signal(0);
  return View({{
    style: {{ width: 640, padding: 16, gap: 16 }},
    children: [
      Overlay({{
        align: 'center',
        isOpen: true,
        content: VStack({{
          gap: 2,
          hAlign: 'center',
          children: [
            Text({{ type: 'supporting', weight: 'bold', color: 'inherit', children: 'Design system foundations' }}),
            Button({{
              label: 'Open gallery',
              variant: 'secondary',
              size: 'sm',
              onClick: () => clicks.set(clicks() + 1),
            }}),
            Button({{
              label: 'Primary overlay',
              variant: 'primary',
              size: 'sm',
            }}),
          ],
        }}),
        children: Card({{
          width: 400,
          children: Button({{
            label: 'Underlying button',
            variant: 'secondary',
            size: 'sm',
          }}),
        }}),
      }}),
      Overlay({{
        align: 'center',
        scrim: 'light',
        isOpen: true,
        content: Button({{
          label: 'Light scrim button',
          variant: 'secondary',
          size: 'sm',
        }}),
        children: 'Photo',
      }}),
      NshText({{ get children() {{ return `OverlayClicks:${{clicks()}}`; }} }}),
    ],
  }});
}});
"#
    );

    // Light mode TSX: dark scrim forces dark-theme secondary/primary styling while preserving light children & bare string children.
    let (mut light_app, light_styles, _) = start_observed(&source, false, 720., 600.)?;
    light_app.wait_for("OverlayClicks:0")?;
    light_app.wait_for("Photo")?;
    light_app.wait(Duration::from_millis(60))?;

    let gallery_style = view_style_for(&light_app, &light_styles, "role:button[Open gallery]")?;
    let gallery_fg = light_app.screen().span_style("text:Open gallery")?.color.0;
    assert_eq!(
        gallery_style.background_color.0, 0xffffff1a,
        "Secondary Button inside dark Overlay scrim in light mode must use dark neutral bg rgba(255,255,255,0.1)"
    );
    assert_eq!(
        gallery_fg, 0xffffffff,
        "Secondary Button inside dark Overlay scrim in light mode must use white text"
    );

    let primary_style = view_style_for(&light_app, &light_styles, "role:button[Primary overlay]")?;
    let primary_fg = light_app
        .screen()
        .span_style("text:Primary overlay")?
        .color
        .0;
    assert_eq!(
        primary_style.background_color.0, 0xffffffff,
        "Primary Button inside dark Overlay scrim in light mode must use dark-surface accent bg"
    );
    assert_eq!(
        primary_fg, 0x111111ff,
        "Primary Button inside dark Overlay scrim in light mode must use dark-surface on-accent fg"
    );

    let under_style = view_style_for(&light_app, &light_styles, "role:button[Underlying button]")?;
    let under_fg = light_app
        .screen()
        .span_style("text:Underlying button")?
        .color
        .0;
    assert_eq!(
        under_style.background_color.0, 0x0000000f,
        "Overlay.children must NOT inherit dark scrim MediaThemeScope"
    );
    assert_eq!(
        under_fg, 0x000000ff,
        "Overlay.children button text must keep light-mode ambient foreground"
    );

    light_app.press("role:button[Open gallery]")?;
    light_app.wait_for("OverlayClicks:1")?;

    // Dark mode TSX: light scrim forces light-theme secondary styling.
    let (mut dark_app, dark_styles, _) = start_observed(&source, true, 720., 600.)?;
    dark_app.wait_for("OverlayClicks:0")?;
    dark_app.wait(Duration::from_millis(60))?;

    let light_scrim_style =
        view_style_for(&dark_app, &dark_styles, "role:button[Light scrim button]")?;
    let light_scrim_fg = dark_app
        .screen()
        .span_style("text:Light scrim button")?
        .color
        .0;
    assert_eq!(
        light_scrim_style.background_color.0, 0x0000000f,
        "Secondary Button inside light Overlay scrim in dark mode must use light neutral bg"
    );
    assert_eq!(
        light_scrim_fg, 0x111111ff,
        "Secondary Button inside light Overlay scrim in dark mode must use dark ink text"
    );

    // Rust native API: Overlay.content receives dark MediaThemeScope while Overlay.children stays light.
    let mut rust_cfg = EngineConfig::new(windowed_root::<RustOverlayDarkScrimScene>());
    rust_cfg.environment.os = Os::MacOs;
    rust_cfg.environment.idiom = Idiom::Desktop;
    rust_cfg.environment.color_scheme = ColorScheme::Light;
    rust_cfg.viewport = Size {
        width: px(600.),
        height: px(400.),
    };
    let mut rust_app = Headless::start(rust_cfg).map_err(|e| e.to_string())?;
    let rust_styles: StyleMap = Arc::new(Mutex::new(HashMap::new()));
    let rust_styles_ref = rust_styles.clone();
    rust_app.observe(move |_, batch| {
        let mut map = rust_styles_ref.lock().unwrap();
        for item in &batch.items {
            if let MountItem::ViewStyle { id, style } = item {
                map.insert(*id, (**style).clone());
            }
        }
    });
    rust_app.set_viewport(Size {
        width: px(600.),
        height: px(400.),
    })?;
    rust_app.wait_for("Rust gallery")?;
    rust_app.wait(Duration::from_millis(40))?;
    let rust_gallery = view_style_for(&rust_app, &rust_styles, "role:button[Rust gallery]")?;
    let rust_gallery_fg = rust_app.screen().span_style("text:Rust gallery")?.color.0;
    let rust_under = view_style_for(&rust_app, &rust_styles, "role:button[Rust under]")?;
    assert_eq!(rust_gallery.background_color.0, 0xffffff1a);
    assert_eq!(rust_gallery_fg, 0xffffffff);
    assert_eq!(rust_under.background_color.0, 0x0000000f);

    Ok(())
}

#[test]
fn issue_115_dialog_layout_no_double_padding_and_plain_dialog_keeps_padding() -> Result<(), String>
{
    let source = r#"
import { mount, View } from 'nsh';
import { Dialog, DialogHeader, Layout, LayoutContent, Text } from 'astryx-nsh/native';

mount(() => View({
  style: { width: 640, padding: 24, gap: 24 },
  children: [
    Dialog({
      isOpen: true,
      isInline: true,
      label: 'Layout dialog',
      onOpenChange: () => {},
      children: Layout({
        header: DialogHeader({ title: 'Modal Title', onOpenChange: () => {} }),
        content: LayoutContent({
          children: Text({ type: 'body', children: 'Dialog content goes here.' }),
        }),
      }),
    }),
    Dialog({
      isOpen: true,
      isInline: true,
      label: 'Plain dialog',
      onOpenChange: () => {},
      children: [
        DialogHeader({ title: 'Plain Title', onOpenChange: () => {} }),
        Text({ type: 'body', children: 'Plain content goes here.' }),
      ],
    }),
  ],
}));
"#;

    let (mut app, _, _) = start_observed(source, false, 720., 600.)?;
    app.wait_for("Plain content goes here.")?;
    app.wait(Duration::from_millis(60))?;

    let layout_dialog = app
        .screen()
        .layout("role:group[Layout dialog]")?
        .expect("Layout dialog bounds")
        .bounds;
    let modal_title = app
        .screen()
        .layout("text:Modal Title")?
        .expect("Modal Title bounds")
        .bounds;
    let modal_body = app
        .screen()
        .layout("text:Dialog content goes here.")?
        .expect("Dialog body bounds")
        .bounds;

    assert!(
        (layout_dialog.size.width.0 - 400.0).abs() <= 1.0,
        "Dialog width should be 400pt, got {:?}",
        layout_dialog
    );
    let expected_x = layout_dialog.origin.x.0 + 1.0 + 16.0;
    assert!(
        (modal_title.origin.x.0 - expected_x).abs() <= 1.5,
        "DialogHeader title should sit at x=dialog+1+16 ({expected_x}), got {modal_title:?}"
    );
    assert!(
        (modal_body.origin.x.0 - modal_title.origin.x.0).abs() <= 1.0,
        "LayoutContent text must be flush-left aligned with DialogHeader title: title={modal_title:?}, body={modal_body:?}"
    );
    assert!(
        layout_dialog.size.height.0 <= 112.0,
        "Dialog with Layout must not stack outer 16px padding on top of LayoutContent padding (108pt single-padded vs 140pt double-padded), got height={}",
        layout_dialog.size.height.0
    );

    let plain_dialog = app
        .screen()
        .layout("role:group[Plain dialog]")?
        .expect("Plain dialog bounds")
        .bounds;
    let plain_title = app
        .screen()
        .layout("text:Plain Title")?
        .expect("Plain Title bounds")
        .bounds;
    let plain_body = app
        .screen()
        .layout("text:Plain content goes here.")?
        .expect("Plain body bounds")
        .bounds;
    let plain_expected_x = plain_dialog.origin.x.0 + 1.0 + 16.0;
    assert!(
        (plain_title.origin.x.0 - plain_expected_x).abs() <= 1.5
            && (plain_body.origin.x.0 - plain_expected_x).abs() <= 1.5,
        "Plain Dialog without Layout must keep 16px inline padding: dialog={plain_dialog:?}, title={plain_title:?}, body={plain_body:?}"
    );
    assert!(
        (plain_title.origin.y.0 - (plain_dialog.origin.y.0 + 1.0 + 16.0)).abs() <= 2.0,
        "Plain Dialog without Layout must keep 16px top padding: dialog={plain_dialog:?}, title={plain_title:?}"
    );

    Ok(())
}

#[test]
fn issue_115_toast_geometry_and_dismiss_button_parity() -> Result<(), String> {
    let source = r#"
import { mount, signal, View, Text as NshText } from 'nsh';
import { Button, Toast } from 'astryx-nsh/native';

mount(() => {
  const dismissed = signal('none');
  return View({
    style: { width: 640, padding: 24, gap: 12 },
    children: [
      Toast({
        testID: 'toast-root',
        type: 'info',
        body: 'Document saved successfully',
        endContent: Button({ label: 'Show toast', variant: 'ghost', size: 'sm' }),
        isAutoHide: false,
        autoHideDuration: 5000,
        isExiting: false,
        onDismiss: (reason) => dismissed.set(String(reason)),
      }),
      NshText({ get children() { return `ToastDismissed:${dismissed()}`; } }),
    ],
  });
});
"#;

    let (mut app, styles, _) = start_observed(source, false, 800., 400.)?;
    app.wait_for("ToastDismissed:none")?;
    app.wait(Duration::from_millis(40))?;

    let toast = app
        .screen()
        .layout("id:toast-root")?
        .expect("toast-root layout")
        .bounds;
    let toast_style = view_style_for(&app, &styles, "id:toast-root")?;
    let body = app
        .screen()
        .layout("text:Document saved successfully")?
        .expect("toast body")
        .bounds;
    let action = app
        .screen()
        .layout("role:button[Show toast]")?
        .expect("Show toast button")
        .bounds;
    let dismiss = app
        .screen()
        .layout("role:button[Dismiss notification]")?
        .expect("Dismiss notification button")
        .bounds;
    let dismiss_style = view_style_for(&app, &styles, "role:button[Dismiss notification]")?;

    assert!(
        (toast.size.width.0 - 400.0).abs() <= 1.0 && (toast.size.height.0 - 52.0).abs() <= 1.5,
        "Toast should render at 400x52, got {:?}",
        toast
    );
    assert_eq!(
        resolved_corners(&toast_style),
        (12.0, 12.0, 12.0, 12.0),
        "Toast border-radius should be 12px"
    );
    assert!(
        (body.origin.x.0 - (toast.origin.x.0 + 16.0)).abs() <= 1.5,
        "Toast should have 16px inline padding: toast={toast:?}, body={body:?}"
    );
    assert!(
        (dismiss.size.width.0 - 28.0).abs() <= 1.0 && (dismiss.size.height.0 - 28.0).abs() <= 1.0,
        "Toast dismiss button should be 28x28, got {:?}",
        dismiss
    );
    assert_eq!(
        resolved_corners(&dismiss_style),
        (10.0, 10.0, 10.0, 10.0),
        "Toast dismiss button should have 10px radius"
    );
    let gap = dismiss.origin.x.0 - (action.origin.x.0 + action.size.width.0);
    assert!(
        (gap - 8.0).abs() <= 1.5,
        "Toast horizontal gap between endContent and dismiss button should be 8px (--spacing-2), got {gap}"
    );

    app.press("role:button[Dismiss notification]")?;
    app.wait_for("ToastDismissed:manual")?;
    Ok(())
}

#[test]
fn issue_115_banner_description_line_height_and_infotip_secondary_color() -> Result<(), String> {
    let source = r#"
import { mount, View } from 'nsh';
import { Banner, HStack, InfoTip, Stack, Text } from 'astryx-nsh/native';

mount(() => View({
  style: { width: 840, padding: 24, gap: 16 },
  children: [
    Stack({
      testID: 'banner-stack',
      direction: 'vertical',
      gap: 3,
      maxWidth: 800,
      children: [
        Banner({ status: 'info', title: 'A new software update is available.' }),
        Banner({ status: 'success', title: 'Your changes have been saved.' }),
        Banner({
          testID: 'warning-banner',
          status: 'warning',
          title: 'Your trial expires in 3 days.',
          description: 'Upgrade to keep access to all features.',
        }),
        Banner({
          status: 'error',
          title: 'Payment failed.',
          description: 'Update your billing information to continue.',
        }),
      ],
    }),
    HStack({
      gap: 1,
      align: 'center',
      children: [
        Text({ type: 'label', color: 'secondary', children: 'Rolling average' }),
        View({
          testID: 'infotip-host',
          children: [
            InfoTip({
              content: '30-day rolling average, recomputed nightly.',
              label: 'About this metric',
            }),
          ],
        }),
      ],
    }),
  ],
}));
"#;

    for (dark, expected_icon) in [
        (false, Color::rgba(0x6a, 0x6a, 0x6a, 0xff)),
        (true, Color::rgba(0x9e, 0x9e, 0x9e, 0xff)),
    ] {
        let mode = if dark { "dark" } else { "light" };
        let (mut app, _, paints) = start_observed(source, dark, 900., 600.)?;
        app.wait_for("Rolling average")?;
        app.wait(Duration::from_millis(60))?;

        let warning = app
            .screen()
            .layout("id:warning-banner")?
            .expect("warning-banner layout")
            .bounds;
        let stack = app
            .screen()
            .layout("id:banner-stack")?
            .expect("banner-stack layout")
            .bounds;
        assert!(
            (warning.size.height.0 - 64.0).abs() <= 1.5,
            "[{mode}] 2-line Banner should be 64pt tall with 20px description line-height, got {:?}",
            warning
        );
        assert!(
            (stack.size.height.0 - 252.0).abs() <= 2.5,
            "[{mode}] 4-Banner stack should be 252pt tall, got {:?}",
            stack
        );

        let icon_colors = descendant_canvas_colors(&app, &paints, "id:infotip-host")?;
        assert_eq!(
            icon_colors,
            vec![expected_icon],
            "[{mode}] InfoTip icon should use muted secondary color #{:08x}, got {:?}",
            expected_icon.0,
            icon_colors
        );

        app.press("role:button[About this metric]")?;
        app.wait_for("30-day rolling average, recomputed nightly.")?;
    }

    Ok(())
}

#[test]
fn issue_123_button_group_toggle_button_group_pressed_bg_and_toolbar_padding() -> Result<(), String>
{
    let source = r#"
import { mount, signal, View } from 'nsh';
import {
  Button, ButtonGroup, Heading, Icon, IconButton, ToggleButton, ToggleButtonGroup, Toolbar
} from 'astryx-nsh/native';

mount(() => {
  const viewMode = signal('grid');
  return View({
    style: { width: 720, padding: 16, gap: 16 },
    children: [
      ButtonGroup({
        label: 'Clipboard actions',
        children: [
          Button({ label: 'Copy', variant: 'secondary' }),
          Button({ label: 'Cut', variant: 'secondary' }),
          Button({ label: 'Paste', variant: 'secondary' }),
        ],
      }),
      ButtonGroup({
        label: 'Save options',
        children: [
          Button({ label: 'Save', variant: 'primary' }),
          IconButton({
            label: 'More save',
            variant: 'primary',
            icon: Icon({ icon: 'chevronDown', color: 'inherit' }),
          }),
        ],
      }),
      ButtonGroup({
        label: 'Vertical actions',
        orientation: 'vertical',
        children: [
          Button({ label: 'TopBtn', variant: 'secondary' }),
          Button({ label: 'BottomBtn', variant: 'secondary' }),
        ],
      }),
      ToggleButtonGroup({
        label: 'View mode',
        get value() { return viewMode(); },
        onChange: (next) => viewMode.set(next),
        children: [
          ToggleButton({ value: 'list', label: 'List' }),
          ToggleButton({ value: 'grid', label: 'Grid' }),
          ToggleButton({ value: 'board', label: 'Board' }),
        ],
      }),
      ToggleButton({ label: 'Bookmark', isPressed: true }),
      ToggleButton({ label: 'Favorite', isPressed: false }),
      Toolbar({
        testID: 'doc-toolbar',
        label: 'Document toolbar',
        dividers: ['bottom'],
        startContent: Button({ label: 'Back', variant: 'ghost' }),
        centerContent: Heading({ level: 4, children: 'Title' }),
        endContent: Button({ label: 'Apply', variant: 'primary' }),
      }),
    ],
  });
});
"#;

    for dark in [false, true] {
        let mode = if dark { "dark" } else { "light" };
        let (mut app, styles, _) = start_observed(source, dark, 760., 720.)?;
        app.wait_for("Apply")?;
        app.wait(Duration::from_millis(60))?;

        // Secondary ButtonGroup: 10px outer corners + 1px divider between adjacent buttons.
        let copy = view_style_for(&app, &styles, "role:button[Copy]")?;
        let cut = view_style_for(&app, &styles, "role:button[Cut]")?;
        let paste = view_style_for(&app, &styles, "role:button[Paste]")?;
        let expected_sec_div = if dark { 0xffffff1a } else { 0x00000014 };

        assert_eq!(
            resolved_corners(&copy),
            (10.0, 0.0, 0.0, 10.0),
            "[{mode}] First ButtonGroup item should have 10px start corners"
        );
        assert_eq!(
            copy.borders.widths.left.0, 0.0,
            "[{mode}] First ButtonGroup item must not draw a leading divider"
        );
        assert_eq!(
            resolved_corners(&cut),
            (0.0, 0.0, 0.0, 0.0),
            "[{mode}] Middle ButtonGroup item should have square corners"
        );
        assert_eq!(
            cut.borders.widths.left.0, 1.0,
            "[{mode}] Middle ButtonGroup item should have 1px start divider"
        );
        assert_eq!(
            cut.borders.colors[3].0, expected_sec_div,
            "[{mode}] Secondary ButtonGroup divider color mismatch: got #{:08x}, expected #{expected_sec_div:08x}",
            cut.borders.colors[3].0
        );
        assert_eq!(
            resolved_corners(&paste),
            (0.0, 10.0, 10.0, 0.0),
            "[{mode}] Last ButtonGroup item should have 10px end corners"
        );
        assert_eq!(
            paste.borders.widths.left.0, 1.0,
            "[{mode}] Last ButtonGroup item should have 1px start divider"
        );

        // Primary ButtonGroup divider color: #ffffff light / #111111 dark.
        let save = view_style_for(&app, &styles, "role:button[Save]")?;
        let more_save = view_style_for(&app, &styles, "role:button[More save]")?;
        let expected_pri_div = if dark { 0x111111ff } else { 0xffffffff };
        assert_eq!(save.borders.widths.left.0, 0.0);
        assert_eq!(more_save.borders.widths.left.0, 1.0);
        assert_eq!(
            more_save.borders.colors[3].0, expected_pri_div,
            "[{mode}] Primary ButtonGroup divider color mismatch: got #{:08x}, expected #{expected_pri_div:08x}",
            more_save.borders.colors[3].0
        );

        // Vertical ButtonGroup: 10px top/bottom outer corners + 1px top divider on second item.
        let top_btn = view_style_for(&app, &styles, "role:button[TopBtn]")?;
        let bot_btn = view_style_for(&app, &styles, "role:button[BottomBtn]")?;
        assert_eq!(
            resolved_corners(&top_btn),
            (10.0, 10.0, 0.0, 0.0),
            "[{mode}] Vertical first ButtonGroup item should have 10px top corners"
        );
        assert_eq!(top_btn.borders.widths.top.0, 0.0);
        assert_eq!(
            resolved_corners(&bot_btn),
            (0.0, 0.0, 10.0, 10.0),
            "[{mode}] Vertical last ButtonGroup item should have 10px bottom corners"
        );
        assert_eq!(bot_btn.borders.widths.top.0, 1.0);

        // ToggleButtonGroup: 4px gap between adjacent toggle buttons.
        let list_b = app.screen().layout("role:button[List]")?.unwrap().bounds;
        let grid_b = app.screen().layout("role:button[Grid]")?.unwrap().bounds;
        let board_b = app.screen().layout("role:button[Board]")?.unwrap().bounds;
        let gap1 = grid_b.origin.x.0 - (list_b.origin.x.0 + list_b.size.width.0);
        let gap2 = board_b.origin.x.0 - (grid_b.origin.x.0 + grid_b.size.width.0);
        assert!(
            (gap1 - 4.0).abs() <= 0.5 && (gap2 - 4.0).abs() <= 0.5,
            "[{mode}] ToggleButtonGroup gap should be 4px, got gap1={gap1}, gap2={gap2}"
        );

        // ToggleButton pressed background: rgba(0, 0, 0, 0.1) light / rgba(255, 255, 255, 0.1) dark.
        let bookmark = view_style_for(&app, &styles, "role:button[Bookmark]")?;
        let favorite = view_style_for(&app, &styles, "role:button[Favorite]")?;
        let expected_pressed_bg = if dark { 0xffffff1a } else { 0x0000001a };
        assert_eq!(
            bookmark.background_color.0, expected_pressed_bg,
            "[{mode}] Pressed ToggleButton bg should be #{expected_pressed_bg:08x}, got #{:08x}",
            bookmark.background_color.0
        );
        assert!(
            favorite.background_color.is_transparent(),
            "[{mode}] Unpressed ToggleButton should have transparent bg, got #{:08x}",
            favorite.background_color.0
        );

        // Toolbar: 8px block padding, 16px inline padding (inherits Section default).
        let tb = app.screen().layout("id:doc-toolbar")?.unwrap().bounds;
        let back = app.screen().layout("role:button[Back]")?.unwrap().bounds;
        let apply = app.screen().layout("role:button[Apply]")?.unwrap().bounds;
        let pad_start = back.origin.x.0 - tb.origin.x.0;
        let pad_end = (tb.origin.x.0 + tb.size.width.0) - (apply.origin.x.0 + apply.size.width.0);
        let pad_top = back.origin.y.0 - tb.origin.y.0;
        let pad_bottom =
            (tb.origin.y.0 + tb.size.height.0 - 1.0) - (back.origin.y.0 + back.size.height.0);
        assert!(
            (pad_start - 16.0).abs() <= 1.5 && (pad_end - 16.0).abs() <= 1.5,
            "[{mode}] Toolbar inline padding should be 16px, got start={pad_start}, end={pad_end}"
        );
        assert!(
            (pad_top - 8.0).abs() <= 1.5 && (pad_bottom - 8.0).abs() <= 1.5,
            "[{mode}] Toolbar block padding should be 8px, got top={pad_top}, bottom={pad_bottom}"
        );
    }

    Ok(())
}

#[test]
fn stage1_b1_overlay_dark_scrim_resets_media_theme_in_nested_portals() -> Result<(), String> {
    let overlay_js = transpile_overlay_tsx()?;
    let popover_js = transpile_popover_tsx()?;
    let source = format!(
        r#"
import {{ computed, mount, untracked, View }} from 'nsh';
import {{
  BottomSheet, Button, Dialog, Drawer, MediaTheme,
  Overlay as NativeOverlay, Popover as NativePopover, Text
}} from 'astryx-nsh/native';
function __jsx(type, props, ...children) {{
  const next = Object.assign({{}}, props || {{}});
  if (children.length === 1) next.children = children[0];
  else if (children.length > 1) next.children = children;
  return type(next);
}}
{overlay_js}
{popover_js}

mount(() => View({{
  style: {{ width: 640, padding: 16, gap: 16 }},
  children: [
    Overlay({{
      scrim: 'dark',
      isOpen: true,
      content: View({{
        children: [
          Dialog({{
            isOpen: true,
            label: 'DlgInOv',
            onOpenChange: () => {{}},
            children: [
              Text({{ children: 'DlgText' }}),
              Button({{ label: 'DlgBtn', variant: 'secondary', size: 'sm' }}),
            ],
          }}),
          Popover({{
            isOpen: true,
            label: 'PopInOv',
            trigger: Button({{ label: 'PopTrig', variant: 'secondary', size: 'sm' }}),
            children: [
              Text({{ children: 'PopText' }}),
              Button({{ label: 'PopBtn', variant: 'secondary', size: 'sm' }}),
            ],
          }}),
          Popover({{
            isOpen: true,
            label: 'CanonPopInOv',
            content: View({{
              children: [
                Text({{ children: 'CanonText' }}),
                Button({{ label: 'CanonBtn', variant: 'secondary', size: 'sm' }}),
              ],
            }}),
            children: Button({{ label: 'CanonTrig', variant: 'secondary', size: 'sm' }}),
          }}),
          Drawer({{
            isOpen: true,
            label: 'DrwInOv',
            onOpenChange: () => {{}},
            children: [
              Text({{ children: 'DrwText' }}),
              Button({{ label: 'DrwBtn', variant: 'secondary', size: 'sm' }}),
            ],
          }}),
          BottomSheet({{
            isOpen: true,
            label: 'SheetInOv',
            onOpenChange: () => {{}},
            children: [
              Text({{ children: 'SheetText' }}),
              Button({{ label: 'SheetBtn', variant: 'secondary', size: 'sm' }}),
            ],
          }}),
        ],
      }}),
      children: View({{ style: {{ width: 440, height: 180 }} }}),
    }}),
  ],
}}));
"#
    );

    let (mut app, styles, _) = start_observed(&source, false, 640., 600.)?;
    app.wait_for("SheetText")?;
    app.wait(Duration::from_millis(60))?;

    for (name, txt, btn) in [
        ("Dialog", "text:DlgText", "role:button[DlgBtn]"),
        ("Popover (legacy)", "text:PopText", "role:button[PopBtn]"),
        (
            "Popover (canonical)",
            "text:CanonText",
            "role:button[CanonBtn]",
        ),
        ("Drawer", "text:DrwText", "role:button[DrwBtn]"),
        ("BottomSheet", "text:SheetText", "role:button[SheetBtn]"),
    ] {
        let tfg = app.screen().span_style(txt)?.color.0;
        let btn_bg = view_style_for(&app, &styles, btn)?.background_color.0;
        assert_eq!(
            tfg, 0x000000ff,
            "{name} inside dark Overlay must reset MediaThemeScope for text, got #{tfg:08x}"
        );
        assert_eq!(
            btn_bg, 0x0000000f,
            "{name} inside dark Overlay must reset MediaThemeScope for secondary Button, got #{btn_bg:08x}"
        );
    }

    // Popover triggers sit directly on the dark Overlay scrim and must preserve dark MediaThemeScope.
    for (name, trig_btn, trig_txt) in [
        ("Legacy Popover trigger", "role:button[PopTrig]", "text:PopTrig"),
        (
            "Canonical Popover trigger",
            "role:button[CanonTrig]",
            "text:CanonTrig",
        ),
    ] {
        let trig_bg = view_style_for(&app, &styles, trig_btn)?.background_color.0;
        let trig_fg = app.screen().span_style(trig_txt)?.color.0;
        assert_eq!(
            trig_bg, 0xffffff1a,
            "{name} on dark Overlay scrim must preserve dark secondary bg, got #{trig_bg:08x}"
        );
        assert_eq!(
            trig_fg, 0xffffffff,
            "{name} on dark Overlay scrim must preserve white text, got #{trig_fg:08x}"
        );
    }

    Ok(())
}

#[test]
fn stage1_b2_fullscreen_dialog_with_layout_preserves_safe_area_insets() -> Result<(), String> {
    let source = r#"
import { mount } from 'nsh';
import { Dialog, DialogHeader, Layout, LayoutContent, LayoutFooter, Text } from 'astryx-nsh/native';

mount(() => Dialog({
  isOpen: true,
  variant: 'fullscreen',
  label: 'FS Dialog',
  onOpenChange: () => {},
  children: Layout({
    header: DialogHeader({ title: 'Safe Title', onOpenChange: () => {} }),
    content: LayoutContent({
      children: Text({ children: 'Safe Body' }),
    }),
    footer: LayoutFooter({
      children: Text({ children: 'Safe Footer' }),
    }),
  }),
}));
"#;

    let insets = Edges {
        top: px(59.),
        bottom: px(34.),
        left: px(20.),
        right: px(20.),
    };
    let (mut app, _, _) = start_observed_with_insets(source, false, 390., 844., insets)?;
    app.wait_for("Safe Footer")?;
    app.wait(Duration::from_millis(80))?;

    let title = app.screen().layout("text:Safe Title")?.unwrap().bounds;
    let footer = app.screen().layout("text:Safe Footer")?.unwrap().bounds;
    assert!(
        title.origin.y.0 >= 59.0 && title.origin.x.0 >= 20.0,
        "Fullscreen Dialog + Layout must preserve top/left safe-area insets (59, 20), got {title:?}"
    );
    assert!(
        footer.origin.y.0 + footer.size.height.0 <= 844.0 - 34.0 + 1.0,
        "Fullscreen Dialog + Layout must preserve bottom safe-area inset (34), got {footer:?}"
    );
    Ok(())
}

#[test]
fn stage1_b3_toast_dismiss_hover_contrasts_on_inverted_surface() -> Result<(), String> {
    let source = r#"
import { mount, View } from 'nsh';
import { Toast } from 'astryx-nsh/native';

mount(() => View({
  style: { width: 500, padding: 16, gap: 12 },
  children: [
    Toast({
      testID: 'toast-info',
      type: 'info',
      body: 'Document saved',
      isAutoHide: false,
      autoHideDuration: 5000,
      isExiting: false,
      onDismiss: () => {},
    }),
  ],
}));
"#;

    for dark in [false, true] {
        let mode = if dark { "dark" } else { "light" };
        let (mut app, styles, _) = start_observed(source, dark, 520., 200.)?;
        app.wait_for("Document saved")?;
        app.wait(Duration::from_millis(60))?;

        let toast_bg = view_style_for(&app, &styles, "id:toast-info")?
            .background_color
            .0;
        let dismiss_sel = "id:toast-info >> role:button[Dismiss notification]";
        app.hover(dismiss_sel)?;
        app.wait(Duration::from_millis(40))?;
        let hover_bg = view_style_for(&app, &styles, dismiss_sel)?
            .background_color
            .0;
        assert_ne!(
            hover_bg >> 8,
            toast_bg >> 8,
            "[{mode}] Toast Ghost dismiss hover #{hover_bg:08x} must contrast with Toast bg #{toast_bg:08x}"
        );
        assert!(
            (hover_bg & 0xff) > 0,
            "[{mode}] Toast Ghost dismiss hover must have non-zero alpha, got #{hover_bg:08x}"
        );
    }

    Ok(())
}

#[test]
fn stage1_b4_overlay_tsx_wraps_function_content_and_preserves_state_on_scrim_switch()
-> Result<(), String> {
    // Part A: Exact nsh-bundler getter lowering of src/components/overlay.tsx preserves Banner state
    // when scrim switches dark -> light and reactively updates MediaThemeScope in place.
    let reactive_source = r#"
import { computed, mount, signal, untracked, View, Text as NshText } from 'nsh';
import { Banner, Button, MediaTheme, Overlay as NativeOverlay } from 'astryx-nsh/native';

function wrapMediaScope(value, mode) {
  if (value == null) return value;
  if (typeof value === "function") {
    const renderFn = value;
    return () => {
      const rendered = renderFn();
      return untracked(() => wrapMediaScope(rendered, mode));
    };
  }
  if (typeof value !== "object") return value;
  if (Array.isArray(value)) return value.map((item) => wrapMediaScope(item, mode));
  return MediaTheme({ get mode() { return mode(); }, children: value });
}
function Overlay(props) {
  const mediaMode = () => {
    const scrim = props.scrim ?? "dark";
    if (scrim === false) return "off";
    return scrim === "light" ? "light" : "dark";
  };
  const content = computed(() => {
    const value = props.content;
    return untracked(() => wrapMediaScope(value, mediaMode));
  });
  const merged = {};
  for (const k of Object.keys(props)) {
    Object.defineProperty(merged, k, Object.getOwnPropertyDescriptor(props, k));
  }
  Object.defineProperty(merged, "content", { enumerable: true, get: () => content() });
  return NativeOverlay(merged);
}

mount(() => {
  const scrim = signal('dark');
  const cycle = () => {
    const cur = scrim();
    scrim.set(cur === 'dark' ? 'light' : cur === 'light' ? false : 'dark');
  };
  return View({
    style: { width: 520, padding: 16, gap: 12 },
    children: [
      Button({ label: 'SwitchScrim', onClick: cycle }),
      Overlay({
        get scrim() { return scrim(); },
        isOpen: true,
        get content() {
          return View({
            gap: 8,
            children: [
              Banner({
                status: 'info',
                title: 'Note',
                expandLabel: 'ExpandNote',
                children: 'ExpandedSecretBody',
              }),
              Button({ label: 'ReactiveBtn', variant: 'secondary', size: 'sm' }),
            ],
          });
        },
        children: View({ style: { width: 360, height: 180 } }),
      }),
      NshText({ get children() { return `Scrim:${String(scrim())}`; } }),
    ],
  });
});
"#;

    let (mut app, styles, _) = start_observed(reactive_source, false, 560., 500.)?;
    app.wait_for("Scrim:dark")?;
    app.wait(Duration::from_millis(60))?;

    let before_bg = view_style_for(&app, &styles, "role:button[ReactiveBtn]")?
        .background_color
        .0;
    assert_eq!(
        before_bg, 0xffffff1a,
        "Before scrim switch, secondary Button must use dark scrim bg, got #{before_bg:08x}"
    );

    app.press("role:button[ExpandNote]")?;
    app.wait_for("ExpandedSecretBody")?;
    app.press("role:button[SwitchScrim]")?;
    app.wait_for("Scrim:light")?;
    app.wait(Duration::from_millis(60))?;

    assert!(
        app.screen().shows("ExpandedSecretBody"),
        "Switching Overlay scrim dark -> light must NOT remount content or lose Banner expanded state"
    );
    let after_light_bg = view_style_for(&app, &styles, "role:button[ReactiveBtn]")?
        .background_color
        .0;
    assert_eq!(
        after_light_bg, 0x0000000f,
        "After scrim switch to light, secondary Button must reactively update to light bg, got #{after_light_bg:08x}"
    );

    // Stage 3 N1: switching light -> false -> dark must also preserve Banner state without remount.
    app.press("role:button[SwitchScrim]")?;
    app.wait_for("Scrim:false")?;
    app.wait(Duration::from_millis(60))?;
    assert!(
        app.screen().shows("ExpandedSecretBody"),
        "Switching Overlay scrim light -> false must NOT remount content or lose Banner expanded state"
    );
    let after_false_bg = view_style_for(&app, &styles, "role:button[ReactiveBtn]")?
        .background_color
        .0;
    assert_eq!(
        after_false_bg, 0x0000000f,
        "With scrim=false in light mode, secondary Button must use light bg, got #{after_false_bg:08x}"
    );

    app.press("role:button[SwitchScrim]")?;
    app.wait_for("Scrim:dark")?;
    app.wait(Duration::from_millis(60))?;
    assert!(
        app.screen().shows("ExpandedSecretBody"),
        "Switching Overlay scrim false -> dark must NOT remount content or lose Banner expanded state"
    );
    let after_dark_bg = view_style_for(&app, &styles, "role:button[ReactiveBtn]")?
        .background_color
        .0;
    assert_eq!(
        after_dark_bg, 0xffffff1a,
        "After scrim switch false -> dark, secondary Button must restore dark scrim bg, got #{after_dark_bg:08x}"
    );

    // Part B: Direct transpilation of src/components/overlay.tsx wraps function-valued content
    // and preserves signal tracking inside the render function.
    let overlay_js = transpile_overlay_tsx()?;
    let fn_source = format!(
        r#"
import {{ computed, mount, signal, untracked, View }} from 'nsh';
import {{ Button, MediaTheme, Overlay as NativeOverlay }} from 'astryx-nsh/native';
function __jsx(type, props, ...children) {{
  const next = Object.assign({{}}, props || {{}});
  if (children.length === 1) next.children = children[0];
  else if (children.length > 1) next.children = children;
  return type(next);
}}
{overlay_js}

mount(() => {{
  const alt = signal(false);
  return View({{
    style: {{ width: 400, padding: 16, gap: 8 }},
    children: [
      Button({{ label: 'FlipFn', onClick: () => alt.set(true) }}),
      Overlay({{
        scrim: 'dark',
        isOpen: true,
        content: () => Button({{ label: alt() ? 'FnOverlayAlt' : 'FnOverlayBtn', variant: 'secondary', size: 'sm' }}),
        children: View({{ style: {{ width: 300, height: 80 }} }}),
      }}),
    ],
  }});
}});
"#
    );
    let (mut fn_app, fn_styles, _) = start_observed(&fn_source, false, 440., 240.)?;
    fn_app.wait_for("FnOverlayBtn")?;
    fn_app.wait(Duration::from_millis(60))?;

    let fn_bg = view_style_for(&fn_app, &fn_styles, "role:button[FnOverlayBtn]")?
        .background_color
        .0;
    let fn_fg = fn_app.screen().span_style("text:FnOverlayBtn")?.color.0;
    assert_eq!(
        fn_bg, 0xffffff1a,
        "Function-valued Overlay.content must get dark scrim secondary bg, got #{fn_bg:08x}"
    );
    assert_eq!(
        fn_fg, 0xffffffff,
        "Function-valued Overlay.content must get dark scrim white text, got #{fn_fg:08x}"
    );

    fn_app.press("role:button[FlipFn]")?;
    fn_app.wait_for("FnOverlayAlt")?;
    fn_app.wait(Duration::from_millis(60))?;
    let alt_bg = view_style_for(&fn_app, &fn_styles, "role:button[FnOverlayAlt]")?
        .background_color
        .0;
    assert_eq!(
        alt_bg, 0xffffff1a,
        "Reactive update inside function-valued Overlay.content must keep dark scrim bg, got #{alt_bg:08x}"
    );
    Ok(())
}

#[test]
fn stage4_portal_media_reset_dropdown_selector_hovercard_and_raw_string_popover()
-> Result<(), String> {
    let overlay_js = transpile_overlay_tsx()?;
    let popover_js = transpile_popover_tsx()?;
    let hover_card_js = transpile_hover_card_tsx()?;
    let source = format!(
        r#"
import {{ computed, mount, untracked, View }} from 'nsh';
import {{
  Button, DropdownMenu, DropdownMenuItem, HoverCard as NativeHoverCard,
  MediaTheme, Overlay as NativeOverlay, Popover as NativePopover,
  Selector, Text
}} from 'astryx-nsh/native';
function __jsx(type, props, ...children) {{
  const next = Object.assign({{}}, props || {{}});
  if (children.length === 1) next.children = children[0];
  else if (children.length > 1) next.children = children;
  return type(next);
}}
{overlay_js}
{popover_js}
{hover_card_js}

mount(() => View({{
  style: {{ width: 700, padding: 16, gap: 16 }},
  children: [
    Overlay({{
      scrim: 'dark',
      isOpen: true,
      content: View({{
        gap: 12,
        children: [
          DropdownMenu({{
            isMenuOpen: true,
            button: {{ label: 'MenuTrig', variant: 'secondary', size: 'sm' }},
            header: Text({{ children: 'MenuHeaderText' }}),
            footer: Button({{ label: 'MenuFooterBtn', variant: 'secondary', size: 'sm' }}),
            children: [
              DropdownMenuItem({{ label: 'MenuItemA' }}),
            ],
          }}),
          Popover({{
            isOpen: true,
            label: 'RawStringPop',
            content: 'RawCanonString',
            children: Button({{ label: 'RawPopTrig', variant: 'secondary', size: 'sm' }}),
          }}),
          HoverCard({{
            isOpen: true,
            label: 'HoverInOv',
            content: View({{
              children: [
                Text({{ children: 'HoverText' }}),
                Button({{ label: 'HoverBtn', variant: 'secondary', size: 'sm' }}),
              ],
            }}),
            children: Button({{ label: 'HoverTrig', variant: 'secondary', size: 'sm' }}),
          }}),
          Selector({{
            label: 'PickItem',
            variant: 'secondary',
            isDefaultOpen: true,
            options: [],
            emptyText: Text({{ children: 'SelEmptyText' }}),
          }}),
        ],
      }}),
      children: View({{ style: {{ width: 480, height: 260 }} }}),
    }}),
  ],
}}));
"#
    );

    let (mut app, styles, _) = start_observed(&source, false, 720., 680.)?;
    app.wait_for("MenuHeaderText")?;
    app.wait_for("RawCanonString")?;
    app.wait_for("HoverText")?;
    app.wait_for("SelEmptyText")?;
    app.wait(Duration::from_millis(80))?;

    // DropdownMenu (native) header, footer, item reset to light; trigger keeps dark scrim.
    let menu_hdr_fg = app.screen().span_style("text:MenuHeaderText")?.color.0;
    let menu_item_fg = app.screen().span_style("text:MenuItemA")?.color.0;
    let menu_ftr_bg = view_style_for(&app, &styles, "role:button[MenuFooterBtn]")?
        .background_color
        .0;
    let menu_trig_bg = view_style_for(&app, &styles, "role:button[MenuTrig]")?
        .background_color
        .0;
    let menu_trig_fg = app.screen().span_style("text:MenuTrig")?.color.0;
    assert_eq!(menu_hdr_fg, 0x000000ff, "DropdownMenu header must reset to black, got #{menu_hdr_fg:08x}");
    assert_eq!(menu_item_fg, 0x000000ff, "DropdownMenu item must reset to black, got #{menu_item_fg:08x}");
    assert_eq!(menu_ftr_bg, 0x0000000f, "DropdownMenu footer Button must reset to light secondary, got #{menu_ftr_bg:08x}");
    assert_eq!(menu_trig_bg, 0xffffff1a, "DropdownMenu trigger on dark scrim must preserve dark secondary bg, got #{menu_trig_bg:08x}");
    assert_eq!(menu_trig_fg, 0xffffffff, "DropdownMenu trigger on dark scrim must preserve white text, got #{menu_trig_fg:08x}");

    // Popover raw string content uses light portal foreground and borderless low-elevation surface.
    let raw_pop_fg = app.screen().span_style("text:RawCanonString")?.color.0;
    let raw_pop_style = view_style_for(&app, &styles, "role:dialog[RawStringPop]")?;
    assert_eq!(raw_pop_fg, 0x000000ff, "Popover raw string content must be black on white surface, got #{raw_pop_fg:08x}");
    assert!(
        !raw_pop_style.borders.is_visible(),
        "Popover in normal mode must render borderless shadow-only surface, got {:?}",
        raw_pop_style.borders
    );
    assert!(
        raw_pop_style
            .effects
            .as_ref()
            .is_some_and(|e| !e.box_shadows.is_empty()),
        "Popover must render low-elevation box shadow"
    );

    // HoverCard resets panel content while preserving dark trigger.
    let hover_fg = app.screen().span_style("text:HoverText")?.color.0;
    let hover_btn_bg = view_style_for(&app, &styles, "role:button[HoverBtn]")?
        .background_color
        .0;
    let hover_trig_bg = view_style_for(&app, &styles, "role:button[HoverTrig]")?
        .background_color
        .0;
    assert_eq!(hover_fg, 0x000000ff, "HoverCard text must reset to black, got #{hover_fg:08x}");
    assert_eq!(hover_btn_bg, 0x0000000f, "HoverCard secondary Button must reset to light, got #{hover_btn_bg:08x}");
    assert_eq!(hover_trig_bg, 0xffffff1a, "HoverCard trigger on dark scrim must keep dark secondary bg, got #{hover_trig_bg:08x}");

    // Selector (native) emptyText resets to light while secondary trigger keeps dark scrim.
    let sel_empty_fg = app.screen().span_style("text:SelEmptyText")?.color.0;
    assert_eq!(sel_empty_fg, 0x000000ff, "Selector emptyText must reset to black, got #{sel_empty_fg:08x}");

    Ok(())
}
