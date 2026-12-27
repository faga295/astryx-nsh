#![cfg(not(target_arch = "wasm32"))]

use nsh_core::{
    AccessibilityCurrent, AccessibilityRole, MountItem, NodeId, ViewStyle,
    geometry::{px, size},
    platform::{ColorScheme, Idiom, Os},
};
use nsh_engine::{Bundle, EngineConfig};
use nsh_testing::Headless;
use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
    time::Duration,
};

type StyleMap = Arc<Mutex<HashMap<NodeId, ViewStyle>>>;

fn start_js(source: &str, dark: bool, viewport: (f32, f32)) -> Result<(Headless, StyleMap), String> {
    let mut config = EngineConfig::new(Bundle::source(source.to_owned()));
    config.ui_sets = astryx_nsh::package_ui_sets();
    config.environment.os = Os::MacOs;
    config.environment.idiom = Idiom::Desktop;
    config.environment.color_scheme = if dark {
        ColorScheme::Dark
    } else {
        ColorScheme::Light
    };
    config.viewport = size(px(viewport.0), px(viewport.1));
    let mut app = Headless::start(config).map_err(|e| e.to_string())?;
    let styles: StyleMap = Arc::new(Mutex::new(HashMap::new()));
    let captured = Arc::clone(&styles);
    app.observe(move |_, batch| {
        let mut map = captured.lock().unwrap();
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
    Ok((app, styles))
}

#[test]
fn breadcrumbs_auto_current_supporting_color_menu_trigger_and_rtl() -> Result<(), String> {
    let source = r#"
import { mount, View } from 'nsh';
import { Breadcrumbs, BreadcrumbItem, InternationalizationProvider } from 'astryx-nsh/native';
mount(() => View({ style: { padding: 16, gap: 12 }, children: [
  Breadcrumbs({
    label: 'Primary trail',
    children: [
      BreadcrumbItem({ href: '#home', children: 'Home' }),
      BreadcrumbItem({
        menu: [{ label: 'Docs' }, { label: 'Guides' }],
        children: 'Section'
      }),
      BreadcrumbItem({ children: 'Current Page' }),
    ]
  }),
  Breadcrumbs({
    label: 'Supporting trail',
    variant: 'supporting',
    children: [
      BreadcrumbItem({ href: '#root', children: 'Root' }),
      BreadcrumbItem({ children: 'Leaf' }),
    ]
  }),
  InternationalizationProvider({
    direction: 'rtl',
    children: Breadcrumbs({
      label: 'RTL trail',
      children: [
        BreadcrumbItem({ href: '#a', children: 'Start' }),
        BreadcrumbItem({ children: 'End' }),
      ]
    })
  })
]}));
"#;
    let (mut app, _) = start_js(source, false, (800., 400.))?;
    app.wait_for("role:navigation[Primary trail]")?;
    app.wait_for("role:button[Section]")?;
    let auto_current = app.screen().accessibility_state("role:text[Current Page]")?;
    assert_eq!(auto_current.current, Some(AccessibilityCurrent::Page));
    let supporting_current = app.screen().accessibility_state("role:text[Leaf]")?;
    assert_eq!(supporting_current.current, Some(AccessibilityCurrent::Page));

    // Menu trigger opens dropdown menu with items
    app.press("role:button[Section]")?;
    app.wait_for("role:menuitem[Docs]")?;
    app.press_key("escape")?;
    app.wait_for_gone("role:menuitem[Docs]", Duration::from_secs(2))?;
    Ok(())
}

#[test]
fn outline_renders_sliding_indicator_and_updates_active_state() -> Result<(), String> {
    let source = r#"
import { mount, signal, View } from 'nsh';
import { Outline } from 'astryx-nsh/native';
mount(() => {
  const active = signal('intro');
  return View({ style: { width: 260, padding: 12 }, children: [
    Outline({
      items: [
        { id: 'intro', label: 'Introduction', level: 2 },
        { id: 'theme', label: 'Theming', level: 2 },
        { id: 'tokens', label: 'Design Tokens', level: 3 },
      ],
      get activeId() { return active(); },
      onActiveIdChange: (id) => active.set(id),
    })
  ]});
});
"#;
    let (mut app, _) = start_js(source, false, (400., 400.))?;
    app.wait_for("role:link[Introduction]")?;
    let ind_before = app
        .screen()
        .layout("id:outline-indicator")?
        .expect("outline sliding indicator")
        .bounds;
    assert!((ind_before.size.width.0 - 2.0).abs() <= 0.5);
    assert!(ind_before.size.height.0 >= 30.0);

    app.press("role:link[Theming]")?;
    app.wait(Duration::from_millis(120))?;
    let theming_state = app.screen().accessibility_state("role:link[Theming]")?;
    assert_eq!(theming_state.current, Some(AccessibilityCurrent::Location));
    Ok(())
}

#[test]
fn pagination_pages_aria_current_href_and_dots_parity() -> Result<(), String> {
    let source = r#"
import { mount, signal, View, Text } from 'nsh';
import { Pagination } from 'astryx-nsh/native';
mount(() => {
  const page = signal(2);
  return View({ style: { padding: 16, gap: 16 }, children: [
    Pagination({
      label: 'Pages pager',
      variant: 'pages',
      get page() { return page(); },
      totalPages: 5,
      getPageHref: (p) => `#page-${p}`,
      onChange: (p) => page.set(p),
    }),
    Pagination({
      label: 'Dots pager',
      variant: 'dots',
      get page() { return page(); },
      totalPages: 4,
      onChange: (p) => page.set(p),
    }),
    Text({ get children() { return `Page=${page()}`; } }),
  ]});
});
"#;
    let (mut app, _) = start_js(source, false, (800., 400.))?;
    app.wait_for("Page=2")?;
    // Page number buttons with getPageHref render as links and active page has aria-current="page"
    app.wait_for("role:link[Go to page 2]")?;
    let active_state = app.screen().accessibility_state("role:link[Go to page 2]")?;
    assert_eq!(active_state.current, Some(AccessibilityCurrent::Page));

    // Dots variant responds to press and updates page
    app.press("role:radio[Go to page 3]")?;
    app.wait_for("Page=3")?;
    let active3 = app.screen().accessibility_state("role:link[Go to page 3]")?;
    assert_eq!(active3.current, Some(AccessibilityCurrent::Page));
    Ok(())
}

#[test]
fn stepper_clickable_disabled_focus_aria_current_and_on_track_layout() -> Result<(), String> {
    let source = r#"
import { mount, signal, View, Text } from 'nsh';
import { Stepper, Step } from 'astryx-nsh/native';
mount(() => {
  const active = signal(1);
  return View({ style: { width: 640, padding: 16, gap: 24 }, children: [
    Stepper({
      label: 'On-track checkout',
      indicatorPosition: 'on-track',
      get activeStep() { return active(); },
      onStepClick: (idx) => active.set(idx),
      children: [
        Step({ step: 0, label: 'Account' }),
        Step({ step: 1, label: 'Payment' }),
        Step({ step: 2, label: 'Locked', isDisabled: true }),
      ]
    }),
    Text({ get children() { return `Active=${active()}`; } }),
  ]});
});
"#;
    let (mut app, _) = start_js(source, false, (700., 400.))?;
    app.wait_for("Active=1")?;
    // Active step button exposes aria-current="step"
    let step1_state = app
        .screen()
        .accessibility_state("role:button[Payment, current]")?;
    assert_eq!(step1_state.current, Some(AccessibilityCurrent::Step));
    // Disabled step retains role="button" and stays focusable without activating
    app.wait_for("role:button[Locked]")?;
    app.press("role:button[Locked]")?;
    app.wait_for("Active=1")?;
    // Clicking enabled step advances/changes active step
    app.press("role:button[Account, completed]")?;
    app.wait_for("Active=0")?;
    Ok(())
}

#[test]
fn context_menu_non_button_wrapper_size_prop_and_dropdown_indicators_and_disabled_nav()
-> Result<(), String> {
    let source = r#"
import { mount, signal, View, Text } from 'nsh';
import {
  ContextMenu,
  DropdownMenu,
  DropdownMenuCheckboxItem,
  DropdownMenuGroup,
  DropdownMenuItem,
  DropdownMenuRadioGroup,
  DropdownMenuRadioItem,
  DropdownMenuSubMenu,
} from 'astryx-nsh/native';
mount(() => {
  const checked = signal(true);
  const radio = signal('compact');
  const picked = signal('none');
  return View({ style: { padding: 16, gap: 16 }, children: [
    ContextMenu({
      size: 'lg',
      label: 'Sized context',
      items: [
        { label: 'First', onClick: () => picked.set('First') },
        { label: 'DisabledRow', isDisabled: true, onClick: () => picked.set('DisabledRow') },
        { label: 'Second', onClick: () => picked.set('Second') },
      ],
      children: View({
        testID: 'cm-box',
        style: { width: 200, height: 60 },
        children: Text({ children: 'Right click box' }),
      }),
    }),
    DropdownMenu({
      button: { label: 'Rich menu' },
      children: [
        DropdownMenuGroup({
          title: 'Display',
          children: [
            DropdownMenuCheckboxItem({
              label: 'Show grid',
              get value() { return checked(); },
              onChange: (v) => checked.set(v),
            }),
            DropdownMenuRadioGroup({
              label: 'Density',
              get value() { return radio(); },
              onChange: (v) => radio.set(v),
              children: [
                DropdownMenuRadioItem({ value: 'compact', label: 'Compact' }),
                DropdownMenuRadioItem({ value: 'spacious', label: 'Spacious' }),
              ],
            }),
            DropdownMenuSubMenu({
              label: 'Loading sub',
              hasSpinner: true,
              children: [DropdownMenuItem({ label: 'Child' })],
            }),
          ],
        }),
      ],
    }),
    Text({ get children() { return `Picked=${picked()} Checked=${checked()} Radio=${radio()}`; } }),
  ]});
});
"#;
    let (mut app, _) = start_js(source, false, (800., 500.))?;
    app.wait_for("Right click box")?;
    // ContextMenu trigger wrapper must NOT expose role="button"
    assert!(
        !app.screen().shows("role:button[Right click box]"),
        "ContextMenu trigger wrapper must use Group role, not Button"
    );
    assert_eq!(
        app.screen()
            .accessibility(Some("role:group"))?
            .and_then(|a| a.role),
        Some(AccessibilityRole::Group),
        "ContextMenu trigger wrapper must expose Group role"
    );

    // ContextMenu size="lg" produces 36pt min-height rows and reaches disabled row on arrow-down
    app.right_click("id:cm-box")?;
    app.wait_for("role:menuitem[First]")?;
    let row_bounds = app.screen().layout("role:menuitem[First]")?.unwrap().bounds;
    assert!(
        row_bounds.size.height.0 >= 35.0,
        "ContextMenu size='lg' should render >=36pt rows, got {:?}",
        row_bounds
    );
    app.press_key("down")?; // First
    app.press_key("down")?; // DisabledRow (focused, not activated)
    app.press_key("return")?;
    app.wait_for("Picked=none Checked=true Radio=compact")?;
    app.press_key("down")?; // Second
    app.press_key("return")?;
    app.wait_for("Picked=Second Checked=true Radio=compact")?;

    // DropdownMenu renders CheckboxIndicator / RadioIndicator / Spinner (no raw Unicode ✓ / ● / ◌)
    app.press("role:button[Rich menu]")?;
    app.wait_for("role:menuitemcheckbox[Show grid]")?;
    app.wait_for("role:menuitemradio[Compact]")?;
    assert!(!app.screen().shows("✓"), "checkbox item must not render raw ✓");
    assert!(!app.screen().shows("●"), "radio item must not render raw ●");
    assert!(!app.screen().shows("◌"), "loading submenu must not render raw ◌");
    app.press_key("escape")?;
    Ok(())
}

#[test]
fn side_nav_natural_height_8px_padding_hidden_section_and_collapsible_default()
-> Result<(), String> {
    let source = r#"
import { mount, View } from 'nsh';
import { SideNav, SideNavSection, SideNavItem, SideNavHeading, NavHeadingMenu, NavHeadingMenuItem } from 'astryx-nsh/native';
mount(() => View({ style: { width: 400, height: 600 }, children: [
  SideNav({
    header: SideNavHeading({
      heading: 'Acme Platform',
      menu: NavHeadingMenu({
        children: [NavHeadingMenuItem({ label: 'Switch org' })]
      })
    }),
    footer: SideNavSection({
      title: 'Support',
      isHeaderHidden: true,
      children: [SideNavItem({ label: 'Help Center', icon: 'help' })]
    }),
    children: [
      SideNavSection({
        title: 'Main',
        children: [
          SideNavItem({
            label: 'Projects',
            icon: 'folder',
            children: [SideNavItem({ label: 'Alpha' })]
          })
        ]
      })
    ]
  })
]}));
"#;
    let (mut app, _) = start_js(source, false, (500., 640.))?;
    app.wait_for("role:navigation[Side navigation]")?;
    let nav_bounds = app
        .screen()
        .layout("role:navigation[Side navigation]")?
        .unwrap()
        .bounds;
    assert!(
        nav_bounds.size.height.0 < 400.0,
        "Standalone SideNav should size naturally instead of stretching to 600pt parent: {:?}",
        nav_bounds
    );
    let item_bounds = app
        .screen()
        .layout("role:button[Projects]")?
        .unwrap()
        .bounds;
    assert!(
        (item_bounds.size.width.0 - 244.0).abs() <= 2.0,
        "8px SideNav container padding should yield 244pt item width, got {:?}",
        item_bounds
    );
    // isHeaderHidden keeps 'Support' in a 1x1 visually-hidden header node in the tree
    let hidden_header = app
        .screen()
        .layout("role:header[Support]")?
        .expect("visually-hidden Support header should remain mounted")
        .bounds;
    assert!(
        hidden_header.size.width.0 <= 1.5 && hidden_header.size.height.0 <= 1.5,
        "visually-hidden Support header should be 1x1, got {:?}",
        hidden_header
    );
    // SideNavItem with children is collapsible by default (clicking toggles Alpha)
    app.wait_for("role:button[Alpha]")?;
    app.press("role:button[Projects]")?;
    app.wait(Duration::from_millis(360))?;
    assert!(
        !app.screen().shows("role:button[Alpha]"),
        "SideNavItem with children should collapse by default when clicked"
    );
    // SideNavHeading exposes separate menu trigger button
    app.press("role:button[Acme Platform, Open menu]")?;
    app.wait_for("role:menuitem[Switch org]")?;
    app.press_key("escape")?;
    app.wait_for_gone("role:menuitem[Switch org]", Duration::from_secs(2))?;
    Ok(())
}

#[test]
fn tab_list_keyboard_and_top_nav_mega_menu_escape_and_featured_card() -> Result<(), String> {
    let source = r#"
import { mount, signal, View, Text } from 'nsh';
import {
  TabList,
  Tab,
  TopNav,
  TopNavHeading,
  TopNavItem,
  TopNavMenu,
  TopNavMegaMenu,
  TopNavMegaMenuItem,
  TopNavMegaMenuFeaturedCard,
} from 'astryx-nsh/native';
mount(() => {
  const tab = signal('home');
  const chosen = signal('none');
  return View({ style: { width: 800, padding: 16, gap: 20 }, children: [
    TabList({
      label: 'Primary tabs',
      get value() { return tab(); },
      onChange: (v) => tab.set(v),
      hasDivider: true,
      children: [
        Tab({ value: 'home', label: 'Home' }),
        Tab({ value: 'projects', label: 'Projects' }),
        Tab({ value: 'settings', label: 'Settings' }),
      ]
    }),
    TopNav({
      label: 'Site nav',
      heading: TopNavHeading({ heading: 'DevTools' }),
      startContent: [
        TopNavItem({ label: 'Overview', isSelected: true }),
        TopNavMenu({
          label: 'Tools',
          items: [
            { title: 'CLI', description: 'Command line', href: '#cli', onClick: () => chosen.set('CLI') },
            { title: 'SDK', description: 'Libraries', onClick: () => chosen.set('SDK') },
          ]
        }),
        TopNavMegaMenu({
          label: 'Products',
          items: [
            TopNavMegaMenuItem({ title: 'Deploy', description: 'Ship fast', href: '#deploy', onClick: () => chosen.set('Deploy') }),
            TopNavMegaMenuItem({ title: 'Docs', description: 'Read guides', onClick: () => chosen.set('Docs') }),
          ],
          featured: TopNavMegaMenuFeaturedCard({
            title: 'v2.0 Release',
            description: 'Faster builds',
            linkLabel: 'Explore the release',
            linkHref: '#release',
          })
        })
      ]
    }),
    Text({ get children() { return `Tab=${tab()} Chosen=${chosen()}`; } }),
  ]});
});
"#;
    let (mut app, _) = start_js(source, false, (900., 600.))?;
    app.wait_for("Tab=home Chosen=none")?;

    // TopNavItem selected exposes aria-current="page"
    let overview_state = app.screen().accessibility_state("role:button[Overview]")?;
    assert_eq!(overview_state.current, Some(AccessibilityCurrent::Page));

    // Clicking Projects tab focuses it so ArrowRight moves focus to Settings and Return selects it
    app.press("role:button[Projects]")?;
    app.wait_for("Tab=projects Chosen=none")?;
    app.press_key("right")?;
    app.press_key("return")?;
    app.wait_for("Tab=settings Chosen=none")?;

    // Issue #108: Clicking Products opens mega menu; pressing Escape closes it immediately
    app.press("role:button[Products]")?;
    app.wait_for("v2.0 Release")?;
    assert!(app.screen().shows("→"), "Featured card link should include trailing arrow");
    app.press_key("escape")?;
    app.wait_for_gone("v2.0 Release", Duration::from_secs(2))?;

    // Reopen mega menu and verify clicking Featured Card CTA closes mega menu
    app.press("role:button[Products]")?;
    app.wait_for("role:link[Explore the release]")?;
    app.press("role:link[Explore the release]")?;
    app.wait_for_gone("v2.0 Release", Duration::from_secs(2))?;

    // TopNavMenu: Escape closes, and href item invokes onClick + closes menu
    app.press("role:button[Tools]")?;
    app.wait_for("role:menu[Tools]")?;
    app.press_key("escape")?;
    app.wait_for_gone("role:menu[Tools]", Duration::from_secs(2))?;

    app.press("role:button[Tools]")?;
    app.wait_for("role:menuitem[CLI]")?;
    app.press("role:menuitem[CLI]")?;
    app.wait_for("Tab=settings Chosen=CLI")?;
    app.wait_for_gone("role:menu[Tools]", Duration::from_secs(2))?;

    Ok(())
}

#[test]
fn stage2_pagination_as_get_page_href_no_loop_and_dots_continuous_arrows() -> Result<(), String> {
    let source = r#"
import { mount, signal, View, Text } from 'nsh';
import { Pagination } from 'astryx-nsh/native';

function CustomLink(props) {
  return View({
    testID: `custom:${String(props.href)}`,
    role: 'link',
    label: `custom:${String(props.href)}`,
    children: [Text({ children: `custom(${String(props.href)}):${String(props.children ?? '')}` })]
  });
}

mount(() => {
  const pagesPage = signal(1);
  const dotsPage = signal(1);
  const disabled = signal(false);
  return View({
    style: { padding: 16, gap: 16 },
    children: [
      Pagination({
        label: 'Custom href pagination',
        variant: 'pages',
        get page() { return pagesPage(); },
        totalPages: 4,
        get isDisabled() { return disabled(); },
        getPageHref: (p) => `/items?page=${p}`,
        as: CustomLink,
        onChange: (p) => pagesPage.set(p)
      }),
      Pagination({
        label: 'Dots nav',
        variant: 'dots',
        get page() { return dotsPage(); },
        totalPages: 4,
        onChange: (p) => dotsPage.set(p)
      }),
      Text({ get children() { return `Dots=${dotsPage()}`; } }),
    ]
  });
});
"#;
    let (mut app, _) = start_js(source, false, (640., 400.))?;
    // CustomLink mounts cleanly without infinite loop
    app.wait_for("id:custom:/items?page=2")?;
    assert!(
        app.screen()
            .texts()
            .iter()
            .any(|t| t.starts_with("custom(/items?page=2):")),
        "Pagination custom link must receive href=/items?page=2, got: {:?}",
        app.screen().texts()
    );
    // Dots variant keeps radio items mounted across continuous ArrowRight presses
    app.press("role:radio[Go to page 1]")?;
    app.press_key("right")?;
    app.wait_for("Dots=2")?;
    app.press_key("right")?;
    app.wait_for("Dots=3")?;
    Ok(())
}

#[test]
fn stage2_top_nav_mobile_drawer_shows_items_and_no_duplicate_toggle() -> Result<(), String> {
    let source = r#"
import { mount, View } from 'nsh';
import { AppShell, MobileNav, TopNav, TopNavHeading, TopNavItem } from 'astryx-nsh/native';

mount(() => View({
  style: { width: 375, height: 600 },
  children: [
    AppShell({
      topNav: TopNav({
        label: 'ShellTopNav',
        heading: TopNavHeading({ heading: 'Brand' }),
        children: [TopNavItem({ label: 'Pricing', href: '/pricing' })]
      }),
      children: View({})
    }),
    MobileNav({
      isOpen: false,
      header: 'Standalone',
      children: TopNav({
        label: 'StandaloneDrawerTopNav',
        startContent: [TopNavItem({ label: 'Billing', href: '/billing' })]
      })
    })
  ]
}));
"#;
    let (mut app, _) = start_js(source, false, (375., 600.))?;
    app.wait_for("role:navigation[ShellTopNav]")?;
    // AppShell already renders "Navigation menu"; TopNav MobileBar must not render a duplicate "Open navigation" toggle
    assert!(
        !app.screen().shows("role:button[Open navigation]"),
        "TopNav MobileBar must not duplicate AppShell's mobile toggle button"
    );
    app.press("role:button[Navigation menu]")?;
    app.wait_for("role:button[Close menu]")?;
    // Opening AppShell mobile drawer renders TopNav in Drawer mode so Pricing is visible
    app.wait_for("role:link[Pricing]")?;
    Ok(())
}

#[test]
fn stage2_side_nav_rail_width_and_single_owner_link_provider() -> Result<(), String> {
    let source = r#"
import { mount, signal, View, Text } from 'nsh';
import { LinkProvider, SideNav, SideNavItem, TabList, Tab } from 'astryx-nsh/native';

function RouterLink(props) {
  return View({
    testID: `router:${String(props.href)}`,
    role: 'link',
    label: `router:${String(props.href)}`,
    style: { width: '100%' },
    children: [Text({ children: `router(${String(props.href)}):${String(props.children ?? '')}` })]
  });
}

mount(() => {
  const tab = signal('docs');
  return View({
    style: { width: 640, padding: 12, gap: 12 },
    children: [
      LinkProvider({
        component: RouterLink,
        children: [
          SideNav({
            collapsible: { isCollapsed: true },
            children: SideNavItem({
              label: 'Projects',
              icon: 'box',
              href: '/projects',
              children: SideNavItem({ label: 'Alpha', icon: 'home' })
            })
          }),
          SideNav({
            children: SideNavItem({ label: 'Dashboard', icon: 'home', href: '/dashboard' })
          }),
          TabList({
            get value() { return tab(); },
            onChange: (next) => tab.set(next),
            children: [
              Tab({ value: 'docs', label: 'Docs', href: '/docs' }),
              Tab({ value: 'api', label: 'API', href: '/api' })
            ]
          })
        ]
      })
    ]
  });
});
"#;
    let (mut app, _) = start_js(source, false, (680., 520.))?;
    app.wait_for("id:router:/projects")?;
    let rail_item = app
        .screen()
        .layout("id:router:/projects")?
        .expect("rail routed SideNavItem must mount");
    assert!(
        rail_item.bounds.size.width.0 >= 28.0,
        "48px collapsed rail SideNavItem with children must NOT be crushed to 0px, got {:?}",
        rail_item.bounds
    );
    let expanded_item = app
        .screen()
        .layout("id:router:/dashboard")?
        .expect("expanded routed SideNavItem must mount");
    assert!(
        expanded_item.bounds.size.width.0 >= 180.0,
        "expanded routed SideNavItem must keep flex_1 width, got {:?}",
        expanded_item.bounds
    );
    // Tab under LinkProvider uses custom RouterLink with single link role
    app.wait_for("id:router:/docs")?;
    assert!(
        !app.screen().shows("role:link[Docs]"),
        "Tab routed through LinkProvider must not render a nested inner role:link"
    );
    Ok(())
}

#[test]
fn stage2_top_nav_menu_does_not_hijack_external_input_typing() -> Result<(), String> {
    let source = r#"
import { mount, signal, View, Text } from 'nsh';
import { TextInput, TopNav, TopNavMenu } from 'astryx-nsh/native';

mount(() => {
  const query = signal('');
  return View({
    style: { width: 640, padding: 12, gap: 12 },
    children: [
      TopNav({
        startContent: TopNavMenu({
          label: 'Tools',
          items: [
            { title: 'Alpha', description: 'First tool' },
            { title: 'Beta', description: 'Second tool' }
          ]
        })
      }),
      TextInput({
        label: 'Search box',
        get value() { return query(); },
        onChange: (v) => query.set(v)
      }),
      Text({ get children() { return `Query=${query()}`; } })
    ]
  });
});
"#;
    let (mut app, _) = start_js(source, false, (680., 400.))?;
    app.wait_for("role:button[Tools]")?;
    app.press("role:button[Tools]")?;
    app.wait_for("role:menu[Tools]")?;
    // Focus external TextInput while TopNavMenu is open and type 'a' (matches 'Alpha')
    app.type_text("role:textbox[Search box]", "a")?;
    app.wait_for("Query=a")?;
    Ok(())
}

#[test]
fn stage4_p0_1_custom_link_provider_no_native_prop_error() -> Result<(), String> {
    let source = r#"
import { mount, View, Text, signal } from 'nsh';
import {
  LinkProvider, Link, TopNav, TopNavHeading, TopNavMegaMenu,
  TopNavMegaMenuItem, TopNavMegaMenuFeaturedCard, Breadcrumbs, BreadcrumbItem
} from 'astryx-nsh/native';

function RouterLink(props) {
  return Link({
    as: 'a',
    href: props.href,
    label: props.label,
    onClick: props.onClick,
    children: props.children
  });
}

mount(() => {
  return View({
    style: { width: 900, height: 600, padding: 12, gap: 12 },
    children: [
      LinkProvider({
        component: RouterLink,
        children: [
          TopNav({
            heading: TopNavHeading({ heading: 'BrandHome', headingHref: '/home' }),
            startContent: TopNavMegaMenu({
              label: 'Products',
              items: TopNavMegaMenuItem({
                title: 'DeployService',
                description: 'Ship fast',
                href: '/deploy'
              }),
              featured: TopNavMegaMenuFeaturedCard({
                title: 'New release',
                description: 'Latest updates',
                linkLabel: 'ExploreCTA',
                linkHref: '/explore'
              })
            })
          }),
          Breadcrumbs({
            children: [
              BreadcrumbItem({ href: '/root', children: 'RootCrumb' }),
              BreadcrumbItem({ children: 'LeafCrumb' })
            ]
          }),
          Text({ children: 'ALIVE' })
        ]
      })
    ]
  });
});
"#;
    let (mut app, _) = start_js(source, false, (920., 620.))?;
    app.wait_for("ALIVE")?;
    app.wait_for("BrandHome")?;
    app.wait_for("RootCrumb")?;
    app.press("role:button[Products]")?;
    app.wait_for("DeployService")?;
    app.wait_for("ExploreCTA")?;
    Ok(())
}

#[test]
fn stage4_p1_1_custom_link_provider_pagination_tab_sidenav_topnav() -> Result<(), String> {
    let source = r#"
import { mount, View, Text, signal } from 'nsh';
import {
  LinkProvider, Link, Pagination, TabList, Tab, SideNav, SideNavItem, TopNav, TopNavItem
} from 'astryx-nsh/native';

mount(() => {
  const page = signal(1);
  const tab = signal('docs');
  const routed = signal('');
  function RouterLink(props) {
    return Link({
      as: 'a',
      href: props.href,
      label: props.label,
      onClick: (ev) => {
        routed.set(String(props.href ?? ''));
        if (props.onClick) props.onClick(ev);
      },
      children: props.children
    });
  }
  return View({
    style: { width: 820, height: 640, padding: 12, gap: 12 },
    children: [
      LinkProvider({
        component: RouterLink,
        children: [
          Pagination({
            variant: 'pages',
            get page() { return page(); },
            totalPages: 4,
            getPageHref: (p) => `/items?page=${p}`,
            onChange: (p) => page.set(p)
          }),
          TabList({
            get value() { return tab(); },
            onChange: (v) => tab.set(v),
            children: [
              Tab({ value: 'docs', label: 'Docs', href: '/docs' }),
              Tab({ value: 'api', label: 'API', href: '/api' })
            ]
          }),
          TopNav({
            startContent: TopNavItem({
              label: 'SettingsHidden',
              icon: 'settings',
              isIconOnly: true,
              isSelected: true,
              href: '/settings'
            })
          }),
          SideNav({
            collapsible: { isCollapsed: true },
            children: SideNavItem({
              label: 'Projects',
              icon: 'box',
              href: '/projects'
            })
          }),
          Text({ get children() { return `Page=${page()} Tab=${tab()} Routed=${routed()}`; } })
        ]
      })
    ]
  });
});
"#;
    let (mut app, _) = start_js(source, false, (840., 660.))?;
    app.wait_for("Page=1 Tab=docs Routed=")?;
    app.wait_for("role:link[Go to page 2]")?;
    // 1) Pagination: clicking custom link fires BOTH router AND Pagination onChange
    app.press("role:link[Go to page 2]")?;
    app.wait_for("Page=2 Tab=docs Routed=/items?page=2")?;
    // 2) TabList: clicking custom link fires BOTH router AND TabList onChange; ArrowLeft roves focus back to Docs
    app.press("role:link[API]")?;
    app.wait_for("Page=2 Tab=api Routed=/api")?;
    app.press_key("left")?;
    app.press_key("enter")?;
    app.wait_for("Page=2 Tab=docs Routed=/docs")?;
    // 3) TopNavItem isIconOnly must NOT render hidden label text visibly
    let texts = app.screen().texts().join(" | ");
    assert!(
        !texts.contains("SettingsHidden"),
        "isIconOnly TopNavItem under LinkProvider must not leak hidden label text, got: {texts}"
    );
    // 4) Collapsed 48px rail SideNavItem with standard <Link as="a"> router must NOT collapse to 0x0
    let rail_link = app
        .screen()
        .layout("role:link[Projects]")?
        .expect("standard Link router inside 48px rail SideNavItem must have non-zero bounds");
    assert!(
        rail_link.bounds.size.width.0 >= 24.0 && rail_link.bounds.size.height.0 >= 20.0,
        "48px rail SideNavItem custom link must cover icon tile, got {:?}",
        rail_link.bounds
    );
    Ok(())
}

#[test]
fn stage4_p1_2_collapsed_side_nav_flyout_renders_no_icon_and_closes_on_select() -> Result<(), String> {
    let source = r#"
import { mount, View, Text, signal } from 'nsh';
import { SideNav, SideNavItem } from 'astryx-nsh/native';

mount(() => {
  const picked = signal('none');
  return View({
    style: { width: 640, height: 420, padding: 12, gap: 12 },
    children: [
      SideNav({
        collapsible: { isCollapsed: true },
        children: SideNavItem({
          label: 'Projects',
          icon: 'box',
          children: [
            SideNavItem({ label: 'AlphaNoIcon', onClick: () => picked.set('AlphaNoIcon') }),
            SideNavItem({ label: 'BetaWithIcon', icon: 'home', onClick: () => picked.set('BetaWithIcon') })
          ]
        })
      }),
      Text({ get children() { return `Picked=${picked()}`; } })
    ]
  });
});
"#;
    let (mut app, _) = start_js(source, false, (680., 440.))?;
    app.wait_for("Picked=none")?;
    app.press("role:button[Projects]")?;
    // Both no-icon and with-icon children must appear with full text labels inside the flyout
    app.wait_for("AlphaNoIcon")?;
    app.wait_for("BetaWithIcon")?;
    // Clicking a child inside the flyout must fire onClick AND close the flyout
    app.press("role:button[AlphaNoIcon]")?;
    app.wait_for("Picked=AlphaNoIcon")?;
    app.wait_for_gone("AlphaNoIcon", Duration::from_secs(2))?;
    Ok(())
}

#[test]
fn stage4_p1_3_app_shell_top_nav_with_side_nav_and_disabled_mobile_nav() -> Result<(), String> {
    // (a) TopNav + SideNav at 375px: opening mobile drawer must keep TopNav heading & endContent in header
    let top_plus_side = r#"
import { mount, View, Text } from 'nsh';
import { AppShell, TopNav, TopNavHeading, SideNav, SideNavItem, Button } from 'astryx-nsh/native';

mount(() => AppShell({
  topNav: TopNav({
    heading: TopNavHeading({ heading: 'BrandLogo' }),
    endContent: Button({ label: 'ProfileBtn' })
  }),
  sideNav: SideNav({
    children: SideNavItem({ label: 'DrawerSideItem', icon: 'home' })
  }),
  children: Text({ children: 'MainBody' })
}));
"#;
    let (mut app, _) = start_js(top_plus_side, false, (375., 680.))?;
    app.wait_for("BrandLogo")?;
    app.wait_for("ProfileBtn")?;
    app.press("role:button[Navigation menu]")?;
    app.wait_for("DrawerSideItem")?;
    assert!(
        app.screen().shows("BrandLogo") && app.screen().shows("ProfileBtn"),
        "TopNav heading & endContent must stay visible in header when AppShell drawer shows SideNav"
    );

    // (b) AppShell mobileNav=false at 375px: TopNav startContent must stay visible (not hidden in MobileBar)
    let mobile_disabled = r#"
import { mount, Text } from 'nsh';
import { AppShell, TopNav, TopNavItem } from 'astryx-nsh/native';

mount(() => AppShell({
  mobileNav: false,
  topNav: TopNav({
    startContent: TopNavItem({ label: 'StartNavItem' })
  }),
  children: Text({ children: 'MainBody' })
}));
"#;
    let (mut app2, _) = start_js(mobile_disabled, false, (375., 680.))?;
    app2.wait_for("MainBody")?;
    assert!(
        app2.screen().shows("StartNavItem"),
        "TopNav startContent must stay visible when AppShell mobileNav is disabled"
    );
    Ok(())
}

#[test]
fn stage4_p1_4_heading_keyboard_open_focus_escape_and_hover_confirm() -> Result<(), String> {
    let source = r#"
import { mount, View, Text, signal } from 'nsh';
import { SideNav, SideNavHeading, NavHeadingMenu, NavHeadingMenuItem } from 'astryx-nsh/native';

mount(() => {
  const picked = signal('none');
  return View({
    style: { width: 640, height: 480, padding: 12, gap: 12 },
    children: [
      SideNav({
        header: SideNavHeading({
          get heading() { return picked() === 'none' ? 'Acme Platform' : picked(); },
          headingHref: '/acme',
          menu: NavHeadingMenu({
            children: [
              NavHeadingMenuItem({ label: 'Switch org', onClick: () => picked.set('Org') }),
              NavHeadingMenuItem({ label: 'Manage billing', onClick: () => picked.set('Billing') })
            ]
          })
        }),
        children: View({})
      }),
      View({ testID: 'outside-area', style: { width: 120, height: 60 }, children: [
        Text({ get children() { return `Picked=${picked()}`; } })
      ]})
    ]
  });
});
"#;
    let (mut app, _) = start_js(source, false, (680., 500.))?;
    app.wait_for("role:button[Acme Platform, Open menu]")?;

    // 1) Keyboard open via Tab -> Enter -> first menu item receives focus -> Down + Enter picks 'Billing'
    // First Tab lands on heading link '/acme', second Tab lands on 'Acme Platform, Open menu'
    app.press_key("tab")?;
    app.press_key("tab")?;
    app.press_key("enter")?;
    app.wait_for("Switch org")?;
    app.wait(Duration::from_millis(40))?;
    app.press_key("down")?;
    app.press_key("enter")?;
    app.wait_for("Picked=Billing")?;
    app.wait_for_gone("Switch org", Duration::from_secs(2))?;
    app.wait(Duration::from_millis(40))?;
    app.press_key("enter")?;
    app.wait_for("Switch org")?;
    app.press_key("escape")?;
    app.wait_for_gone("Switch org", Duration::from_secs(2))?;
    app.wait(Duration::from_millis(40))?;

    // 2) Click open -> Escape closes AND restores focus to Open menu trigger
    app.press("role:button[Billing, Open menu]")?;
    app.wait_for("Switch org")?;
    app.wait(Duration::from_millis(40))?;
    app.press_key("escape")?;
    app.wait_for_gone("Switch org", Duration::from_secs(2))?;
    app.wait(Duration::from_millis(40))?;
    // Pressing Enter immediately verifies focus was restored to the remounted trigger!
    app.press_key("enter")?;
    app.wait_for("Switch org")?;
    app.press_key("escape")?;
    app.wait_for_gone("Switch org", Duration::from_secs(2))?;

    // 3) Hover open -> click replica header promotes to click-pinned (stays open after mouse leave!)
    app.wait(Duration::from_millis(100))?;
    app.hover("id:outside-area")?;
    app.hover("role:button[Billing, Open menu]")?;
    app.wait_for("Switch org")?;
    app.press("role:button[Billing, Close menu]")?;
    app.hover("id:outside-area")?;
    app.wait(Duration::from_millis(320))?;
    assert!(
        app.screen().shows("Switch org"),
        "Clicking SideNavHeading replica after hover-open must promote to click-pinned and stay open"
    );
    // Second replica click dismisses it
    app.press("role:button[Billing, Close menu]")?;
    app.wait_for_gone("Switch org", Duration::from_secs(2))?;
    Ok(())
}

#[test]
fn stage4_p1_5_top_nav_menu_drawer_tab_reachable_and_shrinking_items_tab_stop() -> Result<(), String> {
    // (a) Drawer mode: all TopNavMenu items must be Tab-reachable
    let drawer_src = r#"
import { mount, View, Text, signal } from 'nsh';
import { MobileNav, TopNav, TopNavMenu } from 'astryx-nsh/native';

mount(() => {
  const picked = signal('none');
  return View({
    style: { width: 420, height: 520 },
    children: [
      MobileNav({
        isOpen: true,
        children: TopNav({
          startContent: TopNavMenu({
            label: 'DrawerTools',
            items: [
              { title: 'ToolA', onClick: () => picked.set('ToolA') },
              { title: 'ToolB', onClick: () => picked.set('ToolB') }
            ]
          })
        })
      }),
      Text({ get children() { return `DrawerPicked=${picked()}`; } })
    ]
  });
});
"#;
    let (mut app, _) = start_js(drawer_src, false, (420., 520.))?;
    app.wait_for("role:button[DrawerTools]")?;
    // MobileNav focuses its close button on open; Tab lands on DrawerTools, Enter expands it,
    // then Tab -> ToolA -> Tab -> ToolB -> Enter activates ToolB!
    app.press_key("tab")?; // DrawerTools
    app.press_key("enter")?;
    app.wait_for("ToolB")?;
    app.press_key("tab")?; // ToolA
    app.press_key("tab")?; // ToolB
    app.press_key("enter")?;
    app.wait_for("DrawerPicked=ToolB")?;

    // (b) Desktop overlay mode: live-shrinking items below focused_idx while open must keep a valid Tab stop
    let shrink_src = r#"
import { mount, View, Text, signal } from 'nsh';
import { TopNav, TopNavMenu } from 'astryx-nsh/native';

mount(() => {
  const shrunk = signal(false);
  const picked = signal('none');
  return View({
    style: { width: 640, height: 400, padding: 12, gap: 12 },
    children: [
      TopNav({
        startContent: TopNavMenu({
          label: 'Tools',
          onOpenChange: (open) => {
            if (open && !shrunk()) {
              setTimeout(() => shrunk.set(true), 200);
            }
          },
          get items() {
            const base = [
              { title: 'One', onClick: () => picked.set('One') },
              { title: 'Two', onClick: () => picked.set('Two') }
            ];
            return shrunk() ? base : [...base, { title: 'Three', onClick: () => picked.set('Three') }];
          }
        })
      }),
      Text({ get children() { return `Picked=${picked()} Shrunk=${shrunk()}`; } })
    ]
  });
});
"#;
    let (mut app2, _) = start_js(shrink_src, false, (640., 400.))?;
    app2.wait_for("role:button[Tools]")?;
    app2.press_key("tab")?; // Tools
    app2.press_key("enter")?; // keyboard open -> focuses 'One'
    app2.wait_for("Three")?;
    app2.press_key("end")?; // focused_idx = 2 ('Three')
    app2.wait_for("Picked=none Shrunk=true")?;
    // While menu stays open after live shrink from 3 -> 2 items, Tab must reach the clamped stop ('Two')
    app2.press_key("tab")?; // Tools
    app2.press_key("tab")?; // clamped stop inside open menu ('Two')
    app2.press_key("enter")?;
    app2.wait_for("Picked=Two Shrunk=true")?;
    Ok(())
}

#[test]
fn stage4_p2_1_pagination_pages_preserves_focus_and_dots_single_fire() -> Result<(), String> {
    let source = r#"
import { mount, View, Text, signal } from 'nsh';
import { Button, Pagination } from 'astryx-nsh/native';

mount(() => {
  const topClicks = signal(0);
  const pagesPage = signal(1);
  const dotsPage = signal(1);
  const dotsCalls = signal(0);
  return View({
    style: { width: 640, height: 400, padding: 12, gap: 12 },
    children: [
      Button({ label: 'TopBtn', onClick: () => topClicks.set(topClicks() + 1) }),
      Pagination({
        variant: 'pages',
        get page() { return pagesPage(); },
        totalPages: 5,
        onChange: (p) => pagesPage.set(p)
      }),
      Pagination({
        variant: 'dots',
        get page() { return dotsPage(); },
        totalPages: 5,
        onChange: (p) => {
          dotsCalls.set(dotsCalls() + 1);
          setTimeout(() => dotsPage.set(p), 20);
        }
      }),
      Text({ get children() { return `Pages=${pagesPage()} Top=${topClicks()} Dots=${dotsPage()} Calls=${dotsCalls()}`; } })
    ]
  });
});
"#;
    let (mut app, _) = start_js(source, false, (640., 400.))?;
    app.wait_for("Pages=1 Top=0 Dots=1 Calls=0")?;

    // 1) Pages variant keeps focus on page 2 button after Enter -> Tab moves to page 3, NOT TopBtn
    // Tab order: TopBtn -> Previous (disabled, focusable) -> Go to page 1 -> Go to page 2
    app.press_key("tab")?; // TopBtn
    app.press_key("tab")?; // Previous (disabled, focusable)
    app.press_key("tab")?; // Go to page 1
    app.press_key("tab")?; // Go to page 2
    app.press_key("enter")?;
    app.wait_for("Pages=2 Top=0 Dots=1 Calls=0")?;
    app.press_key("tab")?;
    app.press_key("enter")?;
    app.wait_for("Pages=3 Top=0 Dots=1 Calls=0")?;

    // 2) Dots variant with async controlled page fires onChange ONCE on single click
    app.press("role:radio[Go to page 3]")?;
    app.wait_for("Pages=3 Top=0 Dots=3 Calls=1")?;
    app.wait(Duration::from_millis(80))?;
    assert!(
        app.screen().shows("Pages=3 Top=0 Dots=3 Calls=1"),
        "Async controlled Dots click must fire onChange exactly once, got: {:?}",
        app.screen().texts()
    );
    Ok(())
}

#[test]
fn stage4_s3_1_nav_heading_menu_yields_focus_on_item_focus_move_and_restores_on_select()
-> Result<(), String> {
    let side_src = r#"
import { mount, View, Text, signal } from 'nsh';
import { SideNav, SideNavHeading, NavHeadingMenu, NavHeadingMenuItem, TextInput } from 'astryx-nsh/native';

mount(() => {
  const heading = signal('OrgA');
  const showInput = signal(false);
  const focusLog = signal('');
  return View({
    style: { width: 480, height: 520, padding: 12, gap: 12 },
    children: [
      SideNav({
        header: SideNavHeading({
          get heading() { return heading(); },
          menu: NavHeadingMenu({
            children: [
              NavHeadingMenuItem({ label: 'OpenInput', onClick: () => showInput.set(true) }),
              NavHeadingMenuItem({ label: 'Rename', onClick: () => heading.set('OrgB') })
            ]
          })
        })
      }),
      View({
        get children() {
          return showInput()
            ? TextInput({
                label: 'NewOrg',
                hasAutoFocus: true,
                onFocus: () => focusLog.set(focusLog() + '+'),
                onBlur: () => focusLog.set(focusLog() + '-')
              })
            : null;
        }
      }),
      Text({ get children() { return `Side=${heading()} Input=${showInput()} Focus=${focusLog()}`; } })
    ]
  });
});
"#;

    let top_src = r#"
import { mount, View, Text, signal } from 'nsh';
import { TopNav, TopNavHeading, NavHeadingMenu, NavHeadingMenuItem, TextInput } from 'astryx-nsh/native';

mount(() => {
  const heading = signal('BrandA');
  const showInput = signal(false);
  const focusLog = signal('');
  return View({
    style: { width: 640, height: 420, padding: 12, gap: 12 },
    children: [
      TopNav({
        heading: TopNavHeading({
          get heading() { return heading(); },
          menu: NavHeadingMenu({
            children: [
              NavHeadingMenuItem({ label: 'OpenInput', onClick: () => showInput.set(true) }),
              NavHeadingMenuItem({ label: 'Rename', onClick: () => heading.set('BrandB') })
            ]
          })
        })
      }),
      View({
        get children() {
          return showInput()
            ? TextInput({
                label: 'NewBrand',
                hasAutoFocus: true,
                onFocus: () => focusLog.set(focusLog() + '+'),
                onBlur: () => focusLog.set(focusLog() + '-')
              })
            : null;
        }
      }),
      Text({ get children() { return `Top=${heading()} Input=${showInput()} Focus=${focusLog()}`; } })
    ]
  });
});
"#;

    let cases = [
        ("SideNavHeading", side_src, "OrgA", "OrgB", "Side"),
        ("TopNavHeading", top_src, "BrandA", "BrandB", "Top"),
    ];

    for (name, src, initial, renamed, prefix) in cases {
        let (mut app, _) = start_js(src, false, (640., 520.))?;
        let open_btn = format!("role:button[{initial}, Open menu]");
        app.wait_for(&open_btn)?;

        // 1) Selecting an item whose onClick mounts an autoFocus input keeps focus on that input
        //    and does not steal focus back to the heading trigger after exit delay.
        app.press(&open_btn)?;
        app.wait_for("role:menuitem[OpenInput]")?;
        app.press_key("enter")?;
        app.wait_for(&format!("{prefix}={initial} Input=true Focus=+"))?;
        app.wait(Duration::from_millis(200))?;
        assert!(
            app.screen().shows(&format!("{prefix}={initial} Input=true Focus=+")),
            "{name}: focus must stay on autoFocus input without blurring back to trigger, got: {:?}",
            app.screen().texts()
        );
        app.press_key("enter")?;
        app.wait(Duration::from_millis(80))?;
        assert!(
            !app.screen().shows("role:menuitem[OpenInput]"),
            "{name}: focus must stay on autoFocus input instead of returning to trigger"
        );

        // 2) Pressing Escape restores focus immediately to the heading trigger (Enter reopens).
        app.press(&open_btn)?;
        app.wait_for("role:menuitem[OpenInput]")?;
        app.press_key("escape")?;
        app.wait_for_gone("role:menuitem[OpenInput]", Duration::from_secs(2))?;
        app.press_key("enter")?;
        app.wait_for("role:menuitem[OpenInput]")?;

        // 3) Selecting an item that updates heading without moving focus restores focus immediately.
        app.press_key("down")?; // Rename
        app.press_key("enter")?;
        app.wait_for(&format!("{prefix}={renamed} Input=true Focus=+-"))?;
        app.wait_for_gone("role:menuitem[OpenInput]", Duration::from_secs(2))?;
        app.press_key("enter")?;
        app.wait_for("role:menuitem[OpenInput]")?;
    }

    // 4) Selecting an item whose onClick rebuilds the reactive `menu` slot (unmounting the active
    //    item during `onClick`) must still restore focus to the heading trigger instead of dropping
    //    focus to nothing.
    let remount_side_src = r#"
import { mount, View, Text, signal } from 'nsh';
import { SideNav, SideNavHeading, NavHeadingMenu, NavHeadingMenuItem, TextInput } from 'astryx-nsh/native';

mount(() => {
  const workspace = signal('WorkspaceA');
  const showInput = signal(false);
  const focusLog = signal('');
  return View({
    style: { width: 640, height: 520, padding: 12, gap: 12 },
    children: [
      SideNav({
        header: SideNavHeading({
          get heading() { return workspace(); },
          get menu() {
            const current = workspace();
            return NavHeadingMenu({
              children: [
                NavHeadingMenuItem({ label: 'WorkspaceA', onClick: () => workspace.set('WorkspaceA') }),
                NavHeadingMenuItem({ label: 'WorkspaceB', onClick: () => workspace.set('WorkspaceB') }),
                NavHeadingMenuItem({
                  label: 'SwitchAndFocus',
                  onClick: () => {
                    workspace.set('WorkspaceB');
                    showInput.set(true);
                  }
                }),
                NavHeadingMenuItem({
                  label: 'StayOpenB',
                  onClick: (event) => {
                    event.preventDefault();
                    workspace.set('WorkspaceB');
                  }
                }),
                NavHeadingMenuItem({ label: `Current:${current}`, isDisabled: true })
              ]
            });
          }
        })
      }),
      View({
        get children() {
          return showInput()
            ? TextInput({
                label: 'TargetInput',
                hasAutoFocus: true,
                onFocus: () => focusLog.set(focusLog() + '+'),
                onBlur: () => focusLog.set(focusLog() + '-')
              })
            : null;
        }
      }),
      Text({ get children() { return `Active=${workspace()} Input=${showInput()} Focus=${focusLog()}`; } })
    ]
  });
});
"#;
    let remount_top_src = r#"
import { mount, View, Text, signal } from 'nsh';
import { TopNav, TopNavHeading, NavHeadingMenu, NavHeadingMenuItem, TextInput } from 'astryx-nsh/native';

mount(() => {
  const workspace = signal('WorkspaceA');
  const showInput = signal(false);
  const focusLog = signal('');
  return View({
    style: { width: 640, height: 520, padding: 12, gap: 12 },
    children: [
      TopNav({
        heading: TopNavHeading({
          get heading() { return workspace(); },
          get menu() {
            const current = workspace();
            return NavHeadingMenu({
              children: [
                NavHeadingMenuItem({ label: 'WorkspaceA', onClick: () => workspace.set('WorkspaceA') }),
                NavHeadingMenuItem({ label: 'WorkspaceB', onClick: () => workspace.set('WorkspaceB') }),
                NavHeadingMenuItem({
                  label: 'SwitchAndFocus',
                  onClick: () => {
                    workspace.set('WorkspaceB');
                    showInput.set(true);
                  }
                }),
                NavHeadingMenuItem({
                  label: 'StayOpenB',
                  onClick: (event) => {
                    event.preventDefault();
                    workspace.set('WorkspaceB');
                  }
                }),
                NavHeadingMenuItem({ label: `Current:${current}`, isDisabled: true })
              ]
            });
          }
        })
      }),
      View({
        get children() {
          return showInput()
            ? TextInput({
                label: 'TargetInput',
                hasAutoFocus: true,
                onFocus: () => focusLog.set(focusLog() + '+'),
                onBlur: () => focusLog.set(focusLog() + '-')
              })
            : null;
        }
      }),
      Text({ get children() { return `Active=${workspace()} Input=${showInput()} Focus=${focusLog()}`; } })
    ]
  });
});
"#;
    for (name, src) in [
        ("SideNavHeading", remount_side_src),
        ("TopNavHeading", remount_top_src),
    ] {
        // 4a) Rebuilding reactive `menu` slot WITHOUT external focus still restores trigger focus.
        let (mut app, _) = start_js(src, false, (640., 520.))?;
        app.wait_for("role:button[WorkspaceA, Open menu]")?;
        app.press("role:button[WorkspaceA, Open menu]")?;
        app.wait_for("role:menuitem[WorkspaceA]")?;
        app.press_key("down")?; // WorkspaceB
        app.press_key("enter")?;
        app.wait_for("Active=WorkspaceB Input=false Focus=")?;
        app.wait_for_gone("role:menuitem[WorkspaceA]", Duration::from_secs(2))?;
        app.press_key("enter")?;
        app.wait_for("role:menuitem[Current:WorkspaceB]")?;

        // 4b) event.preventDefault() + reactive `menu` slot rebuild keeps menu open with updated label.
        let (mut app, _) = start_js(src, false, (640., 520.))?;
        app.wait_for("role:button[WorkspaceA, Open menu]")?;
        app.press("role:button[WorkspaceA, Open menu]")?;
        app.wait_for("role:menuitem[Current:WorkspaceA]")?;
        app.press_key("down")?; // WorkspaceB
        app.press_key("down")?; // SwitchAndFocus
        app.press_key("down")?; // StayOpenB
        app.press_key("enter")?;
        app.wait_for("Active=WorkspaceB Input=false Focus=")?;
        app.wait_for("role:menuitem[Current:WorkspaceB]")?;
        app.wait(Duration::from_millis(200))?;
        assert!(
            app.screen().layout("role:menuitem[StayOpenB]")?.is_some(),
            "{name}: preventDefault() must keep menu open after reactive menu rebuild, got: {:?}",
            app.screen().texts()
        );

        // 4c) Rebuilding reactive `menu` slot AND mounting an autoFocus TextInput preserves input focus.
        let (mut app, _) = start_js(src, false, (640., 520.))?;
        app.wait_for("role:button[WorkspaceA, Open menu]")?;
        app.press("role:button[WorkspaceA, Open menu]")?;
        app.wait_for("role:menuitem[WorkspaceA]")?;
        app.press_key("down")?; // WorkspaceB
        app.press_key("down")?; // SwitchAndFocus
        app.press_key("enter")?;
        app.wait_for("Active=WorkspaceB Input=true Focus=+")?;
        app.wait(Duration::from_millis(200))?;
        assert!(
            app.screen().shows("Active=WorkspaceB Input=true Focus=+"),
            "{name}: rebuilding reactive menu must not steal focus from autoFocus input, got: {:?}",
            app.screen().texts()
        );
        app.press_key("enter")?;
        app.wait(Duration::from_millis(80))?;
        assert!(
            app.screen().layout("role:menuitem[WorkspaceA]")?.is_none(),
            "{name}: pressing Enter must stay on autoFocus input instead of reopening heading menu"
        );
    }
    Ok(())
}
