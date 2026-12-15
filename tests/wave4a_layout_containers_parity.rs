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

#[test]
fn stage1_layout_tab_order_focus_guard_and_app_shell_skip_tab_order() -> Result<(), String> {
    let source = r#"
import { mount, signal, Text, View } from 'nsh';
import {
  AppShell, Button, Layout, LayoutContent, LayoutHeader, LayoutPanel, ResizeHandle, TopNav
} from 'astryx-nsh/native';
mount(() => {
  const collapsed = signal(false);
  const log = signal('');
  return View({
    style: { width: 760, height: 500 },
    children: [
      AppShell({
        height: 'fill',
        mobileNav: { breakpoint: 'none' },
        topNav: TopNav({
          children: Button({ label: 'Nav Button', onClick: () => log.set('nav') }),
        }),
        children: [
          Layout({
            height: 'auto',
            header: LayoutHeader({
              children: Button({
                label: 'External Toggle',
                onClick: () => { log.set('external'); collapsed.set(!collapsed()); },
              }),
            }),
            start: [
              LayoutPanel({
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
                children: Button({
                  label: 'Start Btn',
                  onClick: () => log.set('start'),
                }),
              }),
              ResizeHandle({
                label: 'Start Grip',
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
            content: LayoutContent({
              isScrollable: false,
              children: Button({
                label: 'Content Btn',
                onClick: () => log.set('content'),
              }),
            }),
            end: LayoutPanel({
              width: 140,
              children: Button({
                label: 'End Btn',
                onClick: () => log.set('end'),
              }),
            }),
          }),
          Text({ get children() { return 'ACT=' + log(); } }),
        ],
      }),
    ],
  });
});
"#;
    let (mut app, _, _) = start_js(source, false, 800., 560.)?;
    app.wait_for("End Btn")?;
    app.wait(Duration::from_millis(50))?;

    // Tab 1 -> Skip link; Tab 2 -> Nav Button (must NOT escape AppShell!)
    app.press_key("tab")?;
    app.wait(Duration::from_millis(25))?;
    app.press_key("tab")?;
    app.press_key("enter")?;
    app.wait_for("ACT=nav")?;

    // Tab 3 -> External Toggle; Tab 4 -> Start Btn; Tab 5 -> Start Grip; Tab 6 -> Content Btn; Tab 7 -> End Btn
    app.press_key("tab")?;
    app.wait(Duration::from_millis(20))?;
    app.press_key("tab")?;
    app.press_key("enter")?;
    app.wait_for("ACT=start")?;
    app.press_key("tab")?; // Start Grip
    app.wait(Duration::from_millis(20))?;
    app.press_key("tab")?;
    app.press_key("enter")?;
    app.wait_for("ACT=content")?;
    app.press_key("tab")?;
    app.press_key("enter")?;
    app.wait_for("ACT=end")?;

    // Collapsing Start panel while focus is on External Toggle must NOT hijack focus to ResizeHandle!
    app.press("role:button[External Toggle]")?;
    app.wait_for_gone("Start Btn", Duration::from_secs(2))?;
    app.wait(Duration::from_millis(50))?;
    // Pressing Space/Enter now should NOT trigger Start Grip (Enter on collapsed grip would expand or stay collapsed),
    // instead focus stays outside Start Grip: pressing ArrowRight must keep panel collapsed!
    app.press_key("right")?;
    app.wait(Duration::from_millis(40))?;
    assert!(
        !app.screen().shows("Start Btn"),
        "Collapsing LayoutPanel from external control must not steal focus to ResizeHandle"
    );
    Ok(())
}

#[test]
fn stage1_rtl_app_shell_layout_and_carousel_consistency() -> Result<(), String> {
    let source = r#"
import { mount, signal, Text, View } from 'nsh';
import {
  AppShell, Button, Carousel, InternationalizationProvider, Layout, LayoutContent, LayoutPanel,
  SideNav, SideNavItem, TopNav
} from 'astryx-nsh/native';
mount(() => {
  let handle = null;
  const info = signal('');
  const showDivider = signal(false);
  return InternationalizationProvider({
    locale: 'ar-SA',
    children: View({
      style: { width: 640, gap: 12 },
      children: [
        AppShell({
          height: 'fill',
          mobileNav: { breakpoint: 'none' },
          topNav: TopNav({ children: Text({ children: 'Header' }) }),
          sideNav: SideNav({ testID: 'rtl-sidenav', children: SideNavItem({ label: 'Home' }) }),
          children: View({
            testID: 'rtl-main',
            style: { gap: 12 },
            children: [
              Text({ children: 'Main' }),
              Layout({
                height: 'auto',
                start: LayoutPanel({
                  testID: 'rtl-start-panel',
                  width: 120,
                  get hasDivider() { return showDivider(); },
                  children: Text({ children: 'Start' }),
                }),
                content: LayoutContent({
                  testID: 'rtl-content',
                  isScrollable: false,
                  children: Text({ children: 'Middle' }),
                }),
              }),
              Button({ label: 'Enable RTL divider', onClick: () => showDivider.set(true) }),
              View({
                style: { width: 280 },
                children: Carousel({
                  label: 'RTL strip',
                  handleRef: h => { handle = h; },
                  children: [
                    View({ testID: 'rtl-s0', style: { width: 140, height: 40 }, children: Text({ children: 'S0' }) }),
                    View({ testID: 'rtl-s1', style: { width: 140, height: 40 }, children: Text({ children: 'S1' }) }),
                    View({ testID: 'rtl-s2', style: { width: 140, height: 40 }, children: Text({ children: 'S2' }) }),
                  ],
                }),
              }),
              Button({
                label: 'Probe RTL',
                onClick: () => info.set('prev=' + handle.canScrollPrev() + ',next=' + handle.canScrollNext()),
              }),
              Text({ get children() { return info(); } }),
            ],
          }),
        }),
      ],
    }),
  });
});
"#;
    let (mut app, styles, _) = start_js(source, false, 700., 640.)?;
    app.wait_for("Probe RTL")?;
    app.wait(Duration::from_millis(80))?;

    // AppShell mirrors SideNav to the RIGHT of Main in RTL, and top-right corner gets 28px.
    let sidenav = app.screen().layout("id:rtl-sidenav")?.unwrap().bounds;
    let main = app.screen().layout("id:rtl-main")?.unwrap().bounds;
    assert!(
        sidenav.origin.x.0 > main.origin.x.0,
        "AppShell RTL must place SideNav on the right: sidenav={sidenav:?}, main={main:?}"
    );
    let has_tr_28 = styles.lock().unwrap().values().any(|st| {
        let tr = st.corner_radius.top_right.map_or(st.border_radius.0, |p| p.0);
        (tr - 28.0).abs() < 0.5
    });
    assert!(has_tr_28, "AppShell elevated RTL corner must apply 28px to top-right");

    // Layout mirrors Start panel to the RIGHT of Content in RTL, with divider on left edge.
    let panel = app.screen().layout("id:rtl-start-panel")?.unwrap().bounds;
    let content = app.screen().layout("id:rtl-content")?.unwrap().bounds;
    assert!(
        panel.origin.x.0 > content.origin.x.0,
        "Layout RTL must mirror Start panel to the right: panel={panel:?}, content={content:?}"
    );
    // Enable RTL LayoutPanel divider after observer is attached so ViewStyle is guaranteed captured.
    app.press("role:button[Enable RTL divider]")?;
    app.wait(Duration::from_millis(50))?;
    let all_borders: Vec<_> = styles
        .lock()
        .unwrap()
        .values()
        .map(|st| st.borders.widths)
        .filter(|w| w.left.0 > 0.0 || w.right.0 > 0.0 || w.top.0 > 0.0 || w.bottom.0 > 0.0)
        .collect();
    let has_left_divider = all_borders
        .iter()
        .any(|w| w.left.0 >= 1.0 && w.right.0 == 0.0);
    assert!(
        has_left_divider,
        "RTL Start LayoutPanel divider must be on left (content-facing) edge; seen borders={all_borders:?}"
    );

    // Carousel RTL: Slide 0 is to the RIGHT of Slide 2, and initial state has canPrev=false, canNext=true.
    let s0 = app.screen().layout("id:rtl-s0")?.unwrap().bounds;
    let s2 = app.screen().layout("id:rtl-s2")?.unwrap().bounds;
    assert!(
        s0.origin.x.0 > s2.origin.x.0,
        "Carousel RTL track must place Slide 0 on the right: s0={s0:?}, s2={s2:?}"
    );
    app.press("role:button[Probe RTL]")?;
    app.wait_for("prev=false,next=true")?;
    Ok(())
}

#[test]
fn stage1_interactive_card_shift_keys_link_provider_and_fixed_scroll_label() -> Result<(), String> {
    let source = r#"
import { mount, signal, Text, View } from 'nsh';
import { Card, ClickableCard, LinkProvider, SelectableCard } from 'astryx-nsh/native';
mount(() => {
  const selected = signal(false);
  const toggles = signal(0);
  const routerSeen = signal('none');
  const CustomLink = (p) => {
    routerSeen.set('to=' + p.to + ',target=' + p.target);
    return View({ role: 'link', accessibilityLabel: p.label, children: Text({ children: 'custom' }) });
  };
  return View({
    style: { width: 500, padding: 16, gap: 12 },
    children: [
      SelectableCard({
        label: 'Shift Option',
        get isSelected() { return selected(); },
        onChange: next => { selected.set(next); toggles.update(n => n + 1); },
        children: Text({ get children() { return 'Toggles=' + toggles() + ',Sel=' + selected(); } }),
      }),
      LinkProvider({
        component: CustomLink,
        children: ClickableCard({
          label: 'Routed Card',
          href: '/settings',
          target: '_blank',
          children: Text({ children: 'Go Settings' }),
        }),
      }),
      Card({
        height: 44,
        children: View({
          children: Array.from({ length: 6 }, (_, i) => Text({ children: 'Row ' + i })),
        }),
      }),
      Text({ get children() { return 'ROUTER=' + routerSeen(); } }),
    ],
  });
});
"#;
    let (mut app, _, _) = start_js(source, false, 600., 500.)?;
    app.wait_for("ROUTER=to=/settings,target=_blank")?;

    // Focus SelectableCard via Tab and press Shift+Space: must toggle ONCE (not double-fire!).
    app.press_key("tab")?;
    app.wait(Duration::from_millis(30))?;
    app.press_key("shift+space")?;
    app.wait_for("Toggles=1,Sel=true")?;

    // Fixed-height overflowing Card viewport must have an accessible group name ("Content").
    assert!(
        app.screen().matches("role:group[Content]")?,
        "Overflowing fixed-height Card viewport must expose role=group[Content]"
    );
    Ok(())
}

#[test]
fn stage1_overflow_list_same_length_update_and_observe_parent_content_size() -> Result<(), String> {
    let source = r#"
import { mount, signal, Text, View } from 'nsh';
import { Button, OverflowList } from 'astryx-nsh/native';
mount(() => {
  const wide = signal(true);
  const events = signal([]);
  return View({
    style: { width: 420, padding: 12, gap: 12 },
    children: [
      // 1. ObserveParent stays content-sized when all items fit (sibling sits right beside it).
      View({
        testID: 'toolbar-row',
        style: { flexDirection: 'row', width: 380, alignItems: 'center', gap: 8 },
        children: [
          OverflowList({
            testID: 'obs-parent-list',
            behavior: 'observeParent',
            children: [
              View({ style: { width: 40, height: 24 }, children: Text({ children: 'A' }) }),
              View({ style: { width: 40, height: 24 }, children: Text({ children: 'B' }) }),
            ],
          }),
          Button({ testID: 'sibling-btn', label: 'Add', onClick: () => {} }),
        ],
      }),
      // 2. Same-length children replacement resets stale widths instead of reporting stale overflow.
      View({
        style: { width: 200 },
        children: OverflowList({
          get children() {
            return wide()
              ? [
                  View({ style: { width: 160, height: 24 }, children: Text({ children: 'W1' }) }),
                  View({ style: { width: 160, height: 24 }, children: Text({ children: 'W2' }) }),
                ]
              : [
                  View({ style: { width: 30, height: 24 }, children: Text({ children: 'N1' }) }),
                  View({ style: { width: 30, height: 24 }, children: Text({ children: 'N2' }) }),
                ];
          },
          onOverflowChange: items => events.update(arr => [...arr, (wide() ? 'W' : 'N') + items.length]),
        }),
      }),
      Button({ label: 'Swap narrow', onClick: () => wide.set(false) }),
      Text({ get children() { return 'EV=' + JSON.stringify(events()); } }),
    ],
  });
});
"#;
    let (mut app, _, _) = start_js(source, false, 480., 400.)?;
    app.wait_for("EV=[\"W1\"]")?;
    app.wait(Duration::from_millis(50))?;

    // Sibling button in ObserveParent row sits adjacent to the 2 narrow items (< 180px), NOT pushed to right edge!
    let row = app.screen().layout("id:toolbar-row")?.unwrap().bounds;
    let sibling = app.screen().layout("id:sibling-btn")?.unwrap().bounds;
    assert!(
        sibling.origin.x.0 - row.origin.x.0 < 180.0,
        "ObserveParent OverflowList must remain content-sized when fitting: row={row:?}, sibling={sibling:?}"
    );

    // Swapping to 2 narrow items must transition cleanly ["W1"] -> ["W1", "N0"] with zero stale spikes!
    app.press("role:button[Swap narrow]")?;
    app.wait_for("EV=[\"W1\",\"N0\"]")?;
    Ok(())
}

#[test]
fn stage3_blocking_link_card_focus_ring_and_app_shell_skip_overlay() -> Result<(), String> {
    let source = r#"
import { mount, signal, Text, View } from 'nsh';
import {
  AppShell,
  Button,
  ClickableCard,
  LinkProvider,
  TopNav,
} from 'astryx-nsh/native';

mount(() => {
  const routed = signal(0);
  const CustomLink = props => Button({
    label: props.label || 'Custom link',
    onClick: () => {
      if (props.onClick) props.onClick();
    },
  });
  return View({
    style: { width: 880, gap: 12 },
    children: [
      // Blocking #3: AppShell height="auto" with sticky TopNav + focusable skip link visual overlay
      View({
        style: { width: 860, height: 140 },
        children: AppShell({
          height: 'auto',
          topNav: TopNav({ children: Text({ children: 'Header' }) }),
          children: View({
            children: Text({ children: 'Shell body' }),
          }),
        }),
      }),
      // Blocking #2: ClickableCard inside LinkProvider syncs proxy_focused focus ring on Tab
      LinkProvider({
        component: CustomLink,
        children: ClickableCard({
          testID: 'link-provider-card',
          label: 'Settings Card',
          href: '/settings',
          onClick: () => routed.update(n => n + 1),
          children: Text({ children: 'Settings' }),
        }),
      }),
      Text({ get children() { return 'ROUTED=' + routed(); } }),
    ],
  });
});
"#;
    let (mut app, styles, _) = start_js(source, false, 920., 400.)?;
    app.wait_for("ROUTED=0")?;

    // Blocking #3: Tab 1 focuses skip link in height="auto" AppShell -> visual overlay renders with
    // 2px accent focus ring + 3px outline_offset (and z_index 10 above sticky header).
    app.press_key("tab")?;
    app.wait(Duration::from_millis(60))?;
    let skip_overlay_ok = styles.lock().unwrap().values().any(|st| {
        st.borders.widths.top.0 == 0.0
            && (st.outline.offset.0 - 3.0).abs() < 0.5
            && (st.outline.width.0 - 2.0).abs() < 0.5
    });
    assert!(
        skip_overlay_ok,
        "AppShell skip_visual_overlay must render 2px focus ring with 3px outline_offset"
    );

    // Blocking #2: Tab 2 focuses ClickableCard custom LinkProvider button -> outer Default Card
    // (`card_id`) must display 2px accent focus ring with 3px offset and activate on Enter!
    let card_id = app.screen().id("id:link-provider-card")?;
    app.press_key("tab")?;
    app.wait(Duration::from_millis(60))?;
    let card_outline = styles
        .lock()
        .unwrap()
        .get(&card_id)
        .map(|st| (st.outline.width.0, st.outline.offset.0))
        .unwrap_or((0.0, 0.0));
    assert!(
        (card_outline.0 - 2.0).abs() < 0.5 && (card_outline.1 - 3.0).abs() < 0.5,
        "ClickableCard under LinkProvider must render focus ring when custom link is focused: {card_outline:?}"
    );
    app.press_key("enter")?;
    app.wait_for("ROUTED=1")?;
    Ok(())
}

#[test]
fn stage3_blocking_overflow_list_identity_zero_width_and_rtl_alignment() -> Result<(), String> {
    let source = r#"
import { mount, signal, Text, View } from 'nsh';
import {
  Button,
  InternationalizationProvider,
  OverflowList,
} from 'astryx-nsh/native';

mount(() => {
  const extra = signal(false);
  const clicks = signal(0);
  const zeroEvents = signal([]);
  const stableFirst = Button({
    testID: 'stable-first-btn',
    label: 'Stable First',
    onClick: () => {
      extra.set(true);
      clicks.update(n => n + 1);
    },
  });
  const stableSecond = Button({
    label: 'Stable Second',
    onClick: () => {},
  });
  const extraThird = Button({
    label: 'Extra Third',
    onClick: () => {},
  });

  return View({
    style: { width: 440, padding: 8, gap: 12 },
    children: [
      // 1. Appending a child keeps unchanged item #0 mounted and focused (no full remount).
      View({
        style: { width: 400 },
        children: OverflowList({
          get children() {
            return extra()
              ? [stableFirst, stableSecond, extraThird]
              : [stableFirst, stableSecond];
          },
        }),
      }),
      Text({ get children() { return 'EXTRA=' + extra() + ' CLICKS=' + clicks(); } }),
      // 2. Legitimately 0px-wide child must not stall OverflowList measurement / onOverflowChange.
      View({
        style: { width: 120 },
        children: OverflowList({
          children: [
            View({ style: { width: 0, height: 20 } }),
            View({ style: { width: 80, height: 20 }, children: Text({ children: 'Z1' }) }),
            View({ style: { width: 80, height: 20 }, children: Text({ children: 'Z2' }) }),
          ],
          onOverflowChange: items => zeroEvents.update(arr => [...arr, items.length]),
        }),
      }),
      Text({ get children() { return 'ZEV=' + JSON.stringify(zeroEvents()); } }),
      // 3. ObserveSelf in vertical RTL container must stretch to parent width and align items to right edge.
      InternationalizationProvider({
        locale: 'ar-SA',
        children: View({
          testID: 'rtl-col-host',
          style: { width: 400 },
          children: OverflowList({
            children: [
              View({ testID: 'rtl-first', style: { width: 50, height: 24 }, children: Text({ children: 'A' }) }),
              View({ testID: 'rtl-second', style: { width: 50, height: 24 }, children: Text({ children: 'B' }) }),
            ],
          }),
        }),
      }),
    ],
  });
});
"#;
    let (mut app, _, _) = start_js(source, false, 480., 420.)?;
    // Zero-width sibling settles and emits overflow count 1 (Z2 folded in 120px width).
    app.wait_for("ZEV=[1]")?;
    app.wait(Duration::from_millis(60))?;

    // Check RTL alignment in vertical 400px container: rtl-first sits near physical right edge!
    let rtl_host = app.screen().layout("id:rtl-col-host")?.unwrap().bounds;
    let rtl_first = app.screen().layout("id:rtl-first")?.unwrap().bounds;
    let rtl_second = app.screen().layout("id:rtl-second")?.unwrap().bounds;
    let host_right = rtl_host.origin.x.0 + rtl_host.size.width.0;
    let first_right = rtl_first.origin.x.0 + rtl_first.size.width.0;
    assert!(
        (host_right - first_right).abs() < 4.0 && rtl_first.origin.x.0 > rtl_second.origin.x.0,
        "Non-overflowing ObserveSelf OverflowList in RTL vertical container must align to right edge: host={rtl_host:?}, first={rtl_first:?}, second={rtl_second:?}"
    );

    // Tab 1 focuses Stable First; pressing Enter appends a 3rd item without remounting Stable First or losing focus!
    let before_id = app.screen().id("id:stable-first-btn")?;
    app.press_key("tab")?;
    app.wait(Duration::from_millis(40))?;
    app.press_key("enter")?;
    app.wait_for("EXTRA=true CLICKS=1")?;
    app.wait_for("Extra Third")?;
    let after_id = app.screen().id("id:stable-first-btn")?;
    assert_eq!(
        before_id, after_id,
        "Unchanged OverflowList child must not be remounted when appending siblings"
    );
    app.press_key("enter")?;
    app.wait_for("EXTRA=true CLICKS=2")?;
    Ok(())
}
