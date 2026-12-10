#![cfg(not(target_arch = "wasm32"))]

#[path = "../docs/examples/app-shell/rust/example.rs"]
mod app_shell_rust_example;

use nsh_core::{
    MountItem, NodeId, ViewKind,
    geometry::{px, size},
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

type ViewStyles = Arc<Mutex<HashMap<NodeId, nsh_core::ViewStyle>>>;

fn attach_style_observer(app: &mut Headless) -> ViewStyles {
    let styles: ViewStyles = Arc::new(Mutex::new(HashMap::new()));
    let tracked = Arc::clone(&styles);
    app.observe(move |_step, batch| {
        let mut map = tracked.lock().unwrap();
        for item in &batch.items {
            match item {
                MountItem::ViewStyle { id, style } => {
                    map.insert(*id, (**style).clone());
                }
                MountItem::Delete { id } => {
                    map.remove(id);
                }
                _ => {}
            }
        }
    });
    styles
}

fn start_js(source: &str, dark: bool) -> Result<(Headless, ViewStyles), String> {
    let mut config = EngineConfig::new(Bundle::source(source.to_owned()));
    config.ui_sets = astryx_nsh::package_ui_sets();
    config.environment.os = Os::MacOs;
    config.environment.idiom = Idiom::Desktop;
    config.environment.color_scheme = if dark {
        ColorScheme::Dark
    } else {
        ColorScheme::Light
    };
    config.viewport = size(px(1024.), px(600.));
    let mut app = Headless::start(config).map_err(|error| error.to_string())?;
    let styles = attach_style_observer(&mut app);
    Ok((app, styles))
}

fn inspect_nav_chrome(
    app: &Headless,
    styles: &ViewStyles,
    selector: &str,
) -> Result<(Option<u32>, f32), String> {
    let id = app.screen().id(selector)?;
    let raw = styles.lock().unwrap().get(&id).cloned();
    Ok(match raw {
        Some(st) => (
            (st.background_color.0 != 0).then_some(st.background_color.0),
            st.borders.widths.bottom.0,
        ),
        None => (None, 0.0),
    })
}

#[test]
fn side_nav_item_hover_reacts_to_selection_and_disabled_changes() -> Result<(), String> {
    let source = r#"
import { mount, signal, View } from 'nsh';
import { SideNav, SideNavItem } from 'astryx-nsh/native';
mount(() => {
  const active = signal('Home');
  const locked = signal(true);
  return View({ style: { width: 320, height: 400 }, children: [
    SideNav({
      children: [
        SideNavItem({
          label: 'Home',
          icon: 'home',
          get isSelected() { return active() === 'Home'; },
          onClick: () => active.set('Home')
        }),
        SideNavItem({
          label: 'Reports',
          icon: 'chart',
          get isSelected() { return active() === 'Reports'; },
          onClick: () => active.set('Reports')
        }),
        SideNavItem({
          label: 'UnlockTarget',
          icon: 'users',
          get isDisabled() { return locked(); },
          onClick: () => {}
        }),
        SideNavItem({
          label: 'UnlockBtn',
          onClick: () => locked.set(false)
        })
      ]
    })
  ]});
});
"#;

    for (dark, expected_neutral, expected_hover) in [
        (false, Some(0x0000000f_u32), Some(0x0000000d_u32)),
        (true, Some(0xffffff1a_u32), Some(0xffffff0d_u32)),
    ] {
        let (mut app, _) = start_js(source, dark)?;
        app.wait_for("role:button[Home]")?;
        app.wait(Duration::from_millis(40))?;

        // Hover disabled item before unlocking: should stay transparent (None or 0).
        app.hover("role:button[UnlockTarget]")?;
        app.wait(Duration::from_millis(40))?;
        let locked_hover = app
            .screen()
            .view_style("role:button[UnlockTarget]")?
            .and_then(|s| s.background_color)
            .filter(|&c| c != 0);
        assert_eq!(locked_hover, None, "disabled SideNavItem must not paint hover bg");

        // Switch selection from Home -> Reports.
        app.press("role:button[Reports]")?;
        app.wait(Duration::from_millis(40))?;

        app.hover("role:button[Reports]")?;
        app.wait(Duration::from_millis(40))?;
        let reports_selected_hovered = app
            .screen()
            .view_style("role:button[Reports]")?
            .and_then(|s| s.background_color);
        assert_eq!(
            reports_selected_hovered, expected_neutral,
            "hovering newly selected item must preserve neutral bg (dark={dark})"
        );

        app.hover("role:button[Home]")?;
        app.wait(Duration::from_millis(40))?;
        let home_unselected_hovered = app
            .screen()
            .view_style("role:button[Home]")?
            .and_then(|s| s.background_color);
        assert_eq!(
            home_unselected_hovered, expected_hover,
            "hovering newly deselected item must paint hover bg (dark={dark})"
        );

        app.press("role:button[UnlockBtn]")?;
        app.wait(Duration::from_millis(40))?;
        app.hover("role:button[UnlockTarget]")?;
        app.wait(Duration::from_millis(40))?;
        let unlocked_hovered = app
            .screen()
            .view_style("role:button[UnlockTarget]")?
            .and_then(|s| s.background_color);
        assert_eq!(
            unlocked_hovered, expected_hover,
            "hovering newly enabled item must paint hover bg (dark={dark})"
        );
    }

    // Also verify the Rust AppShell example scene directly in dark mode.
    #[component]
    fn ExampleScene() -> impl IntoElement {
        app_shell_rust_example::scene()
    }
    let mut cfg = EngineConfig::new(windowed_root::<ExampleScene>());
    cfg.viewport = size(px(1024.), px(600.));
    cfg.environment.os = Os::MacOs;
    cfg.environment.idiom = Idiom::Desktop;
    cfg.environment.color_scheme = ColorScheme::Dark;
    let mut rust_app = Headless::start(cfg).map_err(|e| e.to_string())?;
    rust_app.wait_for("role:button[Home]")?;
    rust_app.press("role:button[Reports]")?;
    rust_app.wait(Duration::from_millis(40))?;
    rust_app.hover("role:button[Reports]")?;
    rust_app.wait(Duration::from_millis(40))?;
    assert_eq!(
        rust_app
            .screen()
            .view_style("role:button[Reports]")?
            .and_then(|s| s.background_color),
        Some(0xffffff1a)
    );
    rust_app.hover("role:button[Home]")?;
    rust_app.wait(Duration::from_millis(40))?;
    assert_eq!(
        rust_app
            .screen()
            .view_style("role:button[Home]")?
            .and_then(|s| s.background_color),
        Some(0xffffff0d)
    );
    Ok(())
}

#[test]
fn top_nav_only_inherits_shell_chrome_inside_app_shell_top_nav_slot() -> Result<(), String> {
    let source = r#"
import { mount, View } from 'nsh';
import { AppShell, Card, Dialog, SideNav, SideNavItem, TopNav, TopNavHeading } from 'astryx-nsh/native';
mount(() => View({ style: { width: 1024, height: 600 }, children: [
  TopNav({ label: 'OutsideTopNav', heading: TopNavHeading({ heading: 'Outside' }) }),
  AppShell({
    variant: 'wash',
    topNav: TopNav({ label: 'ShellHeaderTopNav', heading: TopNavHeading({ heading: 'Shell' }) }),
    sideNav: SideNav({ children: [SideNavItem({ label: 'Home', isSelected: true })] }),
    children: [
      TopNav({ label: 'MainContentTopNav', heading: TopNavHeading({ heading: 'Sub-page' }) }),
      Card({
        children: TopNav({ label: 'CardTopNav', heading: TopNavHeading({ heading: 'Card Nav' }) })
      }),
      Dialog({
        isOpen: true,
        onOpenChange: () => {},
        children: TopNav({ label: 'DialogTopNav', heading: TopNavHeading({ heading: 'Modal Nav' }) })
      })
    ]
  })
]}));
"#;

    for (dark, surface) in [(false, Some(0xffffffff_u32)), (true, Some(0x262626ff_u32))] {
        let (mut app, styles) = start_js(source, dark)?;
        for sel in [
            "role:navigation[OutsideTopNav]",
            "role:navigation[ShellHeaderTopNav]",
            "role:navigation[MainContentTopNav]",
            "role:navigation[CardTopNav]",
            "role:navigation[DialogTopNav]",
        ] {
            app.wait_for(sel)?;
        }

        // TopNav in AppShell.topNav inherits shell chrome and spans full width.
        assert_eq!(
            inspect_nav_chrome(&app, &styles, "role:navigation[ShellHeaderTopNav]")?,
            (None, 0.0),
            "TopNav in AppShell.topNav slot should omit standalone bg and bottom border (dark={dark})"
        );
        let shell_nav_bounds = app
            .screen()
            .layout("role:navigation[ShellHeaderTopNav]")?
            .expect("ShellHeaderTopNav layout")
            .bounds;
        assert!(
            shell_nav_bounds.size.width.0 >= 1000.0,
            "TopNav in AppShell.topNav should span shell width, got {:?}",
            shell_nav_bounds
        );

        // Standalone TopNav outside AppShell and inside main/Card/Dialog keeps surface + 1pt border.
        for sel in [
            "role:navigation[OutsideTopNav]",
            "role:navigation[MainContentTopNav]",
            "role:navigation[CardTopNav]",
            "role:navigation[DialogTopNav]",
        ] {
            assert_eq!(
                inspect_nav_chrome(&app, &styles, sel)?,
                (surface, 1.0),
                "Standalone TopNav {sel} must keep surface bg and 1pt bottom border (dark={dark})"
            );
        }
    }

    // Verify Rust API mirrors the exact same slot isolation.
    #[component]
    fn RustMainTopNav() -> impl IntoElement {
        astryx_nsh::app_shell()
            .variant(astryx_nsh::AppShellVariant::Wash)
            .top_nav(Some(astryx_nsh::NodeContent::new(|| {
                astryx_nsh::top_nav()
                    .label(Some("RustShellTopNav".into()))
                    .heading(Some(astryx_nsh::NodeContent::new(|| {
                        astryx_nsh::top_nav_heading().heading(Some("Shell".into()))
                    })))
            })))
            .child(
                astryx_nsh::top_nav()
                    .label(Some("RustMainTopNav".into()))
                    .heading(Some(astryx_nsh::NodeContent::new(|| {
                        astryx_nsh::top_nav_heading().heading(Some("Sub-page".into()))
                    }))),
            )
    }
    let mut cfg = EngineConfig::new(windowed_root::<RustMainTopNav>());
    cfg.viewport = size(px(1024.), px(600.));
    let mut rust_app = Headless::start(cfg).map_err(|e| e.to_string())?;
    let rust_styles = attach_style_observer(&mut rust_app);
    rust_app.wait_for("role:navigation[RustShellTopNav]")?;
    rust_app.wait_for("role:navigation[RustMainTopNav]")?;
    assert_eq!(
        inspect_nav_chrome(&rust_app, &rust_styles, "role:navigation[RustShellTopNav]")?,
        (None, 0.0)
    );
    assert_eq!(
        inspect_nav_chrome(&rust_app, &rust_styles, "role:navigation[RustMainTopNav]")?,
        (Some(0xffffffff), 1.0)
    );
    Ok(())
}

#[test]
fn side_nav_non_visible_header_adds_no_top_spacer() -> Result<(), String> {
    let source = r#"
import { mount, View } from 'nsh';
import { SideNav, SideNavItem } from 'astryx-nsh/native';
mount(() => View({ style: { width: 900, height: 400, flexDirection: 'row' }, children: [
  SideNav({
    children: [SideNavItem({ label: 'NoHeaderItem', icon: 'home' })]
  }),
  SideNav({
    header: false,
    children: [SideNavItem({ label: 'FalseHeaderItem', icon: 'home' })]
  }),
  SideNav({
    header: '',
    children: [SideNavItem({ label: 'EmptyHeaderItem', icon: 'home' })]
  })
]}));
"#;
    let (mut app, _) = start_js(source, false)?;
    app.wait_for("role:button[NoHeaderItem]")?;
    let y_none = app
        .screen()
        .layout("role:button[NoHeaderItem]")?
        .expect("NoHeaderItem")
        .bounds
        .origin
        .y
        .0;
    let y_false = app
        .screen()
        .layout("role:button[FalseHeaderItem]")?
        .expect("FalseHeaderItem")
        .bounds
        .origin
        .y
        .0;
    let y_empty = app
        .screen()
        .layout("role:button[EmptyHeaderItem]")?
        .expect("EmptyHeaderItem")
        .bounds
        .origin
        .y
        .0;

    assert_eq!((y_false, y_empty), (y_none, y_none));
    Ok(())
}

#[test]
fn side_nav_heading_preserves_typography_when_linked() -> Result<(), String> {
    let source = r#"
import { mount, View } from 'nsh';
import { SideNavHeading } from 'astryx-nsh/native';
mount(() => View({ style: { width: 400, height: 400 }, children: [
  SideNavHeading({ heading: 'PlainHeading', superheading: 'PlainSuper', subheading: 'PlainSub' }),
  SideNavHeading({
    heading: 'LinkedHeading',
    headingHref: '/',
    superheading: 'LinkedSuper',
    superheadingHref: '/top',
    subheading: 'LinkedSub',
    subheadingHref: '/org'
  })
]}));
"#;
    let (mut app, _) = start_js(source, false)?;
    app.wait_for("text:PlainHeading")?;
    app.wait_for("text:LinkedHeading")?;

    let plain_h = app.screen().span_style("text:PlainHeading")?;
    let linked_h = app.screen().span_style("text:LinkedHeading")?;
    let plain_sup = app.screen().span_style("text:PlainSuper")?;
    let linked_sup = app.screen().span_style("text:LinkedSuper")?;
    let plain_sub = app.screen().span_style("text:PlainSub")?;
    let linked_sub = app.screen().span_style("text:LinkedSub")?;

    assert_eq!(linked_h.font_size, plain_h.font_size);
    assert_eq!(linked_h.font_weight, plain_h.font_weight);
    assert_eq!(linked_sup.font_size, plain_sup.font_size);
    assert_eq!(linked_sub.font_size, plain_sub.font_size);
    Ok(())
}

#[test]
fn side_nav_heading_icon_centers_with_items_in_collapsed_rail() -> Result<(), String> {
    let source = r#"
import { mount, View } from 'nsh';
import { Icon, NavIcon, SideNav, SideNavHeading, SideNavItem } from 'astryx-nsh/native';
mount(() => View({ style: { width: 200, height: 400, flexDirection: 'row', gap: 20 }, children: [
  SideNav({
    collapsible: { defaultIsCollapsed: true, hasButton: false },
    header: SideNavHeading({
      heading: 'Brand',
      icon: NavIcon({ testID: 'rail-nav-icon', icon: Icon({ icon: 'box' }) })
    }),
    children: [SideNavItem({ label: 'Home1', icon: 'home', isSelected: true })]
  }),
  SideNav({
    collapsible: { defaultIsCollapsed: true, hasButton: false },
    header: SideNavHeading({
      heading: 'Brand 2',
      icon: View({ testID: 'rail-plain-icon', children: [Icon({ icon: 'box' })] })
    }),
    children: [SideNavItem({ label: 'Home2', icon: 'home', isSelected: true })]
  })
]}));
"#;
    let (mut app, _) = start_js(source, false)?;
    app.wait_for("id:rail-nav-icon")?;
    app.wait_for("id:rail-plain-icon")?;

    let nodes = app.screen().layout_nodes();
    let find_canvas_center_x = |button_sel: &str| -> Result<f32, String> {
        let btn_id = app.screen().id(button_sel)?;
        let canvas = nodes
            .iter()
            .find(|n| {
                if n.kind != ViewKind::Canvas {
                    return false;
                }
                let mut cur = Some(n.id);
                while let Some(id) = cur {
                    if id == btn_id {
                        return true;
                    }
                    cur = nodes
                        .iter()
                        .find(|c| c.id == id)
                        .map(|c| c.parent)
                        .filter(|&p| p != id && p != 0);
                }
                false
            })
            .expect("SideNavItem icon canvas");
        Ok(canvas.bounds.origin.x.0 + canvas.bounds.size.width.0 / 2.0)
    };

    let nav_icon = app.screen().layout("id:rail-nav-icon")?.unwrap().bounds;
    let nav_icon_center = nav_icon.origin.x.0 + nav_icon.size.width.0 / 2.0;
    let item1_center = find_canvas_center_x("role:button[Home1]")?;
    assert!(
        (nav_icon_center - item1_center).abs() <= 0.5,
        "NavIcon center ({nav_icon_center}) should align with SideNavItem icon center ({item1_center})"
    );

    let plain_icon = app.screen().layout("id:rail-plain-icon")?.unwrap().bounds;
    let plain_icon_center = plain_icon.origin.x.0 + plain_icon.size.width.0 / 2.0;
    let item2_center = find_canvas_center_x("role:button[Home2]")?;
    assert!(
        (plain_icon_center - item2_center).abs() <= 0.5,
        "Plain Icon center ({plain_icon_center}) should align with SideNavItem icon center ({item2_center})"
    );
    Ok(())
}
