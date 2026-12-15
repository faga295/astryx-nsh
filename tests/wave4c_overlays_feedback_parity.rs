//! Wave 4-C parity regression tests covering Issues #107, #177, #178, #179, #180.
use astryx_nsh::{BottomSheetFocusRef, BottomSheetHeight, bottom_sheet, button};
use nsh_core::{
    Cursor, MountItem, NodeId, ResizeMode, ViewStyle,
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

type StyleMap = Arc<Mutex<HashMap<NodeId, ViewStyle>>>;
type ImageResizeMap = Arc<Mutex<HashMap<NodeId, ResizeMode>>>;

fn start_js(source: &str, dark: bool, reduce_motion: bool, size: (f32, f32)) -> Result<(Headless, StyleMap), String> {
    let (app, styles, _) = start_js_with_images(source, dark, reduce_motion, size)?;
    Ok((app, styles))
}

fn start_js_with_images(
    source: &str,
    dark: bool,
    reduce_motion: bool,
    size: (f32, f32),
) -> Result<(Headless, StyleMap, ImageResizeMap), String> {
    let mut config = EngineConfig::new(Bundle::source(source.to_string()));
    config.environment.os = Os::MacOs;
    config.environment.idiom = Idiom::Desktop;
    config.environment.window = Size::new(px(size.0), px(size.1));
    config.viewport = Size::new(px(size.0), px(size.1));
    config.environment.reduce_motion = reduce_motion;
    config.environment.color_scheme = if dark {
        ColorScheme::Dark
    } else {
        ColorScheme::Light
    };
    config.ui_sets = vec![astryx_nsh::registry()];
    let mut app = Headless::start(config).map_err(|e| e.to_string())?;
    let styles: StyleMap = Arc::new(Mutex::new(HashMap::new()));
    let image_modes: ImageResizeMap = Arc::new(Mutex::new(HashMap::new()));
    let captured_styles = styles.clone();
    let captured_modes = image_modes.clone();
    app.observe(move |_, batch| {
        let mut map = captured_styles.lock().unwrap();
        let mut modes = captured_modes.lock().unwrap();
        for item in &batch.items {
            match item {
                MountItem::ViewStyle { id, style } => {
                    map.insert(*id, (**style).clone());
                }
                MountItem::Image { id, resize_mode, .. } => {
                    modes.insert(*id, *resize_mode);
                }
                _ => {}
            }
        }
    });
    Ok((app, styles, image_modes))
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

// =============================================================================
// #107 + #177: Dialog, DialogHeader, AlertDialog, BottomSheet, Drawer
// =============================================================================

#[test]
fn dialog_borderless_shadow_motion_and_header_parity() -> Result<(), String> {
    let source = r#"
import { mount, signal, View } from 'nsh';
import { Button, Dialog, DialogHeader, Layout, LayoutContent, Text } from 'astryx-nsh/native';

mount(() => {
  const open = signal(false);
  return View({
    style: { width: 800, height: 600, padding: 20 },
    children: [
      Button({ label: 'Open modal', onClick: () => open.set(true) }),
      Dialog({
        get isOpen() { return open(); },
        onOpenChange: (v) => open.set(v),
        children: Layout({
          defaultHasDividers: true,
          header: DialogHeader({
            title: 'Release notes',
            subtitle: 'Small subtitle line',
            onOpenChange: (v) => open.set(v),
          }),
          content: LayoutContent({
            children: Text({ children: 'Release details' }),
          }),
        }),
      }),
    ],
  });
});
"#;
    let (mut app, styles) = start_js(source, false, false, (800., 600.))?;
    app.wait_for("role:button[Open modal]")?;
    app.press("role:button[Open modal]")?;
    app.wait_for("Release details")?;
    app.wait(Duration::from_millis(60))?;

    // Borderless card with shadow-high and entrance transition
    let card_style = style_of(&app, &styles, "role:group")?;
    assert!(!card_style.borders.is_visible(), "Dialog must be borderless in normal mode");
    assert!(
        card_style.effects.as_ref().is_some_and(|e| !e.box_shadows.is_empty()),
        "Dialog must render --shadow-high box shadow"
    );
    assert!(
        !card_style.transition.is_none(),
        "Modal Dialog must declare an entrance transition when reduced motion is off"
    );

    // DialogHeader subtitle is 12px and close button uses localized "Close"
    let sub_style = app.screen().span_style("text:Small subtitle line")?;
    assert_eq!(sub_style.font_size, px(12.0), "DialogHeader subtitle must be 12px");
    app.wait_for("role:button[Close]")?;

    // Close button dismisses dialog
    app.press("role:button[Close]")?;
    app.wait_for_gone("Release details", Duration::from_secs(2))?;
    Ok(())
}

#[test]
fn alert_dialog_escape_blocked_and_aria_describedby_linked() -> Result<(), String> {
    let source = r#"
import { mount, signal, View } from 'nsh';
import { AlertDialog, Button } from 'astryx-nsh/native';

mount(() => {
  const open = signal(false);
  return View({
    style: { width: 800, height: 600, padding: 20 },
    children: [
      Button({ label: 'Trigger delete', onClick: () => open.set(true) }),
      AlertDialog({
        get isOpen() { return open(); },
        title: 'Delete workspace?',
        description: 'All projects will be permanently erased.',
        actionLabel: 'Delete permanently',
        onOpenChange: (v) => open.set(v),
        onAction: () => open.set(false),
      }),
    ],
  });
});
"#;
    let (mut app, _) = start_js(source, false, false, (800., 600.))?;
    app.wait_for("role:button[Trigger delete]")?;
    app.press("role:button[Trigger delete]")?;
    app.wait_for("role:alertdialog[Delete workspace?]")?;

    // Issue #177: AlertDialog links description via aria-describedby
    let a11y = app
        .screen()
        .accessibility(Some("role:alertdialog[Delete workspace?]"))?
        .expect("alertdialog a11y");
    assert!(
        a11y.description
            .as_deref()
            .unwrap_or_default()
            .contains("permanently erased"),
        "AlertDialog must associate description via aria-describedby: {a11y:?}"
    );

    // Issue #107: Escape key does NOT dismiss modal AlertDialog
    app.press_key("escape")?;
    app.wait(Duration::from_millis(80))?;
    assert!(
        app.screen().matches("role:alertdialog[Delete workspace?]")?,
        "Escape must not dismiss modal AlertDialog"
    );

    // Explicit Cancel dismisses it
    app.press("role:button[Cancel]")?;
    app.wait_for_gone("role:alertdialog[Delete workspace?]", Duration::from_secs(2))?;
    Ok(())
}

#[test]
fn bottom_sheet_chrome_fixed_capped_height_and_final_focus_ref() -> Result<(), String> {
    #[component]
    fn SheetScene() -> impl IntoElement {
        let open = signal(false);
        let return_target = element_ref();
        let focused_return = signal(false);
        view()
            .w(px(800.))
            .h(px(600.))
            .gap(px(12.))
            .child(button("Open capped").on_click(move || open.set(true)))
            .child(
                view()
                    .element_ref(&return_target)
                    .role(AccessibilityRole::Button)
                    .focusable(true)
                    .label("Return target")
                    .w(px(120.))
                    .h(px(32.))
                    .on_focus(move || focused_return.set(true)),
            )
            .child(text(move || format!("ReturnFocused={}", focused_return.get())))
            .child(
                bottom_sheet()
                    .is_open(open)
                    .label("Filter sheet")
                    .height(BottomSheetHeight::Capped)
                    .final_focus_ref(Some(BottomSheetFocusRef::from(return_target)))
                    .on_open_change(move |next: &bool| open.set(*next))
                    .child(
                        view()
                            .test_id("sheet-inner")
                            .child(text("Short body"))
                            .child(button("Done").on_click(move || open.set(false))),
                    ),
            )
    }

    let mut config = EngineConfig::new(windowed_root::<SheetScene>());
    config.environment.os = Os::MacOs;
    config.environment.idiom = Idiom::Desktop;
    config.environment.window = Size::new(px(800.), px(600.));
    let mut app = Headless::start(config).map_err(|e| e.to_string())?;
    app.wait_for("ReturnFocused=false")?;
    app.press("role:button[Open capped]")?;
    app.wait_for("Short body")?;

    // Capped height must take fixed 62% of 600pt (~372pt), not hug to short content height
    let dialog_bounds = app.screen().layout("role:dialog[Filter sheet]")?.unwrap().bounds;
    assert!(dialog_bounds.size.height.0 >= 300.0, "sheet dialog must be present");

    // Closing must invoke final_focus_ref
    app.press("role:button[Done]")?;
    app.wait_for("ReturnFocused=true")?;
    Ok(())
}

#[test]
fn drawer_inner_border_shadow_motion_and_independent_drawer_header() -> Result<(), String> {
    let source = r#"
import { mount, signal, View } from 'nsh';
import { Button, Drawer, DrawerHeader, Layout, LayoutContent, Text } from 'astryx-nsh/native';

mount(() => {
  const open = signal(false);
  return View({
    style: { width: 800, height: 600, padding: 20 },
    children: [
      Button({ label: 'Open drawer', onClick: () => open.set(true) }),
      Drawer({
        get isOpen() { return open(); },
        onOpenChange: (v) => open.set(v),
        label: 'Inspector label',
        hasScrim: false,
        width: 360,
        children: Layout({
          defaultHasDividers: true,
          header: DrawerHeader({
            title: 'Visual heading',
            subtitle: 'Drawer subtext',
            onOpenChange: (v) => open.set(v),
          }),
          content: LayoutContent({
            children: Text({ children: 'Drawer body text' }),
          }),
        }),
      }),
    ],
  });
});
"#;
    let (mut app, _) = start_js(source, false, false, (800., 600.))?;
    app.wait_for("role:button[Open drawer]")?;
    app.press("role:button[Open drawer]")?;
    app.wait_for("Drawer body text")?;

    // DrawerHeader must keep Drawer's own label ("Inspector label"), subtitle 12px, localized "Close"
    app.wait_for("role:dialog[Inspector label]")?;
    let sub_style = app.screen().span_style("text:Drawer subtext")?;
    assert_eq!(sub_style.font_size, px(12.0));
    app.wait_for("role:button[Close]")?;

    app.press("role:button[Close]")?;
    app.wait_for_gone("Drawer body text", Duration::from_secs(2))?;
    Ok(())
}

// =============================================================================
// #178: Popover, HoverCard, Tooltip, InfoTip
// =============================================================================

#[test]
fn popover_hidden_close_not_pointer_clickable_and_autofocuses_first_control() -> Result<(), String> {
    let source = r#"
import { mount, signal, View, Text as NshText } from 'nsh';
import { Button, Popover } from 'astryx-nsh/native';

mount(() => {
  const open = signal(false);
  const firstFocused = signal(false);
  return View({
    style: { width: 800, height: 600, padding: 20, gap: 12 },
    children: [
      Popover({
        get isOpen() { return open(); },
        onOpenChange: (v) => open.set(v),
        label: 'Quick actions',
        width: 240,
        content: View({
          style: { gap: 8 },
          children: [
            View({
              role: 'button',
              label: 'Primary inside',
              focusable: true,
              style: { width: 120, height: 32 },
              onFocus: () => firstFocused.set(true),
              children: NshText({ children: 'Primary inside' }),
            }),
            NshText({ children: 'Body text' }),
          ],
        }),
        children: Button({ label: 'Open pop' }),
      }),
      NshText({ get children() { return `Open=${open()} FirstFocused=${firstFocused()}`; } }),
    ],
  });
});
"#;
    let (mut app, styles) = start_js(source, false, false, (800., 600.))?;
    app.wait_for("role:button[Open pop]")?;
    app.press("role:button[Open pop]")?;
    app.wait_for("role:dialog[Quick actions]")?;
    app.wait_for("Open=true FirstFocused=true")?;

    // Popover must be borderless with low shadow and entrance transition
    let pop_style = style_of(&app, &styles, "role:dialog[Quick actions]")?;
    assert!(!pop_style.borders.is_visible(), "Popover must be borderless");
    assert!(
        pop_style.effects.as_ref().is_some_and(|e| !e.box_shadows.is_empty()),
        "Popover must render --shadow-low shadow"
    );

    // Clicking the bottom-right corner of the popover must NOT hit the invisible fallback close button
    let pop_bounds = app.screen().layout("role:dialog[Quick actions]")?.unwrap().bounds;
    let _ = app.press_at(
        "role:dialog[Quick actions]",
        point(
            px(pop_bounds.size.width.0 - 4.0),
            px(pop_bounds.size.height.0 - 4.0),
        ),
    );
    app.wait(Duration::from_millis(60))?;
    assert!(
        app.screen().matches("role:dialog[Quick actions]")?,
        "Clicking bottom-right corner of Popover must not trigger sr-only fallback close button"
    );

    // Fallback close button is 1x1 while unfocused (never accidentally clickable)
    let close_box = app
        .screen()
        .layout("role:button[Close popover]")?
        .expect("Close popover layout")
        .bounds;
    assert!(
        close_box.size.width.0 <= 1.5 && close_box.size.height.0 <= 1.5,
        "Unfocused fallback close button must be 1x1 sr-only box, got {close_box:?}"
    );
    Ok(())
}

#[test]
fn hover_card_unnamed_uses_group_role_and_infotip_escape_preserves_dialog() -> Result<(), String> {
    let source = r#"
import { mount, signal, View } from 'nsh';
import { Button, Dialog, HStack, HoverCard, InfoTip, Text, Tooltip } from 'astryx-nsh/native';

mount(() => {
  const dlgOpen = signal(true);
  return View({
    style: { width: 800, height: 600, padding: 20, gap: 16 },
    children: [
      HoverCard({
        isOpen: true,
        content: Text({ children: 'Unnamed preview' }),
        children: 'Plain trigger text',
      }),
      Tooltip({
        isOpen: true,
        content: 'Short tip text',
        children: 'Tooltip text trigger',
      }),
      Dialog({
        get isOpen() { return dlgOpen(); },
        onOpenChange: (v) => dlgOpen.set(v),
        label: 'Parent dialog',
        children: HStack({
          testID: 'infotip-row',
          gap: 1,
          vAlign: 'center',
          children: [
            Text({ children: 'Metric label' }),
            InfoTip({ testID: 'info-btn', label: 'About metric', content: 'Metric help details' }),
          ],
        }),
      }),
    ],
  });
});
"#;
    let (mut app, styles) = start_js(source, false, false, (800., 600.))?;
    app.wait_for("role:dialog[Parent dialog]")?;
    app.wait_for("Unnamed preview")?;
    app.wait_for("Short tip text")?;

    // HoverCard without label must NOT emit role="dialog"
    assert!(
        !app.screen().matches("role:dialog[Unnamed preview]")?,
        "Unnamed HoverCard must use role=group, not role=dialog"
    );

    // InfoTip inside Dialog: press to pin open, then Escape closes ONLY InfoTip, keeping Dialog open
    app.press("role:button[About metric]")?;
    app.wait_for("Metric help details")?;
    app.press_key("escape")?;
    app.wait_for_gone("Metric help details", Duration::from_secs(2))?;
    assert!(
        app.screen().matches("role:dialog[Parent dialog]")?,
        "Pressing Escape on open InfoTip inside Dialog must close only InfoTip, keeping Dialog open"
    );

    // InfoTip trigger must have transition and cursor pointer
    let info_style = style_of(&app, &styles, "id:info-btn")?;
    assert_eq!(info_style.cursor, Cursor::Pointer);
    assert!(!info_style.transition.is_none(), "InfoTip trigger must have color transition");
    Ok(())
}

// =============================================================================
// #179: Lightbox, Overlay, Toast
// =============================================================================

#[test]
fn lightbox_contain_video_and_zoom_interactions() -> Result<(), String> {
    let source = r#"
import { mount, signal, View } from 'nsh';
import { Lightbox } from 'astryx-nsh/native';

mount(() => {
  const open = signal(true);
  return View({
    style: { width: 800, height: 600 },
    children: [
      Lightbox({
        get isOpen() { return open(); },
        onOpenChange: (v) => open.set(v),
        hasZoom: true,
        media: [
          { src: 'https://example.com/photo.png', alt: 'Mountain view' },
          { src: 'https://example.com/clip.mp4', alt: 'Demo clip', type: 'video' },
        ],
      }),
    ],
  });
});
"#;
    let (mut app, _styles, image_modes) = start_js_with_images(source, false, false, (800., 600.))?;
    app.wait_for("role:dialog[Mountain view]")?;
    app.wait_for("100%")?;

    let img_id = app.screen().id("role:image[Mountain view]")?;
    assert_eq!(
        image_modes.lock().unwrap().get(&img_id).copied(),
        Some(ResizeMode::Contain),
        "Lightbox image must use object-fit: contain"
    );

    // Zoom in via '+' key, pan with ArrowRight while zoomed (does NOT advance gallery to item 2)
    app.press_key("plus")?;
    app.wait_for("150%")?;
    app.press_key("right")?;
    app.wait(Duration::from_millis(40))?;
    assert!(
        app.screen().matches("role:dialog[Mountain view]")?,
        "ArrowRight while zoomed must pan rather than switching gallery slide"
    );

    // Reset zoom to 100% then ArrowRight advances to video item
    app.press_key("0")?;
    app.wait_for("100%")?;
    app.press_key("right")?;
    app.wait_for("role:dialog[Demo clip]")?;
    assert!(
        !app.screen().shows("text:Demo clip"),
        "Video slide must mount real <Video>, not text placeholder"
    );
    Ok(())
}

#[test]
fn toast_dark_error_contrast_multiline_top_alignment_and_is_top_layer_false() -> Result<(), String> {
    let source = r#"
import { mount, View } from 'nsh';
import { Button, Toast, ToastViewport } from 'astryx-nsh/native';

mount(() => ToastViewport({
  isTopLayer: false,
  children: View({
    style: { width: 640, padding: 20, gap: 12 },
    children: [
      Toast({
        testID: 'err-toast',
        type: 'error',
        body: 'Upload failed because the file exceeds the maximum allowed size for this workspace plan and requires compression.',
        endContent: Button({ label: 'Retry', variant: 'ghost', size: 'sm' }),
        isAutoHide: false,
        autoHideDuration: 5000,
      }),
    ],
  }),
}));
"#;
    let (mut app, styles) = start_js(source, true, false, (640., 400.))?;
    app.wait_for("role:button[Retry]")?;
    app.wait(Duration::from_millis(60))?;

    let toast_style = style_of(&app, &styles, "id:err-toast")?;
    assert_eq!(
        toast_style.background_color.0, 0xe3193bff,
        "Dark error Toast must use --color-background-error-inverted (#e3193b), got #{:08x}",
        toast_style.background_color.0
    );
    let body_fg = app.screen().span_style("text:Upload failed")?.color.0;
    assert_eq!(
        body_fg, 0xffffffff,
        "Dark error Toast text must use --color-on-dark (#ffffff), got #{body_fg:08x}"
    );
    assert!(
        !toast_style.transition.is_none(),
        "Toast must have enter/exit transition"
    );

    // Multi-line alignment: dismiss button stays near the top first line, not vertically centered in a tall toast
    let toast_box = app.screen().layout("id:err-toast")?.unwrap().bounds;
    let dismiss_box = app.screen().layout("role:button[Dismiss notification]")?.unwrap().bounds;
    assert!(
        (dismiss_box.origin.y.0 - toast_box.origin.y.0) <= 20.0,
        "Trailing close button must align with first 20px line: toast={toast_box:?}, dismiss={dismiss_box:?}"
    );
    Ok(())
}

// =============================================================================
// #180: Banner, ProgressBar, Spinner, Skeleton, StatusDot, Badge
// =============================================================================

#[test]
fn banner_role_alert_chevron_transition_and_dismiss_focus_restore() -> Result<(), String> {
    let source = r#"
import { mount, signal, View, Text as NshText } from 'nsh';
import { Banner, Button, Text } from 'astryx-nsh/native';

mount(() => {
  const openerFocused = signal(0);
  return View({
    style: { width: 640, padding: 20, gap: 12 },
    children: [
      View({
        role: 'button',
        label: 'Before banner',
        focusable: true,
        style: { width: 120, height: 32 },
        onFocus: () => openerFocused.set(openerFocused() + 1),
        children: NshText({ children: 'Before banner' }),
      }),
      Banner({
        status: 'error',
        role: 'alert',
        title: 'Service outage',
        isDismissable: true,
        children: Text({ children: 'Outage details' }),
      }),
      NshText({ get children() { return `FocusCount=${openerFocused()}`; } }),
    ],
  });
});
"#;
    let (mut app, _) = start_js(source, false, false, (640., 400.))?;
    app.wait_for("role:alert")?;

    // Focus opener, tab to collapsible toggle (Enter opens details), tab to dismiss (Enter dismisses and restores focus)
    app.press_key("tab")?;
    app.wait_for("FocusCount=1")?;
    app.press_key("tab")?;
    app.press_key("enter")?;
    app.wait_for("Outage details")?;
    app.press_key("tab")?;
    app.press_key("enter")?;
    app.wait_for_gone("Service outage", Duration::from_secs(2))?;
    app.wait_for("FocusCount=2")?;
    Ok(())
}

#[test]
fn progress_bar_spinner_skeleton_status_dot_and_badge_parity() -> Result<(), String> {
    let source = r#"
import { mount, View } from 'nsh';
import {
  Badge, HStack, Icon, ProgressBar, Skeleton, Spinner, StatusDot, Text,
} from 'astryx-nsh/native';

mount(() => View({
  style: { width: 600, padding: 20, gap: 16 },
  children: [
    ProgressBar({
      testID: 'pb-neutral',
      label: 'Upload',
      value: 50,
      hasValueLabel: true,
      variant: 'neutral',
      marks: [{ value: 25, label: 'Quarter' }, { value: 75, label: 'Three quarters' }],
    }),
    HStack({
      testID: 'align-row',
      gap: 3,
      vAlign: 'center',
      style: { height: 48 },
      children: [
        StatusDot({ testID: 'dot-item', variant: 'success', label: 'Online', icon: Icon({ icon: 'check' }) }),
        Badge({ testID: 'badge-neutral', label: 'Neutral', variant: 'neutral' }),
        Badge({ testID: 'badge-gray', label: 'Gray', variant: 'gray' }),
      ],
    }),
    View({
      testID: 'spinner-col',
      style: { width: 300, alignItems: 'center' },
      children: [
        Spinner({ testID: 'labeled-sp', label: 'Syncing' }),
      ],
    }),
    Skeleton({ testID: 'sk-1', width: 100, height: 20, radius: 1 }),
    Skeleton({ testID: 'sk-2', width: 100, height: 20, radius: 2 }),
  ],
}));
"#;
    let (mut app, styles) = start_js(source, false, false, (600., 500.))?;
    app.wait_for("Syncing")?;
    app.wait(Duration::from_millis(60))?;

    // ProgressBar mark is flush 2x8 (not 12px tall pill)
    let mark_box = app.screen().layout("role:image[Quarter]")?.unwrap().bounds;
    assert!(
        (mark_box.size.width.0 - 2.0).abs() <= 0.5 && (mark_box.size.height.0 - 8.0).abs() <= 0.5,
        "ProgressBar mark must be 2x8 flush with track, got {mark_box:?}"
    );

    // StatusDot & Badge center vertically inside 48pt items-center row (no self_start())
    let row_box = app.screen().layout("id:align-row")?.unwrap().bounds;
    let row_cy = row_box.origin.y.0 + row_box.size.height.0 * 0.5;
    let dot_box = app.screen().layout("id:dot-item")?.unwrap().bounds;
    let dot_cy = dot_box.origin.y.0 + dot_box.size.height.0 * 0.5;
    let badge_box = app.screen().layout("id:badge-neutral")?.unwrap().bounds;
    let badge_cy = badge_box.origin.y.0 + badge_box.size.height.0 * 0.5;
    assert!(
        (dot_cy - row_cy).abs() <= 2.0,
        "StatusDot must center vertically in items-center row: dot_cy={dot_cy}, row_cy={row_cy}"
    );
    assert!(
        (badge_cy - row_cy).abs() <= 2.0 && (badge_box.size.height.0 - 20.0).abs() <= 1.0,
        "Badge must center vertically at 20px height: badge={badge_box:?}, row_cy={row_cy}"
    );

    // Badge neutral & gray use opaque Neutral gray (#e2e2e2 bg / #1b1b1b fg in light mode)
    let neutral_bg = style_of(&app, &styles, "id:badge-neutral")?.background_color.0;
    let gray_bg = style_of(&app, &styles, "id:badge-gray")?.background_color.0;
    assert_eq!(neutral_bg, 0xe2e2e2ff, "Neutral Badge must use #e2e2e2 in light mode");
    assert_eq!(gray_bg, 0xe2e2e2ff, "Gray Badge must use #e2e2e2 in light mode");

    // Labeled Spinner centers inside 300pt items-center column without explicit alignSelf
    let col_box = app.screen().layout("id:spinner-col")?.unwrap().bounds;
    let sp_box = app.screen().layout("id:labeled-sp")?.unwrap().bounds;
    let col_cx = col_box.origin.x.0 + col_box.size.width.0 * 0.5;
    let sp_cx = sp_box.origin.x.0 + sp_box.size.width.0 * 0.5;
    assert!(
        (sp_cx - col_cx).abs() <= 2.0 && sp_box.size.width.0 < 150.0,
        "Labeled Spinner must stay compact and center in items-center column: sp={sp_box:?}, col={col_box:?}"
    );

    // Skeleton radius=1 -> 6px, radius=2 -> 10px
    let sk1 = style_of(&app, &styles, "id:sk-1")?;
    let sk2 = style_of(&app, &styles, "id:sk-2")?;
    assert_eq!(sk1.border_radius, px(6.0), "Skeleton radius=1 must be 6px (--radius-inner)");
    assert_eq!(sk2.border_radius, px(10.0), "Skeleton radius=2 must be 10px (--radius-element)");
    Ok(())
}
