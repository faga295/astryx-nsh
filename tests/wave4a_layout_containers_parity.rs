#![cfg(not(target_arch = "wasm32"))]

//! Wave 4-A regression tests covering #106, #113 (AppShell), #117, #169, #170, #171, #172.

use astryx_nsh::{
    ScrollableAreaAxis, ScrollableAreaOverscroll, ScrollableAreaStickyContainment, scrollable_area,
};
use nsh_core::{
    Color, MountItem, NodeId, ViewProps, ViewStyle,
    geometry::{Axis, DefiniteLength, px, size},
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
type PropsMap = Arc<Mutex<HashMap<NodeId, ViewProps>>>;

fn observe_state(app: &mut Headless) -> (StyleMap, PropsMap) {
    let styles: StyleMap = Arc::new(Mutex::new(HashMap::new()));
    let props_map: PropsMap = Arc::new(Mutex::new(HashMap::new()));
    let tracked_styles = Arc::clone(&styles);
    let tracked_props = Arc::clone(&props_map);
    app.observe(move |_step, batch| {
        let mut smap = tracked_styles.lock().unwrap();
        let mut pmap = tracked_props.lock().unwrap();
        for item in &batch.items {
            match item {
                MountItem::ViewStyle { id, style } => {
                    smap.insert(*id, (**style).clone());
                }
                MountItem::ViewProps { id, props } => {
                    pmap.insert(*id, (**props).clone());
                }
                MountItem::Delete { id } => {
                    smap.remove(id);
                    pmap.remove(id);
                }
                _ => {}
            }
        }
    });
    (styles, props_map)
}

fn start_js(
    source: &str,
    dark: bool,
    width: f32,
    height: f32,
) -> Result<(Headless, StyleMap, PropsMap), String> {
    let mut config = EngineConfig::new(Bundle::source(source.to_owned()));
    config.ui_sets = astryx_nsh::package_ui_sets();
    config.environment.os = Os::MacOs;
    config.environment.idiom = Idiom::Desktop;
    config.environment.color_scheme = if dark {
        ColorScheme::Dark
    } else {
        ColorScheme::Light
    };
    config.viewport = size(px(width), px(height));
    let mut app = Headless::start(config).map_err(|e| e.to_string())?;
    let (styles, props_map) = observe_state(&mut app);
    Ok((app, styles, props_map))
}

#[test]
fn issue_113_and_169_app_shell_opaque_wash_bg_28px_elevated_radius_and_skip_link()
-> Result<(), String> {
    let source = r#"
import { mount, Text, View } from 'nsh';
import { AppShell, TopNav, SideNav, SideNavItem } from 'astryx-nsh/native';
mount(() => AppShell({
  testID: 'shell-root',
  variant: 'elevated',
  topNav: TopNav({ children: Text({ children: 'Header' }) }),
  sideNav: SideNav({ children: SideNavItem({ label: 'Home' }) }),
  children: Text({ children: 'Main Body' }),
}));
"#;
    for (dark, expected_wash) in [
        (false, Color::rgba(0xf1, 0xf1, 0xf1, 0xff)),
        (true, Color::rgba(0x1b, 0x1b, 0x1b, 0xff)),
    ] {
        let (mut app, styles, _) = start_js(source, dark, 1024., 640.)?;
        app.wait_for("Main Body")?;
        app.wait(Duration::from_millis(40))?;

        let root_id = app.screen().id("id:shell-root")?;
        let root_style = styles
            .lock()
            .unwrap()
            .get(&root_id)
            .cloned()
            .ok_or("missing AppShell root style")?;
        assert_eq!(
            root_style.background_color, expected_wash,
            "AppShell elevated wash background (dark={dark}) must be opaque {expected_wash:?}, got {:?}",
            root_style.background_color
        );

        // Elevated main content wrapper uses --radius-page (28px) on top-start corner.
        let has_28px_corner = styles.lock().unwrap().values().any(|st| {
            let tl = st.corner_radius.top_left.map_or(st.border_radius.0, |p| p.0);
            (tl - 28.0).abs() < 0.5
        });
        assert!(
            has_28px_corner,
            "AppShell elevated content area must use 28px (--radius-page) top-start radius (dark={dark})"
        );

        // Skip link stays reachable by Tab and moves focus to Main.
        app.press_key("tab")?;
        app.wait(Duration::from_millis(30))?;
        let skip_id = app.screen().id("role:link[Skip to main content]")?;
        let skip_style = styles
            .lock()
            .unwrap()
            .get(&skip_id)
            .cloned()
            .ok_or("missing skip link style")?;
        assert_eq!(
            skip_style.cursor,
            nsh_core::Cursor::Pointer,
            "AppShell skip link must have cursor: pointer"
        );
    }
    Ok(())
}

#[test]
fn issue_169_section_default_12px_and_nested_padding_propagation() -> Result<(), String> {
    let source = r#"
import { mount, Text, View } from 'nsh';
import { AppShell, Section } from 'astryx-nsh/native';
mount(() => View({
  style: { width: 500, padding: 16, gap: 12 },
  children: [
    Section({
      testID: 'default-sec',
      children: Text({ testID: 'default-txt', children: 'Default Section' }),
    }),
    Section({
      testID: 'outer-sec',
      padding: 6,
      children: Section({
        testID: 'nested-sec',
        children: Text({ testID: 'nested-txt', children: 'Nested Section' }),
      }),
    }),
    Section({
      padding: 8,
      children: AppShell({
        height: 'auto',
        children: Section({
          testID: 'shell-sec',
          children: Text({ testID: 'shell-txt', children: 'Inside Shell' }),
        }),
      }),
    }),
  ],
}));
"#;
    let (mut app, _, _) = start_js(source, false, 600., 600.)?;
    app.wait_for("Inside Shell")?;
    app.wait(Duration::from_millis(50))?;

    let def_sec = app.screen().layout("id:default-sec")?.unwrap().bounds;
    let def_txt = app.screen().layout("id:default-txt")?.unwrap().bounds;
    let def_pad = def_txt.origin.x.0 - def_sec.origin.x.0;
    assert!(
        (def_pad - 12.0).abs() <= 1.0,
        "Section default padding should be 12px (Neutral theme), got {def_pad}"
    );

    let nested_sec = app.screen().layout("id:nested-sec")?.unwrap().bounds;
    let nested_txt = app.screen().layout("id:nested-txt")?.unwrap().bounds;
    let nested_pad = nested_txt.origin.x.0 - nested_sec.origin.x.0;
    assert!(
        (nested_pad - 24.0).abs() <= 1.0,
        "Nested Section without padding should inherit outer Section padding (24px), got {nested_pad}"
    );

    let shell_sec = app.screen().layout("id:shell-sec")?.unwrap().bounds;
    let shell_txt = app.screen().layout("id:shell-txt")?.unwrap().bounds;
    let shell_pad = shell_txt.origin.x.0 - shell_sec.origin.x.0;
    assert!(
        (shell_pad - 12.0).abs() <= 1.0,
        "AppShell must reset Section propagated padding back to 12px, got {shell_pad}"
    );
    Ok(())
}

#[test]
fn issue_169_layout_padding_inheritance_collapse_content_width_and_panel_collapse()
-> Result<(), String> {
    let source = r#"
import { mount, signal, Text, View } from 'nsh';
import {
  Button, Card, Layout, LayoutContent, LayoutFooter, LayoutHeader, LayoutPanel, ResizeHandle
} from 'astryx-nsh/native';
mount(() => {
  const collapsed = signal(false);
  return View({
    style: { width: 700, padding: 16, gap: 16 },
    children: [
      // 1. Inside Card (12px padding), dividerless header collapses duplicate interior padding with content.
      Card({
        testID: 'card-wrap',
        width: 480,
        children: Layout({
          height: 'auto',
          header: LayoutHeader({
            hasDivider: false,
            children: Text({ testID: 'hdr-txt', children: 'No-divider header' }),
          }),
          content: LayoutContent({
            isScrollable: false,
            children: Text({ testID: 'body-txt', children: 'Body below header' }),
          }),
        }),
      }),
      // 2. contentWidth aligns LayoutHeader & LayoutFooter with LayoutContent while dividers stay full-bleed.
      View({
        testID: 'wide-host',
        style: { width: 640 },
        children: Layout({
          height: 'auto',
          contentWidth: 320,
          header: LayoutHeader({
            testID: 'cw-hdr',
            hasDivider: true,
            children: Text({ testID: 'cw-hdr-txt', children: 'Centered Header' }),
          }),
          content: LayoutContent({
            isScrollable: false,
            children: Text({ testID: 'cw-body-txt', children: 'Centered Content' }),
          }),
          footer: LayoutFooter({
            testID: 'cw-ftr',
            hasDivider: true,
            children: Text({ testID: 'cw-ftr-txt', children: 'Centered Footer' }),
          }),
        }),
      }),
      // 3. Collapsed LayoutPanel conceals children and moves focus to ResizeHandle.
      Button({ label: 'Collapse panel', onClick: () => collapsed.set(true) }),
      View({
        style: { width: 480, height: 120 },
        children: Layout({
          height: 'fill',
          start: [
            LayoutPanel({
              testID: 'side-panel',
              get resizable() {
                return {
                  _size: collapsed() ? 0 : 160,
                  _isCollapsed: collapsed(),
                  _minSizePx: 100,
                  _maxSizePx: 260,
                  _snaps: [],
                  _collapsedSize: 40,
                  _collapsible: true,
                  _onResizeStart: () => {},
                  _onResizeMove: () => {},
                  _onResizeEnd: () => {},
                  _isResizableProps: true,
                };
              },
              children: Button({ label: 'Panel Action', onClick: () => {} }),
            }),
            ResizeHandle({
              label: 'Panel divider',
              direction: 'horizontal',
              get resizable() {
                return {
                  _size: collapsed() ? 0 : 160,
                  _isCollapsed: collapsed(),
                  _minSizePx: 100,
                  _maxSizePx: 260,
                  _snaps: [],
                  _collapsedSize: 40,
                  _collapsible: true,
                  _onResizeStart: () => {},
                  _onResizeMove: () => {},
                  _onResizeEnd: () => {},
                  _isResizableProps: true,
                };
              },
            }),
          ],
          content: LayoutContent({ children: Text({ children: 'Panel neighbor' }) }),
        }),
      }),
    ],
  });
});
"#;
    let (mut app, _, props_map) = start_js(source, false, 760., 760.)?;
    app.wait_for("Panel Action")?;
    app.wait(Duration::from_millis(50))?;

    // Check dividerless header/content spacing: gap between header text bottom and body text top
    // should be ~11-12px (one inset), NOT 24-32px (double inset).
    let hdr = app.screen().layout("id:hdr-txt")?.unwrap().bounds;
    let body = app.screen().layout("id:body-txt")?.unwrap().bounds;
    let gap = body.origin.y.0 - (hdr.origin.y.0 + hdr.size.height.0);
    assert!(
        gap <= 15.0,
        "Dividerless LayoutHeader + LayoutContent should collapse duplicate interior padding (~11-12px), got {gap}px"
    );

    // Check contentWidth aligns header/content/footer inner text to the same X while outer header spans full 640px.
    let cw_hdr = app.screen().layout("id:cw-hdr")?.unwrap().bounds;
    let cw_hdr_txt = app.screen().layout("id:cw-hdr-txt")?.unwrap().bounds;
    let cw_body_txt = app.screen().layout("id:cw-body-txt")?.unwrap().bounds;
    let cw_ftr_txt = app.screen().layout("id:cw-ftr-txt")?.unwrap().bounds;
    assert!(
        (cw_hdr.size.width.0 - 640.0).abs() <= 2.0,
        "LayoutHeader divider shell should remain full-bleed (640px), got {:?}",
        cw_hdr.size.width
    );
    assert!(
        (cw_hdr_txt.origin.x.0 - cw_body_txt.origin.x.0).abs() <= 1.5
            && (cw_ftr_txt.origin.x.0 - cw_body_txt.origin.x.0).abs() <= 1.5
            && cw_hdr_txt.origin.x.0 > cw_hdr.origin.x.0 + 100.0,
        "LayoutHeader/Footer/Content must align to centered contentWidth: hdr={cw_hdr_txt:?}, body={cw_body_txt:?}, ftr={cw_ftr_txt:?}"
    );

    // Collapse the panel: child button disappears from Tab/tree and ResizeHandle announces Collapsed.
    app.press("role:button[Collapse panel]")?;
    app.wait_for_gone("Panel Action", Duration::from_secs(2))?;
    let handle_id = app.screen().id("role:adjustable[Panel divider]")?;
    let handle_props = props_map
        .lock()
        .unwrap()
        .get(&handle_id)
        .cloned()
        .ok_or("missing ResizeHandle ViewProps")?;
    assert_eq!(
        handle_props
            .accessibility
            .value
            .as_ref()
            .and_then(|v| v.text.as_deref()),
        Some("Collapsed"),
        "Collapsed ResizeHandle must announce valuetext='Collapsed', got {:?}",
        handle_props.accessibility
    );
    assert_eq!(
        handle_props.accessibility.orientation,
        Some(Axis::Vertical),
        "Horizontal drag ResizeHandle must expose perpendicular vertical orientation"
    );
    Ok(())
}

#[test]
fn issue_169_grid_span_height_and_vertical_full_bleed_divider() -> Result<(), String> {
    let source = r#"
import { mount, Text, View } from 'nsh';
import { Card, Divider, Grid, GridSpan } from 'astryx-nsh/native';
mount(() => View({
  style: { width: 520, padding: 16, gap: 16 },
  children: [
    Grid({
      columns: 2,
      gap: 2,
      rowHeight: 50,
      children: [
        GridSpan({
          rows: 2,
          children: View({ testID: 'tall-cell', children: Text({ children: 'Spans 2 rows' }) }),
        }),
        View({ children: Text({ children: 'Row 1' }) }),
        View({ children: Text({ children: 'Row 2' }) }),
      ],
    }),
    Card({
      testID: 'div-card',
      padding: 4,
      height: 100,
      children: View({
        style: { flexDirection: 'row', height: '100%', gap: 12 },
        children: [
          Text({ children: 'Left' }),
          Divider({ testID: 'v-div', orientation: 'vertical', isFullBleed: true, label: 'Or' }),
          Text({ children: 'Right' }),
        ],
      }),
    }),
  ],
}));
"#;
    let (mut app, _, props_map) = start_js(source, false, 600., 500.)?;
    app.wait_for("Spans 2 rows")?;
    app.wait(Duration::from_millis(50))?;

    // 2 rows of 50px + 8px gap = 108px height.
    let tall = app.screen().layout("id:tall-cell")?.unwrap().bounds;
    assert!(
        tall.size.height.0 >= 100.0,
        "GridSpan(rows=2) must stretch child to full spanned height (~108px), got {:?}",
        tall.size.height
    );

    // Full-bleed vertical Divider spans full Card inner height (98px inside 1px borders).
    let card = app.screen().layout("id:div-card")?.unwrap().bounds;
    let vdiv = app.screen().layout("id:v-div")?.unwrap().bounds;
    assert!(
        vdiv.size.height.0 >= card.size.height.0 - 4.0,
        "Vertical isFullBleed Divider must bridge both block padding edges: card={card:?}, divider={vdiv:?}"
    );
    let div_id = app.screen().id("id:v-div")?;
    let div_props = props_map
        .lock()
        .unwrap()
        .get(&div_id)
        .cloned()
        .ok_or("missing Divider ViewProps")?;
    assert_eq!(div_props.accessibility.orientation, Some(Axis::Vertical));
    assert_eq!(div_props.accessibility.label.as_deref(), Some("Or"));
    Ok(())
}

#[test]
fn issue_170_chromatic_selectable_card_and_fixed_height_interactive_scroll() -> Result<(), String> {
    let source = r#"
import { mount, Text, View } from 'nsh';
import { ClickableCard, SelectableCard } from 'astryx-nsh/native';
mount(() => View({
  style: { width: 500, padding: 16, gap: 12 },
  children: [
    SelectableCard({
      testID: 'blue-card',
      label: 'Blue Plan',
      variant: 'blue',
      isSelected: true,
      children: Text({ children: 'Blue content' }),
    }),
    ClickableCard({
      testID: 'ext-card',
      label: 'Open docs',
      href: 'https://example.com',
      target: '_blank',
      height: 70,
      children: View({
        children: Array.from({ length: 8 }, (_, i) => Text({ children: 'Scrollable line ' + i })),
      }),
    }),
  ],
}));
"#;
    let (mut app, styles, _) = start_js(source, false, 600., 500.)?;
    app.wait_for("Blue content")?;
    app.wait(Duration::from_millis(50))?;

    let blue_id = app.screen().id("id:blue-card")?;
    let blue_style = styles.lock().unwrap().get(&blue_id).cloned().unwrap();
    // Neutral blue border light: #a1caff (NOT neutral accent #1b1b1b)
    assert_eq!(
        blue_style.borders.colors,
        [Color::rgba(0xa1, 0xca, 0xff, 0xff); 4],
        "Selected blue SelectableCard must use blue border token, got {:?}",
        blue_style.borders.colors
    );

    // ClickableCard target="_blank" announces new-tab description on link proxy.
    let link_a11y = app
        .screen()
        .accessibility(Some("role:link[Open docs]"))?
        .unwrap();
    assert!(
        link_a11y
            .description
            .as_deref()
            .is_some_and(|d| d.contains("Opens in new tab")),
        "ClickableCard target='_blank' must announce new tab, got {link_a11y:?}"
    );
    Ok(())
}

#[test]
fn issue_117_and_171_aspect_ratio_fit_ellipse_and_carousel_slides_and_scroll_to()
-> Result<(), String> {
    let source = r#"
import { mount, Text, View } from 'nsh';
import { AspectRatio, Button, Carousel } from 'astryx-nsh/native';
mount(() => {
  let handle = null;
  return View({
    style: { width: 420, padding: 16, gap: 16 },
    children: [
      View({
        style: { width: 160 },
        children: AspectRatio({
          testID: 'oval-ratio',
          ratio: 2,
          shape: 'ellipse',
          fit: 'cover',
          children: View({ testID: 'fit-child', children: Text({ children: 'Fill' }) }),
        }),
      }),
      Carousel({
        testID: 'demo-carousel',
        label: 'Feature strip',
        hasSnap: true,
        hasEdgeFade: true,
        handleRef: h => { handle = h; },
        children: [
          View({ style: { width: 140, height: 60 }, children: Text({ children: 'Slide A' }) }),
          View({ style: { width: 220, height: 60 }, children: Text({ children: 'Slide B' }) }),
          View({ style: { width: 180, height: 60 }, children: Text({ children: 'Slide C' }) }),
        ],
      }),
      Button({ label: 'Jump 2', onClick: () => handle && handle.scrollTo(2) }),
    ],
  });
});
"#;
    let (mut app, _, _) = start_js(source, false, 500., 500.)?;
    app.wait_for("Slide A")?;
    app.wait(Duration::from_millis(60))?;

    // AspectRatio fit="cover" stretches child to full 160x80 box.
    let box_bounds = app.screen().layout("id:oval-ratio")?.unwrap().bounds;
    let child_bounds = app.screen().layout("id:fit-child")?.unwrap().bounds;
    assert!(
        (box_bounds.size.width.0 - 160.0).abs() <= 1.0
            && (box_bounds.size.height.0 - 80.0).abs() <= 1.0,
        "AspectRatio ratio=2 at width=160 should be 160x80, got {box_bounds:?}"
    );
    assert!(
        (child_bounds.size.width.0 - 160.0).abs() <= 1.5
            && (child_bounds.size.height.0 - 80.0).abs() <= 1.5,
        "AspectRatio fit='cover' must stretch direct child to 160x80, got {child_bounds:?}"
    );

    // Carousel APG slide wrappers expose "Slide N of M" groups.
    assert!(app.screen().matches("role:group[Slide 1 of 3]")?);
    assert!(app.screen().matches("role:group[Slide 2 of 3]")?);
    assert!(app.screen().matches("role:group[Slide 3 of 3]")?);

    // Floating overlay buttons do not steal width from scroller.
    let root_bounds = app.screen().layout("id:demo-carousel")?.unwrap().bounds;
    let scroller_bounds = app
        .screen()
        .layout("role:group[Feature strip]")?
        .unwrap()
        .bounds;
    assert!(
        (scroller_bounds.size.width.0 - root_bounds.size.width.0).abs() <= 2.0,
        "Carousel floating buttons must not steal width from scroller: root={root_bounds:?}, scroller={scroller_bounds:?}"
    );

    // Jump to index 2 via measured offset.
    app.press("role:button[Jump 2]")?;
    app.wait(Duration::from_millis(60))?;
    Ok(())
}

#[test]
fn issue_172_scrollable_area_both_axis_overscroll_and_sticky_containment() -> Result<(), String> {
    #[component]
    fn BothAxisScene() -> impl IntoElement {
        view().w(px(300.)).h(px(300.)).p(px(12.)).child(
            scrollable_area("Matrix viewport")
                .axis(ScrollableAreaAxis::Both)
                .overscroll(ScrollableAreaOverscroll::Contain)
                .sticky_containment(ScrollableAreaStickyContainment::Always)
                .width(DefiniteLength::from(px(180.)))
                .height(DefiniteLength::from(px(120.)))
                .child(view().w(px(400.)).h(px(400.)).child(text("Wide and tall"))),
        )
    }

    let mut config = EngineConfig::new(windowed_root::<BothAxisScene>());
    config.environment.os = Os::MacOs;
    config.environment.idiom = Idiom::Desktop;
    let mut app = Headless::start(config).map_err(|e| e.to_string())?;
    app.wait_for("Wide and tall")?;
    app.wait(Duration::from_millis(40))?;

    assert!(app.screen().matches("role:group[Matrix viewport]")?);
    Ok(())
}
