#![cfg(not(target_arch = "wasm32"))]

use astryx_nsh::{ButtonSize, ButtonVariant, NodeContent, button, card, overlay, v_stack};
use nsh_core::{
    Color, MountItem, NodeId, ViewKind, ViewStyle,
    canvas::{CanvasOp, Paint},
    geometry::{Size, px},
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
    let mut config = EngineConfig::new(Bundle::source(source.to_owned()));
    config.environment.os = Os::MacOs;
    config.environment.idiom = Idiom::Desktop;
    config.environment.color_scheme = if dark {
        ColorScheme::Dark
    } else {
        ColorScheme::Light
    };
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

fn transpile_overlay_tsx() -> Result<String, String> {
    let overlay_tsx = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/components/overlay.tsx");
    let script = format!(
        "const src = await Bun.file({:?}).text(); \
         const t = new Bun.Transpiler({{ loader: 'tsx', tsconfig: {{ compilerOptions: {{ jsx: 'react', jsxFactory: '__jsx', jsxFragmentFactory: '__frag' }} }} }}); \
         process.stdout.write(t.transformSync(src));",
        overlay_tsx.to_string_lossy()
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
        .find("function wrapOverlayContent")
        .map(|idx| &transpiled[idx..])
        .ok_or_else(|| format!("unexpected overlay.tsx transpiled output:\n{transpiled}"))?;
    Ok(body.replace("export function Overlay", "function Overlay"))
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
import {{ mount, signal, View, Text as NshText }} from 'nsh';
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
        layout_dialog.size.height.0 <= 96.0,
        "Dialog with Layout must not stack outer 16px padding on top of LayoutContent padding, got height={}",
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
        (gap - 12.0).abs() <= 1.5,
        "Toast horizontal gap between endContent and dismiss button should be 12px, got {gap}"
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

        // Toolbar: 8px block padding, 24px inline padding.
        let tb = app.screen().layout("id:doc-toolbar")?.unwrap().bounds;
        let back = app.screen().layout("role:button[Back]")?.unwrap().bounds;
        let apply = app.screen().layout("role:button[Apply]")?.unwrap().bounds;
        let pad_start = back.origin.x.0 - tb.origin.x.0;
        let pad_end = (tb.origin.x.0 + tb.size.width.0) - (apply.origin.x.0 + apply.size.width.0);
        let pad_top = back.origin.y.0 - tb.origin.y.0;
        let pad_bottom =
            (tb.origin.y.0 + tb.size.height.0 - 1.0) - (back.origin.y.0 + back.size.height.0);
        assert!(
            (pad_start - 24.0).abs() <= 1.5 && (pad_end - 24.0).abs() <= 1.5,
            "[{mode}] Toolbar inline padding should be 24px, got start={pad_start}, end={pad_end}"
        );
        assert!(
            (pad_top - 8.0).abs() <= 1.5 && (pad_bottom - 8.0).abs() <= 1.5,
            "[{mode}] Toolbar block padding should be 8px, got top={pad_top}, bottom={pad_bottom}"
        );
    }

    Ok(())
}
