#![cfg(not(target_arch = "wasm32"))]

use nsh_core::ViewKind;
use nsh_core::geometry::{Size, px};
use nsh_core::platform::{Idiom, Os};
use nsh_engine::{Bundle, EngineConfig};
use nsh_testing::Headless;
use std::time::Duration;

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
