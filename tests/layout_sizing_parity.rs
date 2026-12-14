#![cfg(not(target_arch = "wasm32"))]

use astryx_nsh::{
    NodeContent, SideNavCollapsible, app_shell, aspect_ratio, button, heading, layout,
    layout_content, layout_footer, layout_header, side_nav, side_nav_item,
};
use nsh_core::ViewKind;
use nsh_core::geometry::{Size, px};
use nsh_core::platform::{Idiom, Os};
use nsh_core::prelude::*;
use nsh_engine::{Bundle, EngineConfig};
use nsh_testing::{Headless, windowed_root};
use std::time::Duration;

fn start_rust<C: Component>(width: f32, height: f32) -> Result<Headless, String>
where
    C::Props: Default,
{
    let mut config = EngineConfig::new(windowed_root::<C>());
    config.environment.os = Os::MacOs;
    config.environment.idiom = Idiom::Desktop;
    config.environment.window = Size {
        width: px(width),
        height: px(height),
    };
    let mut app = Headless::start(config).map_err(|error| error.to_string())?;
    app.set_viewport(Size {
        width: px(width),
        height: px(height),
    })?;
    Ok(app)
}

fn start_with_viewport(source: &str, width: f32, height: f32) -> Result<Headless, String> {
    let mut config = EngineConfig::new(Bundle::source(source.to_owned()));
    config.environment.os = Os::MacOs;
    config.environment.idiom = Idiom::Desktop;
    config.environment.window = Size {
        width: px(width),
        height: px(height),
    };
    config.ui_sets = vec![astryx_nsh::registry()];
    let mut app = Headless::start(config).map_err(|error| error.to_string())?;
    app.set_viewport(Size {
        width: px(width),
        height: px(height),
    })?;
    Ok(app)
}

#[test]
fn issue_77_layout_scrollable_content_fills_remaining_height_and_scrolls() -> Result<(), String> {
    let source = r#"
import {mount, View} from 'nsh';
import {
  Heading, Layout, LayoutContent, LayoutFooter, LayoutHeader, LayoutPanel, Text
} from 'astryx-nsh/native';

const lines = Array.from({length: 25}, (_, i) => Text({children: `Body line ${i + 1}`}));
const sideLines = Array.from({length: 20}, (_, i) => Text({children: `Side item ${i + 1}`}));

mount(() => View({
  style: {width: 700, height: 320},
  children: [
    Layout({
      header: LayoutHeader({children: Heading({level: 3, children: 'Page Title'})}),
      start: LayoutPanel({
        label: 'Start panel',
        width: 180,
        children: View({style: {gap: 6}, children: sideLines})
      }),
      content: LayoutContent({
        label: 'Main body',
        children: View({style: {gap: 8}, children: lines})
      }),
      footer: LayoutFooter({children: Text({children: 'Footer: status bar or actions'})})
    })
  ]
}));
"#;
    let mut app = start_with_viewport(source, 800., 600.)?;
    app.wait_for("Page Title")?;
    app.wait_for("Footer: status bar or actions")?;

    let header = app
        .screen()
        .layout("text:Page Title")?
        .expect("header layout")
        .bounds;
    let footer = app
        .screen()
        .layout("text:Footer: status bar or actions")?
        .expect("footer layout")
        .bounds;
    let content_region = app
        .screen()
        .layout("label:Main body")?
        .expect("LayoutContent region layout")
        .bounds;
    let start_region = app
        .screen()
        .layout("label:Start panel")?
        .expect("LayoutPanel region layout")
        .bounds;

    assert!(
        content_region.size.height.0 >= 120.0,
        "LayoutContent scroll container collapsed instead of filling height between header ({:?}) and footer ({:?}); got {:?}",
        header,
        footer,
        content_region
    );
    assert!(
        content_region.origin.y.0 + content_region.size.height.0 <= footer.origin.y.0 + 1.0,
        "LayoutContent should sit above footer: content={:?}, footer={:?}",
        content_region,
        footer
    );
    assert!(
        start_region.size.height.0 >= 120.0 && (start_region.size.width.0 - 180.0).abs() <= 2.0,
        "LayoutPanel should keep 180pt width and fill remaining height; got {:?}",
        start_region
    );

    let line1_before = app
        .screen()
        .layout("text:Body line 1")?
        .expect("Body line 1 before scroll")
        .bounds;
    app.scroll("label:Main body", px(80.))?;
    let line1_after = app
        .screen()
        .layout("text:Body line 1")?
        .expect("Body line 1 after scroll")
        .bounds;
    assert!(
        line1_after.origin.y.0 < line1_before.origin.y.0 - 20.0,
        "LayoutContent should scroll when content overflows: before={:?}, after={:?}",
        line1_before,
        line1_after
    );

    // Auto height layout must not collapse scrollable LayoutContent to 0px.
    let auto_source = r#"
import {mount, View} from 'nsh';
import {Layout, LayoutContent, LayoutHeader, Text} from 'astryx-nsh/native';

mount(() => View({
  style: {width: 500},
  children: [
    Layout({
      height: 'auto',
      header: LayoutHeader({children: Text({children: 'Auto Header'})}),
      children: LayoutContent({
        label: 'Auto body',
        children: Text({children: 'Visible auto body'})
      })
    })
  ]
}));
"#;
    let mut auto_app = start_with_viewport(auto_source, 800., 600.)?;
    auto_app.wait_for("Visible auto body")?;
    let auto_body = auto_app
        .screen()
        .layout("label:Auto body")?
        .expect("Auto LayoutContent layout")
        .bounds;
    assert!(
        auto_body.size.height.0 >= 32.0,
        "Auto-height LayoutContent must not collapse; got {:?}",
        auto_body
    );
    Ok(())
}

#[test]
fn issue_78_app_shell_mobile_drawer_displays_scrollable_side_nav_and_top_nav_fallback()
-> Result<(), String> {
    let source = r#"
import {mount, View} from 'nsh';
import {
  AppShell, Heading, SideNav, SideNavItem, Text, TopNav, TopNavHeading
} from 'astryx-nsh/native';

const items = [
  SideNavItem({label: 'Dashboard', isSelected: true}),
  SideNavItem({label: 'Settings'}),
  SideNavItem({label: 'Help'}),
  ...Array.from({length: 14}, (_, i) => SideNavItem({label: `Extra item ${i + 1}`}))
];

mount(() => View({
  style: {width: 730, height: 340},
  children: [
    AppShell({
      variant: 'surface',
      topNav: TopNav({label: 'Navigation', heading: TopNavHeading({heading: 'My App'})}),
      sideNav: SideNav({children: items}),
      children: [
        Heading({level: 2, children: 'Dashboard'}),
        Text({children: 'Welcome back.'})
      ]
    })
  ]
}));
"#;
    let mut app = start_with_viewport(source, 730., 340.)?;
    app.wait_for("role:button[Navigation menu]")?;
    app.press("role:button[Navigation menu]")?;
    app.wait_for("role:button[Close menu]")?;
    app.wait(Duration::from_millis(350))?;

    let close_btn = app
        .screen()
        .layout("role:button[Close menu]")?
        .expect("Close menu layout")
        .bounds;
    let nav = app
        .screen()
        .layout("label:Side navigation")?
        .expect("SideNav navigation layout")
        .bounds;
    let nav_id = app.screen().id("label:Side navigation")?;
    let nav_scrolls: Vec<_> = app
        .screen()
        .layout_nodes()
        .into_iter()
        .filter(|n| n.kind == ViewKind::Scroll && n.parent == nav_id)
        .collect();

    assert!(
        nav.size.height.0 >= 150.0,
        "SideNav inside mobile drawer collapsed; close={:?}, nav={:?}",
        close_btn,
        nav
    );
    let scroll_node = nav_scrolls
        .iter()
        .find(|n| n.bounds.size.height.0 >= 150.0)
        .unwrap_or_else(|| {
            panic!(
                "SideNav scroll container inside mobile drawer collapsed; scrolls={:?}",
                nav_scrolls
                    .iter()
                    .map(|n| (n.id, n.bounds, n.scroll.clone()))
                    .collect::<Vec<_>>()
            )
        });
    assert!(
        scroll_node
            .scroll
            .as_ref()
            .and_then(|s| s.content_size)
            .is_some_and(|c| c.height.0 > scroll_node.bounds.size.height.0),
        "SideNav scroll container should overflow and be scrollable when many items exist: {:?}",
        scroll_node
    );

    let help = app
        .screen()
        .layout("role:button[Help]")?
        .expect("Help SideNavItem layout");
    assert!(
        help.bounds.size.height.0 >= 28.0
            && !help.clipped
            && help.bounds.origin.y.0 >= close_btn.origin.y.0 + close_btn.size.height.0 - 1.0,
        "SideNavItem 'Help' should be visible and unclipped below Close menu; close={:?}, help={:?}",
        close_btn,
        help
    );

    // TopNav fallback when sideNav is omitted fills remaining drawer height and scrolls.
    let top_only_source = r#"
import {mount, View} from 'nsh';
import {AppShell, Text} from 'astryx-nsh/native';

const links = Array.from({length: 20}, (_, i) => Text({children: `Top link ${i + 1}`}));

mount(() => View({
  style: {width: 730, height: 340},
  children: [
    AppShell({
      topNav: View({style: {gap: 10}, children: links}),
      children: Text({children: 'Main body'})
    })
  ]
}));
"#;
    let mut top_app = start_with_viewport(top_only_source, 730., 340.)?;
    top_app.wait_for("role:button[Navigation menu]")?;
    top_app.press("role:button[Navigation menu]")?;
    top_app.wait_for("role:button[Close menu]")?;
    top_app.wait(Duration::from_millis(350))?;
    let top_close = top_app
        .screen()
        .layout("role:button[Close menu]")?
        .expect("top fallback Close menu")
        .bounds;
    let top_scrolls: Vec<_> = top_app
        .screen()
        .layout_nodes()
        .into_iter()
        .filter(|n| {
            n.kind == ViewKind::Scroll
                && n.bounds.size.width.0 <= 280.0
                && n.bounds.origin.y.0 >= top_close.origin.y.0 + top_close.size.height.0 - 2.0
        })
        .collect();
    assert!(
        top_scrolls.iter().any(|n| {
            n.bounds.size.height.0 >= 150.0
                && n.scroll
                    .as_ref()
                    .and_then(|s| s.content_size)
                    .is_some_and(|c| c.height.0 > n.bounds.size.height.0)
        }),
        "topNav fallback drawer container should fill remaining height and scroll when overflowing; scrolls={:?}",
        top_scrolls
            .iter()
            .map(|n| (n.id, n.bounds, n.scroll.clone()))
            .collect::<Vec<_>>()
    );

    // Desktop AppShell SideNav keeps its width and fills shell height.
    let desktop_source = r#"
import {mount, View} from 'nsh';
import {AppShell, SideNav, SideNavItem, Text} from 'astryx-nsh/native';

mount(() => View({
  style: {width: 1024, height: 400},
  children: [
    AppShell({
      sideNav: SideNav({
        children: [
          SideNavItem({label: 'Overview'}),
          SideNavItem({label: 'Billing'})
        ]
      }),
      children: Text({children: 'Desktop main'})
    })
  ]
}));
"#;
    let mut desktop = start_with_viewport(desktop_source, 1024., 400.)?;
    desktop.wait_for("Desktop main")?;
    let desktop_nav = desktop
        .screen()
        .layout("label:Side navigation")?
        .expect("desktop SideNav layout")
        .bounds;
    assert!(
        (desktop_nav.size.width.0 - 260.0).abs() <= 2.0 && desktop_nav.size.height.0 >= 300.0,
        "Desktop SideNav should keep 260pt width and fill AppShell height; got {:?}",
        desktop_nav
    );
    Ok(())
}

#[test]
fn issue_79_aspect_ratio_child_with_size_full_fills_ratio_box() -> Result<(), String> {
    let source = r#"
import {mount, View, Text} from 'nsh';
import {AspectRatio, Button, Overlay} from 'astryx-nsh/native';

mount(() => View({
  style: {width: 272, gap: 16},
  children: [
    AspectRatio({
      testID: 'ratio-box',
      ratio: 16 / 9,
      children: View({
        testID: 'ratio-child',
        class: 'size-full',
        children: Text({children: '16:9'})
      })
    }),
    Overlay({
      content: Button({label: 'Quick view', size: 'sm'}),
      children: AspectRatio({
        testID: 'overlay-ratio-box',
        ratio: 16 / 9,
        children: View({
          testID: 'overlay-ratio-child',
          class: 'size-full items-center justify-center',
          children: Text({children: 'Media preview'})
        })
      })
    }),
    AspectRatio({
      testID: 'centered-box',
      ratio: 2,
      fit: 'center',
      children: Text({testID: 'centered-label', children: 'Centered'})
    })
  ]
}));
"#;
    let mut app = start_with_viewport(source, 800., 600.)?;
    app.wait_for("16:9")?;
    app.wait_for("Media preview")?;
    app.wait(Duration::from_millis(50))?;

    let ratio_box = app
        .screen()
        .layout("id:ratio-box")?
        .expect("AspectRatio outer box")
        .bounds;
    let ratio_child = app
        .screen()
        .layout("id:ratio-child")?
        .expect("AspectRatio size-full child")
        .bounds;

    assert!(
        (ratio_box.size.width.0 - 272.0).abs() < 1.0
            && (ratio_box.size.height.0 - 153.0).abs() < 2.0,
        "Expected AspectRatio box ~272x153, got {:?}",
        ratio_box
    );
    assert!(
        (ratio_child.size.width.0 - ratio_box.size.width.0).abs() < 2.0
            && (ratio_child.size.height.0 - ratio_box.size.height.0).abs() < 2.0,
        "Expected size-full child to match AspectRatio box {:?}, got {:?}",
        ratio_box,
        ratio_child
    );

    let overlay_box = app
        .screen()
        .layout("id:overlay-ratio-box")?
        .expect("Overlay AspectRatio outer box")
        .bounds;
    let overlay_child = app
        .screen()
        .layout("id:overlay-ratio-child")?
        .expect("Overlay AspectRatio size-full child")
        .bounds;
    assert!(
        (overlay_child.size.height.0 - overlay_box.size.height.0).abs() < 2.0
            && overlay_child.size.height.0 >= 150.0,
        "Overlay AspectRatio child should match full 16:9 height: box={:?}, child={:?}",
        overlay_box,
        overlay_child
    );

    let centered_box = app
        .screen()
        .layout("id:centered-box")?
        .expect("centered AspectRatio box")
        .bounds;
    let centered_label = app
        .screen()
        .layout("id:centered-label")?
        .expect("centered AspectRatio label")
        .bounds;
    let box_center_y = centered_box.origin.y.0 + centered_box.size.height.0 / 2.0;
    let label_center_y = centered_label.origin.y.0 + centered_label.size.height.0 / 2.0;
    assert!(
        (box_center_y - label_center_y).abs() <= 4.0
            && centered_label.size.height.0 < centered_box.size.height.0 / 2.0,
        "fit='center' should center intrinsic child rather than stretching it: box={:?}, label={:?}",
        centered_box,
        centered_label
    );
    Ok(())
}

#[test]
fn issue_82_date_time_input_places_inputs_side_by_side_at_400px_and_wraps_when_narrow()
-> Result<(), String> {
    let source = r#"
import {mount, View} from 'nsh';
import {DateTimeInput, Stack} from 'astryx-nsh/native';

mount(() => View({
  style: {padding: 0, width: 400},
  children: [
    Stack({
      width: '100%',
      maxWidth: 400,
      children: [
        DateTimeInput({
          label: 'Meeting time',
          placeholder: 'Select a date',
          timePlaceholder: 'Select a time',
          value: '2026-04-15T14:30',
          timeOptionInterval: 30,
          hasClear: true
        })
      ]
    })
  ]
}));
"#;
    let mut app = start_with_viewport(source, 800., 600.)?;
    app.wait_for("Meeting time")?;

    let date_input = app
        .screen()
        .layout("label:Meeting time (Date)")?
        .expect("date input layout")
        .bounds;
    let time_input = app
        .screen()
        .layout("label:Meeting time (Time)")?
        .expect("time input layout")
        .bounds;
    let clear_btn = app
        .screen()
        .layout("role:button[Clear date and time]")?
        .expect("clear button layout")
        .bounds;

    assert!(
        (date_input.origin.y.0 - time_input.origin.y.0).abs() < 4.0,
        "At 400px width, date ({:?}) and time ({:?}) inputs should sit on the same horizontal row",
        date_input,
        time_input
    );
    assert!(
        time_input.origin.x.0 > date_input.origin.x.0 + date_input.size.width.0,
        "Time input ({:?}) should appear to the right of date input ({:?})",
        time_input,
        date_input
    );
    assert!(
        clear_btn.origin.x.0 + clear_btn.size.width.0 <= 400.0,
        "Time input clear button ({:?}) overflowed 400px container",
        clear_btn
    );

    // Narrow container (220px): inputs must still wrap onto two stacked lines.
    let narrow_source = r#"
import {mount, View} from 'nsh';
import {DateTimeInput} from 'astryx-nsh/native';

mount(() => View({
  style: {padding: 0, width: 220},
  children: [
    DateTimeInput({
      label: 'Meeting time',
      placeholder: 'Select a date',
      timePlaceholder: 'Select a time'
    })
  ]
}));
"#;
    let mut narrow = start_with_viewport(narrow_source, 800., 600.)?;
    narrow.wait_for("Meeting time")?;
    let narrow_date = narrow
        .screen()
        .layout("label:Meeting time (Date)")?
        .expect("narrow date input")
        .bounds;
    let narrow_time = narrow
        .screen()
        .layout("label:Meeting time (Time)")?
        .expect("narrow time input")
        .bounds;
    assert!(
        narrow_time.origin.y.0 > narrow_date.origin.y.0 + 16.0,
        "In a 220px narrow container, date ({:?}) and time ({:?}) should wrap onto two stacked rows",
        narrow_date,
        narrow_time
    );
    Ok(())
}

#[component]
fn RustLayoutEmptyPrefixScene() -> impl IntoElement {
    view().w(px(700.)).h(px(320.)).child(
        layout()
            .header(Some(NodeContent::new(|| {
                layout_header().children(Some(NodeContent::new(|| heading(3, "Title"))))
            })))
            .children(Some(NodeContent::List(vec![
                NodeContent::Text("".into()),
                NodeContent::new(|| {
                    layout_content()
                        .label(Some("Main body".into()))
                        .children(Some(NodeContent::new(|| {
                            let mut col = view().gap(px(8.));
                            for i in 1..=25 {
                                col = col.child(text(format!("Body line {i}")));
                            }
                            col
                        })))
                }),
            ])))
            .footer(Some(NodeContent::new(|| {
                layout_footer().children(Some(NodeContent::new(|| text("Footer bar"))))
            }))),
    )
}

#[component]
fn RustSingleIntrinsicLayoutScene() -> impl IntoElement {
    view().w(px(700.)).h(px(320.)).child(
        layout()
            .header(Some(NodeContent::element(
                layout_header().children(Some("Header".into())),
            )))
            .children(Some(NodeContent::element(
                view()
                    .role(AccessibilityRole::Region)
                    .label("rust-card")
                    .p(px(8.))
                    .child(text("Short child")),
            )))
            .footer(Some(NodeContent::element(
                layout_footer().children(Some("Footer".into())),
            ))),
    )
}

#[test]
fn blocking_1_layout_empty_string_prefix_and_rust_intrinsic_child_parity() -> Result<(), String> {
    let js_empty_prefix = r#"
import {mount, View} from 'nsh';
import {Heading, Layout, LayoutContent, LayoutFooter, LayoutHeader, Text} from 'astryx-nsh/native';

const lines = Array.from({length: 25}, (_, i) => Text({children: `Body line ${i + 1}`}));
const banner = "";

mount(() => View({
  style: {width: 700, height: 320},
  children: [
    Layout({
      header: LayoutHeader({children: Heading({level: 3, children: 'Title'})}),
      children: [
        banner && Text({children: banner}),
        LayoutContent({
          label: 'Main body',
          children: View({style: {gap: 8}, children: lines})
        })
      ],
      footer: LayoutFooter({children: Text({children: 'Footer bar'})})
    })
  ]
}));
"#;
    let mut js_app = start_with_viewport(js_empty_prefix, 800., 600.)?;
    js_app.wait_for("Footer bar")?;
    let js_body = js_app.screen().layout("label:Main body")?;

    let mut rust_app = start_rust::<RustLayoutEmptyPrefixScene>(800., 600.)?;
    rust_app.wait_for("Footer bar")?;
    let rust_body = rust_app.screen().layout("label:Main body")?;

    assert!(
        js_body
            .as_ref()
            .is_some_and(|l| l.bounds.size.height.0 >= 120.0)
            && rust_body
                .as_ref()
                .is_some_and(|l| l.bounds.size.height.0 >= 120.0),
        "Empty string prefix before LayoutContent must not collapse height: js={:?}, rust={:?}",
        js_body,
        rust_body
    );

    let js_intrinsic = r#"
import {mount, View, Text} from 'nsh';
import {Layout, LayoutFooter, LayoutHeader} from 'astryx-nsh/native';
mount(() => View({
  style: {width: 700, height: 320},
  children: [
    Layout({
      header: LayoutHeader({children: 'Header'}),
      children: View({testID: 'js-card', style: {padding: 8}, children: [Text({children: 'Short child'})]}),
      footer: LayoutFooter({children: 'Footer'})
    })
  ]
}));
"#;
    let mut js_single = start_with_viewport(js_intrinsic, 800., 600.)?;
    js_single.wait_for("Short child")?;
    let js_card = js_single
        .screen()
        .layout("id:js-card")?
        .expect("js-card layout")
        .bounds;

    let mut rust_single = start_rust::<RustSingleIntrinsicLayoutScene>(800., 600.)?;
    rust_single.wait_for("Short child")?;
    let rust_card = rust_single
        .screen()
        .layout("label:rust-card")?
        .expect("rust-card layout")
        .bounds;

    assert!(
        (rust_card.size.height.0 - js_card.size.height.0).abs() <= 4.0,
        "Rust single intrinsic Layout child must match JS height instead of stretching: rust={:?}, js={:?}",
        rust_card,
        js_card
    );
    Ok(())
}

#[test]
fn blocking_2_app_shell_multi_child_side_nav_stacks_vertically_desktop_and_mobile()
-> Result<(), String> {
    let heading_and_nav = r#"
import {mount, View} from 'nsh';
import {AppShell, Heading, SideNav, SideNavItem, Text} from 'astryx-nsh/native';

const items = Array.from({length: 12}, (_, i) => SideNavItem({label: `NavItem ${i + 1}`}));

mount(() => View({
  style: {width: 1024, height: 340},
  children: [
    AppShell({
      sideNav: [
        Heading({level: 4, children: 'Workspace'}),
        SideNav({children: items})
      ],
      children: Text({children: 'Main'})
    })
  ]
}));
"#;
    let mut desktop = start_with_viewport(heading_and_nav, 1024., 400.)?;
    desktop.wait_for("Workspace")?;
    let d_heading = desktop.screen().layout("text:Workspace")?.unwrap().bounds;
    let d_nav = desktop
        .screen()
        .layout("label:Side navigation")?
        .expect("desktop SideNav layout")
        .bounds;
    assert!(
        d_nav.origin.y.0 >= d_heading.origin.y.0 + d_heading.size.height.0 - 1.0
            && (d_nav.origin.x.0 - d_heading.origin.x.0).abs() <= 2.0
            && d_nav.size.height.0 >= 150.0,
        "Desktop multi-child sideNav should stack Heading above SideNav: heading={:?}, nav={:?}",
        d_heading,
        d_nav
    );

    let mut mobile = start_with_viewport(heading_and_nav, 730., 340.)?;
    mobile.wait_for("role:button[Navigation menu]")?;
    mobile.press("role:button[Navigation menu]")?;
    mobile.wait_for("role:button[Close menu]")?;
    mobile.wait(Duration::from_millis(350))?;
    let m_heading = mobile.screen().layout("text:Workspace")?.unwrap().bounds;
    let m_nav = mobile.screen().layout("label:Side navigation")?;
    let m_item1 = mobile.screen().layout("role:button[NavItem 1]")?;
    assert!(
        m_nav
            .as_ref()
            .is_some_and(|l| l.bounds.size.height.0 >= 120.0
                && l.bounds.origin.y.0 >= m_heading.origin.y.0 + m_heading.size.height.0 - 1.0)
            && m_item1.as_ref().is_some_and(|l| !l.clipped),
        "Mobile drawer multi-child sideNav should keep SideNav visible below Heading: heading={:?}, nav={:?}, item1={:?}",
        m_heading,
        m_nav,
        m_item1
    );

    let items_list = r#"
import {mount, View} from 'nsh';
import {AppShell, SideNavItem, Text, TopNav, TopNavHeading} from 'astryx-nsh/native';

mount(() => View({
  style: {width: 1024, height: 340},
  children: [
    AppShell({
      topNav: TopNav({heading: TopNavHeading({heading: 'App'})}),
      sideNav: [
        SideNavItem({label: 'Nav 1'}),
        SideNavItem({label: 'Nav 2'}),
        SideNavItem({label: 'Nav 3'}),
      ],
      children: Text({children: 'Main area'})
    })
  ]
}));
"#;
    let mut desktop_list = start_with_viewport(items_list, 1024., 340.)?;
    desktop_list.wait_for("Nav 2")?;
    let d1 = desktop_list
        .screen()
        .layout("role:button[Nav 1]")?
        .unwrap()
        .bounds;
    let d2 = desktop_list
        .screen()
        .layout("role:button[Nav 2]")?
        .unwrap()
        .bounds;
    assert!(
        d2.origin.y.0 >= d1.origin.y.0 + d1.size.height.0 - 1.0
            && (d2.origin.x.0 - d1.origin.x.0).abs() <= 2.0,
        "Desktop item-list sideNav must stack vertically: nav1={:?}, nav2={:?}",
        d1,
        d2
    );

    let mut mobile_list = start_with_viewport(items_list, 730., 340.)?;
    mobile_list.wait_for("role:button[Navigation menu]")?;
    mobile_list.press("role:button[Navigation menu]")?;
    mobile_list.wait_for("role:button[Close menu]")?;
    mobile_list.wait(Duration::from_millis(350))?;
    let m1 = mobile_list
        .screen()
        .layout("role:button[Nav 1]")?
        .unwrap()
        .bounds;
    let m2 = mobile_list
        .screen()
        .layout("role:button[Nav 2]")?
        .unwrap()
        .bounds;
    assert!(
        m2.origin.y.0 >= m1.origin.y.0 + m1.size.height.0 - 1.0
            && (m2.origin.y.0 - (m1.origin.y.0 + m1.size.height.0)) <= 16.0,
        "Mobile drawer item-list sideNav must stack without huge 1fr gap: nav1={:?}, nav2={:?}",
        m1,
        m2
    );
    Ok(())
}

#[test]
fn blocking_3_app_shell_mobile_drawer_fits_default_side_nav_and_clips_wider_nav()
-> Result<(), String> {
    let default_source = r#"
import {mount, View} from 'nsh';
import {AppShell, SideNav, SideNavItem, Text} from 'astryx-nsh/native';

mount(() => View({
  style: {width: 360, height: 480},
  children: [
    AppShell({
      sideNav: SideNav({
        children: [
          SideNavItem({
            label: 'Dashboard',
            endContent: Text({testID: 'end-badge', children: '99'})
          }),
          SideNavItem({label: 'Settings'})
        ]
      }),
      children: Text({children: 'Main'})
    })
  ]
}));
"#;
    let mut app = start_with_viewport(default_source, 360., 480.)?;
    app.wait_for("role:button[Navigation menu]")?;
    app.press("role:button[Navigation menu]")?;
    app.wait_for("role:button[Close menu]")?;
    app.wait(Duration::from_millis(350))?;

    let nav = app
        .screen()
        .layout("label:Side navigation")?
        .expect("default drawer SideNav");
    let badge = app
        .screen()
        .layout("id:end-badge")?
        .expect("endContent badge");
    let nav_right = nav.bounds.origin.x.0 + nav.bounds.size.width.0;
    assert!(
        nav_right <= 280.0 - 10.0 + 1.0 && !nav.clipped && !badge.clipped,
        "Default 260pt SideNav should fit cleanly inside the 280pt drawer without overflowing padding: nav={:?} (right={nav_right}), badge={:?}",
        nav,
        badge
    );

    let wide_source = r#"
import {mount, View} from 'nsh';
import {AppShell, SideNav, SideNavItem, Text} from 'astryx-nsh/native';

mount(() => View({
  style: {width: 300, height: 340},
  children: [
    AppShell({
      sideNav: SideNav({
        resizable: {defaultWidth: 320},
        children: [SideNavItem({label: 'Wide item'})]
      }),
      children: Text({children: 'Main'})
    })
  ]
}));
"#;
    let mut wide = start_with_viewport(wide_source, 300., 340.)?;
    wide.wait_for("role:button[Navigation menu]")?;
    wide.press("role:button[Navigation menu]")?;
    wide.wait_for("role:button[Close menu]")?;
    wide.wait(Duration::from_millis(350))?;

    let wide_nav = wide
        .screen()
        .layout("label:Side navigation")?
        .expect("wide drawer SideNav");
    let wide_right = wide_nav.bounds.origin.x.0 + wide_nav.bounds.size.width.0;
    assert!(
        wide_right <= 270.0 || wide_nav.clipped,
        "Wider SideNav must not paint unclipped beyond the 270pt (90% of 300pt) drawer sheet: nav={:?}",
        wide_nav
    );
    Ok(())
}

#[component]
fn RustAspectRatioIntrinsicScene() -> impl IntoElement {
    view()
        .w(px(272.))
        .gap(px(16.))
        .child(
            aspect_ratio()
                .test_id("r-plain-box")
                .ratio(16. / 9.)
                .children(Some(NodeContent::new(|| {
                    view()
                        .test_id("r-plain-child")
                        .p(px(8.))
                        .child(text("Rust plain"))
                }))),
        )
        .child(
            aspect_ratio()
                .test_id("r-btn-box")
                .ratio(16. / 9.)
                .children(Some(NodeContent::new(|| {
                    button("Rust Play").test_id("r-btn-child")
                }))),
        )
}

#[test]
fn blocking_4_aspect_ratio_multi_child_empty_prefix_and_rust_intrinsic_children()
-> Result<(), String> {
    let js_source = r#"
import {mount, View} from 'nsh';
import {AspectRatio, Text} from 'astryx-nsh/native';

mount(() => View({
  style: {width: 272, gap: 16},
  children: [
    AspectRatio({
      testID: 'multi-box',
      ratio: 16 / 9,
      children: [
        View({testID: 'm1', style: {height: 30}, children: Text({children: 'First'})}),
        View({testID: 'm2', style: {height: 30}, children: Text({children: 'Second'})})
      ]
    }),
    AspectRatio({
      testID: 'empty-prefix-box',
      ratio: 16 / 9,
      children: [
        "",
        View({testID: 'after-empty', class: 'size-full', children: Text({children: 'Full'})})
      ]
    })
  ]
}));
"#;
    let mut js_app = start_with_viewport(js_source, 800., 600.)?;
    js_app.wait_for("Full")?;
    js_app.wait(Duration::from_millis(50))?;
    let m1 = js_app.screen().layout("id:m1")?.unwrap().bounds;
    let m2 = js_app.screen().layout("id:m2")?.unwrap().bounds;
    let empty_box = js_app
        .screen()
        .layout("id:empty-prefix-box")?
        .unwrap()
        .bounds;
    let after_empty = js_app.screen().layout("id:after-empty")?.unwrap().bounds;

    let mut rust_app = start_rust::<RustAspectRatioIntrinsicScene>(800., 600.)?;
    rust_app.wait_for("Rust Play")?;
    rust_app.wait(Duration::from_millis(50))?;
    let r_plain_box = rust_app.screen().layout("id:r-plain-box")?.unwrap().bounds;
    let r_plain_child = rust_app
        .screen()
        .layout("id:r-plain-child")?
        .unwrap()
        .bounds;
    let r_btn_child = rust_app.screen().layout("id:r-btn-child")?.unwrap().bounds;

    let multi_gap = m2.origin.y.0 - (m1.origin.y.0 + m1.size.height.0);
    assert!(
        multi_gap <= 2.0
            && (after_empty.size.height.0 - empty_box.size.height.0).abs() <= 2.0
            && r_plain_child.size.height.0 < r_plain_box.size.height.0 / 2.0
            && r_btn_child.size.height.0 < r_plain_box.size.height.0 / 2.0,
        "AspectRatio broke multi-child, empty-string prefix, or Rust non-size-full children: multi_gap={multi_gap}pt (m1={:?}, m2={:?}) | after_empty={:?} vs box={:?} | rust_plain={:?} vs box={:?} | rust_btn={:?}",
        m1,
        m2,
        after_empty,
        empty_box,
        r_plain_child,
        r_plain_box,
        r_btn_child
    );
    Ok(())
}

#[test]
fn blocking_5_date_time_input_preserves_readable_time_input_unconstrained_and_at_342px()
-> Result<(), String> {
    let source = r#"
import {mount, View} from 'nsh';
import {DateTimeInput, Stack} from 'astryx-nsh/native';

mount(() => View({
  style: {width: 800, gap: 16},
  children: [
    View({
      style: {alignItems: 'flex-start'},
      children: [
        DateTimeInput({
          label: 'Unconstrained',
          value: '2026-04-15T14:30:45',
          hasSeconds: true,
          hourFormat: '12',
          timeOptionInterval: 30,
          hasClear: true,
          status: {type: 'error', message: 'Invalid'}
        })
      ]
    }),
    View({
      style: {width: 390, padding: 24},
      children: [
        Stack({
          width: '100%',
          maxWidth: 400,
          children: [
            DateTimeInput({
              label: 'Mobile390',
              value: '2026-04-15T14:30:45',
              hasSeconds: true,
              hourFormat: '12',
              timeOptionInterval: 30,
              hasClear: true,
              status: {type: 'error', message: 'Invalid'}
            })
          ]
        })
      ]
    })
  ]
}));
"#;
    let mut app = start_with_viewport(source, 800., 600.)?;
    app.wait_for("Mobile390")?;
    let u_date = app
        .screen()
        .layout("label:Unconstrained (Date)")?
        .unwrap()
        .bounds;
    let u_time = app
        .screen()
        .layout("label:Unconstrained (Time)")?
        .unwrap()
        .bounds;
    let m_date = app
        .screen()
        .layout("label:Mobile390 (Date)")?
        .unwrap()
        .bounds;
    let m_time = app
        .screen()
        .layout("label:Mobile390 (Time)")?
        .unwrap()
        .bounds;

    assert!(
        u_time.size.width.0 >= 70.0 && m_time.size.width.0 >= 70.0,
        "DateTimeInput crushed time <input> to unreadable width: unconstrained date={:?} time={:?} | mobile390(342px inner) date={:?} time={:?}",
        u_date,
        u_time,
        m_date,
        m_time
    );
    Ok(())
}

#[test]
fn incremental_blocking_1_app_shell_trailing_element_or_falsy_tsx_sibling_keeps_side_nav()
-> Result<(), String> {
    let with_footer = r#"
import {mount, View} from 'nsh';
import {AppShell, Button, SideNav, SideNavItem, Text} from 'astryx-nsh/native';

const items = Array.from({length: 12}, (_, i) => SideNavItem({label: `NavItem ${i + 1}`}));

mount(() => View({
  style: {width: 1024, height: 340},
  children: [
    AppShell({
      sideNav: [
        SideNav({children: items}),
        Button({label: 'Sign out'})
      ],
      children: Text({children: 'Main'})
    })
  ]
}));
"#;
    let mut desktop_footer = start_with_viewport(with_footer, 1024., 340.)?;
    desktop_footer.wait_for("Main")?;
    let df_nav = desktop_footer.screen().layout("label:Side navigation")?;
    let df_btn = desktop_footer.screen().layout("role:button[Sign out]")?;

    let mut mobile_footer = start_with_viewport(with_footer, 730., 340.)?;
    mobile_footer.wait_for("role:button[Navigation menu]")?;
    mobile_footer.press("role:button[Navigation menu]")?;
    mobile_footer.wait_for("role:button[Close menu]")?;
    mobile_footer.wait(Duration::from_millis(350))?;
    let mf_nav = mobile_footer.screen().layout("label:Side navigation")?;
    let mf_btn = mobile_footer.screen().layout("role:button[Sign out]")?;

    let tsx_falsy_trailing = r#"
import {mount, signal, View} from 'nsh';
import {AppShell, SideNav, SideNavItem, Text} from 'astryx-nsh/native';

const items = Array.from({length: 12}, (_, i) => SideNavItem({label: `NavItem ${i + 1}`}));

mount(() => {
  const showFooter = signal(false);
  return View({
    style: {width: 1024, height: 340},
    children: [
      AppShell({
        get sideNav() {
          return [
            SideNav({children: items}),
            () => showFooter() && Text({children: 'Footer'})
          ];
        },
        children: Text({children: 'Main'})
      })
    ]
  });
});
"#;
    let mut desktop_tsx = start_with_viewport(tsx_falsy_trailing, 1024., 340.)?;
    desktop_tsx.wait_for("Main")?;
    let dt_nav = desktop_tsx.screen().layout("label:Side navigation")?;

    let mut mobile_tsx = start_with_viewport(tsx_falsy_trailing, 730., 340.)?;
    mobile_tsx.wait_for("role:button[Navigation menu]")?;
    mobile_tsx.press("role:button[Navigation menu]")?;
    mobile_tsx.wait_for("role:button[Close menu]")?;
    mobile_tsx.wait(Duration::from_millis(350))?;
    let mt_nav = mobile_tsx.screen().layout("label:Side navigation")?;

    assert!(
        df_nav
            .as_ref()
            .is_some_and(|l| l.bounds.size.height.0 >= 150.0)
            && df_btn
                .as_ref()
                .is_some_and(|b| b.bounds.origin.y.0 >= 250.0)
            && mf_nav
                .as_ref()
                .is_some_and(|l| l.bounds.size.height.0 >= 120.0)
            && mf_btn
                .as_ref()
                .is_some_and(|b| b.bounds.origin.y.0 >= 200.0)
            && dt_nav
                .as_ref()
                .is_some_and(|l| l.bounds.size.height.0 >= 150.0)
            && mt_nav
                .as_ref()
                .is_some_and(|l| l.bounds.size.height.0 >= 120.0),
        "SideNav collapsed when followed by trailing element or falsy TSX sibling: \
         desktop[SideNav,Button] nav={df_nav:?} btn={df_btn:?} | \
         mobile[SideNav,Button] nav={mf_nav:?} btn={mf_btn:?} | \
         desktop[SideNav,()=>false] nav={dt_nav:?} | \
         mobile[SideNav,()=>false] nav={mt_nav:?}"
    );
    Ok(())
}

#[component]
fn RustMultiChildSideNavScene() -> impl IntoElement {
    view().w(px(1024.)).h(px(340.)).child(
        app_shell()
            .side_nav(Some(NodeContent::List(vec![
                NodeContent::new(|| heading(4, "Workspace")),
                NodeContent::new(|| {
                    let mut items = Vec::new();
                    for i in 1..=14 {
                        items.push(NodeContent::new(move || {
                            side_nav_item().label(format!("RustMultiNav {i}"))
                        }));
                    }
                    side_nav()
                        .collapsible(Some(SideNavCollapsible::Enabled(true)))
                        .footer(Some(NodeContent::new(|| text("NavFooterText"))))
                        .children(NodeContent::List(items))
                }),
            ])))
            .child(text("Main area")),
    )
}

#[test]
fn incremental_blocking_2_rust_app_shell_multi_child_side_nav_fits_remaining_height()
-> Result<(), String> {
    let mut desktop = start_rust::<RustMultiChildSideNavScene>(1024., 340.)?;
    desktop.wait_for("Workspace")?;
    let d_head = desktop.screen().layout("text:Workspace")?.unwrap().bounds;
    let d_nav = desktop
        .screen()
        .layout("label:Side navigation")?
        .unwrap()
        .bounds;
    let d_collapse = desktop
        .screen()
        .layout("role:button[Collapse navigation]")?
        .unwrap();

    let mut mobile = start_rust::<RustMultiChildSideNavScene>(730., 340.)?;
    mobile.wait_for("role:button[Navigation menu]")?;
    mobile.press("role:button[Navigation menu]")?;
    mobile.wait_for("role:button[Close menu]")?;
    mobile.wait(Duration::from_millis(350))?;
    let m_head = mobile.screen().layout("text:Workspace")?.unwrap().bounds;
    let m_nav = mobile.screen().layout("label:Side navigation")?.unwrap();
    let m_collapse = mobile
        .screen()
        .layout("role:button[Collapse navigation]")?
        .unwrap();

    let d_nav_bottom = d_nav.origin.y.0 + d_nav.size.height.0;
    let m_nav_bottom = m_nav.bounds.origin.y.0 + m_nav.bounds.size.height.0;
    assert!(
        d_nav_bottom <= 340.0 + 1.0
            && !m_nav.clipped
            && !m_collapse.clipped
            && m_nav_bottom <= 328.0 + 1.0,
        "Rust multi-child [Heading, SideNav] overflowed AppShell / drawer: \
         desktop head={d_head:?} nav={d_nav:?} (bottom={d_nav_bottom}) collapse={d_collapse:?} | \
         mobile head={m_head:?} nav={m_nav:?} (bottom={m_nav_bottom}) collapse={m_collapse:?}"
    );
    Ok(())
}

#[test]
fn single_owner_script_slot_preserves_reactive_tsx_siblings_in_layout_and_aspect_ratio()
-> Result<(), String> {
    let tsx_layout = r#"
import {mount, signal, View} from 'nsh';
import {Button, Heading, Layout, LayoutContent, LayoutFooter, LayoutHeader, Text} from 'astryx-nsh/native';

const lines = Array.from({length: 25}, (_, i) => Text({children: `Body line ${i + 1}`}));

mount(() => {
  const banner = signal("");
  return View({
    style: {width: 700, height: 360},
    children: [
      Button({label: 'Set banner', onClick: () => banner.set('Maintenance tonight')}),
      Layout({
        header: LayoutHeader({children: Heading({level: 3, children: 'Title'})}),
        get children() {
          return [
            () => banner() && Text({get children() { return banner(); }}),
            LayoutContent({
              label: 'Main body',
              children: View({style: {gap: 8}, children: lines})
            })
          ];
        },
        footer: LayoutFooter({children: Text({children: 'Footer bar'})})
      })
    ]
  });
});
"#;
    let mut l_app = start_with_viewport(tsx_layout, 800., 600.)?;
    l_app.wait_for("Footer bar")?;
    let before = l_app.screen().layout("label:Main body")?;
    assert!(
        before
            .as_ref()
            .is_some_and(|l| l.bounds.size.height.0 >= 150.0),
        "TSX reactive empty prefix collapsed LayoutContent: {before:?}"
    );
    l_app.press("role:button[Set banner]")?;
    l_app.wait_for("Maintenance tonight")?;
    let after = l_app.screen().layout("label:Main body")?;
    assert!(
        after
            .as_ref()
            .is_some_and(|l| l.bounds.size.height.0 >= 120.0),
        "TSX reactive non-empty sibling collapsed LayoutContent: before={before:?}, after={after:?}"
    );

    let tsx_aspect = r#"
import {mount, signal, View} from 'nsh';
import {AspectRatio, Text} from 'astryx-nsh/native';

mount(() => {
  const prefix = signal("");
  return View({
    style: {width: 272},
    children: [
      AspectRatio({
        testID: 'empty-prefix-box',
        ratio: 16 / 9,
        get children() {
          return [
            () => prefix(),
            View({testID: 'after-empty', class: 'size-full', children: Text({children: 'Full'})})
          ];
        }
      })
    ]
  });
});
"#;
    let mut ar_app = start_with_viewport(tsx_aspect, 800., 600.)?;
    ar_app.wait_for("Full")?;
    ar_app.wait(Duration::from_millis(50))?;
    let ar_box = ar_app
        .screen()
        .layout("id:empty-prefix-box")?
        .unwrap()
        .bounds;
    let ar_child = ar_app.screen().layout("id:after-empty")?.unwrap().bounds;
    assert!(
        (ar_child.size.height.0 - ar_box.size.height.0).abs() <= 2.0,
        "TSX reactive empty prefix collapsed AspectRatio size-full child: child={ar_child:?} vs box={ar_box:?}"
    );
    Ok(())
}

#[test]
fn auto_height_layout_content_and_standalone_side_nav_preserve_intrinsic_scroll_height()
-> Result<(), String> {
    let source = r#"
import {mount, View} from 'nsh';
import {Layout, LayoutContent, SideNav, SideNavItem, Text} from 'astryx-nsh/native';

mount(() => View({
  style: {width: 400, gap: 16},
  children: [
    Layout({
      height: 'auto',
      content: LayoutContent({
        label: 'Auto layout body',
        children: View({
          style: {gap: 4},
          children: [
            Text({children: 'Auto line 1'}),
            Text({children: 'Auto line 2'}),
            Text({children: 'Auto line 3'})
          ]
        })
      })
    }),
    SideNav({
      collapsible: true,
      children: [
        SideNavItem({label: 'Standalone nav 1'}),
        SideNavItem({label: 'Standalone nav 2'})
      ]
    })
  ]
}));
"#;
    let mut app = start_with_viewport(source, 500., 600.)?;
    app.wait_for("Standalone nav 2")?;
    let auto_body = app
        .screen()
        .layout("label:Auto layout body")?
        .expect("Auto layout body");
    let nav_item = app
        .screen()
        .layout("role:button[Standalone nav 2]")?
        .expect("Standalone nav 2");
    assert!(
        auto_body.bounds.size.height.0 >= 40.0
            && !auto_body.clipped
            && nav_item.bounds.size.height.0 >= 24.0
            && !nav_item.clipped,
        "Auto-height LayoutContent or standalone SideNav collapsed: auto_body={auto_body:?}, nav_item={nav_item:?}"
    );
    Ok(())
}
