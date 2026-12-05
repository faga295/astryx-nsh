#![cfg(not(target_arch = "wasm32"))]

use astryx_nsh::{
    ContextMenuItem, ContextMenuProps, ContextMenuTriggerAs, MenuPresentation, NodeContent,
    context_menu, context_menu_divider, context_menu_item, nav_icon,
};
use nsh_core::{
    geometry::{Size, px, size},
    platform::{Idiom, Os},
    prelude::*,
};
use nsh_engine::{Bundle, EngineConfig};
use nsh_testing::{Headless, windowed_root};
use std::time::Duration;

fn app(source: &str) -> Result<Headless, String> {
    let mut config = EngineConfig::new(Bundle::source(source.to_owned()));
    config.ui_sets = vec![astryx_nsh::registry()];
    config.environment.os = Os::MacOs;
    config.environment.idiom = Idiom::Desktop;
    Headless::start(config).map_err(|e| e.to_string())
}

#[test]
fn context_menu_opens_on_right_click_supports_items_menu_content_keyboard_and_disabled()
-> Result<(), String> {
    let mut app = app(
        r#"
import {mount, View, Text, signal} from 'nsh';
import {
  ContextMenu,
  DropdownMenuItem,
  DropdownMenuDivider,
} from 'astryx-nsh/native';

mount(() => {
  const picked = signal('none');
  const openEvents = signal('');
  const compoundPicked = signal('none');
  const disabledOpened = signal(0);

  return View({style: {width: 500, padding: 24, gap: 16}, children: [
    ContextMenu({
      label: 'File actions',
      onOpenChange: next => openEvents.set(openEvents() ? `${openEvents()},${next}` : `${next}`),
      items: [
        {id: 'cut', label: 'Cut', onClick: () => picked.set('Cut')},
        {id: 'blocked', label: 'Blocked', isDisabled: true, onClick: () => picked.set('Blocked')},
        {type: 'divider'},
        {id: 'copy', label: 'Copy', onClick: () => picked.set('Copy')},
        {id: 'paste', label: 'Paste', onClick: () => picked.set('Paste')},
      ],
      children: View({
        testID: 'data-target',
        style: {width: 200, height: 60},
        children: Text({children: 'Right-click data area'}),
      }),
    }),
    ContextMenu({
      triggerAs: 'span',
      menuWidth: 220,
      menuContent: View({children: [
        DropdownMenuItem({label: 'Rename', onClick: () => compoundPicked.set('Rename')}),
        DropdownMenuDivider({}),
        DropdownMenuItem({label: 'Delete', variant: 'destructive', onClick: () => compoundPicked.set('Delete')}),
      ]}),
      children: Text({testID: 'compound-target', children: 'Inline token'}),
    }),
    ContextMenu({
      isDisabled: true,
      onOpenChange: () => disabledOpened.set(disabledOpened() + 1),
      items: [{label: 'Hidden action'}],
      children: View({
        testID: 'disabled-target',
        style: {width: 200, height: 40},
        children: Text({children: 'Disabled target'}),
      }),
    }),
    Text({get children() { return `Picked=${picked()} Compound=${compoundPicked()} Open=${openEvents()} Disabled=${disabledOpened()}`; }}),
  ]});
});
"#,
    )?;

    app.wait_for("Right-click data area")?;

    // Disabled ContextMenu ignores right-click
    app.right_click("disabled-target")?;
    assert!(!app.screen().shows("Hidden action"));
    app.wait_for("Picked=none Compound=none Open= Disabled=0")?;

    // Right-click data-driven ContextMenu -> opens, Escape closes
    app.right_click("data-target")?;
    app.wait_for("role:menu[File actions]")?;
    app.wait_for("Cut")?;
    app.wait_for("Copy")?;
    app.wait_for("Paste")?;
    app.press_key("escape")?;
    app.wait_for_gone("Cut", Duration::from_secs(2))?;
    app.wait_for("Picked=none Compound=none Open=true,false Disabled=0")?;

    // Reopen and navigate with keyboard (skips disabled Blocked -> Copy -> End -> Paste)
    app.right_click("data-target")?;
    app.wait_for("Cut")?;
    app.press_key("down")?;
    app.press_key("down")?;
    app.press_key("return")?;
    app.wait_for("Picked=Copy Compound=none Open=true,false,true,false Disabled=0")?;
    app.wait_for_gone("Cut", Duration::from_secs(2))?;

    // Reopen and use End to reach Paste
    app.right_click("data-target")?;
    app.wait_for("Cut")?;
    app.press_key("end")?;
    app.press_key("return")?;
    app.wait_for("Picked=Paste Compound=none Open=true,false,true,false,true,false Disabled=0")?;

    // Compound menuContent with triggerAs="span"
    app.right_click("compound-target")?;
    app.wait_for("Rename")?;
    app.wait_for("Delete")?;
    app.press("Rename")?;
    app.wait_for("Picked=Paste Compound=Rename Open=true,false,true,false,true,false Disabled=0")?;
    app.wait_for_gone("Rename", Duration::from_secs(2))?;

    Ok(())
}

#[component]
fn RustContextMenuAliasScene() -> impl IntoElement {
    let chosen = signal(SharedString::from("none"));
    let _type_check: Option<(
        ContextMenuTriggerAs,
        MenuPresentation,
        std::marker::PhantomData<(ContextMenuProps, ContextMenuItem)>,
    )> = None;
    view()
        .p(px(16.0))
        .child(
            context_menu()
                .label("Rust context menu")
                .menu_content(NodeContent::new(move || {
                    view()
                        .child(
                            context_menu_item()
                                .label(NodeContent::from("Inspect"))
                                .on_click(move || chosen.set("Inspect".into())),
                        )
                        .child(context_menu_divider())
                }))
                .children(NodeContent::new(|| {
                    view()
                        .test_id("rust-cm-target")
                        .w(px(160.0))
                        .h(px(48.0))
                        .child(text("Rust target"))
                })),
        )
        .child(text(move || format!("RustPicked={}", chosen.get())))
        .child(
            nav_icon(NodeContent::from("search"))
                .test_id("rust-nav-icon"),
        )
}

#[test]
fn rust_context_menu_aliases_and_nav_icon_helper_work_end_to_end() -> Result<(), String> {
    let mut config = EngineConfig::new(windowed_root::<RustContextMenuAliasScene>());
    config.environment.os = Os::MacOs;
    config.environment.idiom = Idiom::Desktop;
    let mut app = Headless::start(config).map_err(|e| e.to_string())?;

    app.wait_for("Rust target")?;
    let icon_bounds = app.screen().layout("rust-nav-icon")?.unwrap().bounds;
    assert!((icon_bounds.size.width.0 - 32.0).abs() < 1.0);
    assert!((icon_bounds.size.height.0 - 32.0).abs() < 1.0);

    app.right_click("rust-cm-target")?;
    app.wait_for("Inspect")?;
    app.press("Inspect")?;
    app.wait_for("RustPicked=Inspect")?;
    Ok(())
}

#[test]
fn chat_dictation_button_handles_support_visibility_listening_state_and_toggle()
-> Result<(), String> {
    let mut app = app(
        r#"
import {mount, View, Text, signal} from 'nsh';
import {ChatDictationButton} from 'astryx-nsh/native';

mount(() => {
  const listening = signal(false);
  const toggles = signal(0);
  const volume = signal(0.05);
  const bands = signal([0.05, 0.12, 0.18, 0.1, 0.04]);

  // Safe fallback check mirroring useSpeechRecognition / useChatDictation on native/headless runtimes
  const hasBrowserSpeech =
    typeof globalThis.SpeechRecognition === 'function' ||
    typeof globalThis.webkitSpeechRecognition === 'function';

  return View({style: {padding: 16, gap: 12}, children: [
    // Hidden by default when unsupported
    ChatDictationButton({
      label: 'Hidden mic',
      dictation: {isSupported: false, isListening: false},
    }),
    // Visible but disabled when isHiddenWhenUnsupported is false
    ChatDictationButton({
      label: 'Disabled mic',
      isHiddenWhenUnsupported: false,
      dictation: {isSupported: false, isListening: false},
      onToggle: () => toggles.set(toggles() + 100),
    }),
    // Interactive supported button transitioning idle <-> listening (and clipping volume >= 0.2)
    ChatDictationButton({
      size: 'sm',
      get dictation() {
        return {
          isSupported: true,
          isListening: listening(),
          isSpeaking: listening(),
          volume: volume(),
          bands: bands(),
          rawBands: bands(),
          interimTranscript: listening() ? 'hello' : '',
        };
      },
      onToggle: () => {
        toggles.set(toggles() + 1);
        const next = !listening();
        listening.set(next);
        if (next) {
          volume.set(0.28);
          bands.set([0.2, 0.15, 0.25, 0.1, 0.05]);
        }
      },
    }),
    Text({get children() { return `Toggles=${toggles()} Listening=${listening()} BrowserSpeech=${hasBrowserSpeech}`; }}),
  ]});
});
"#,
    )?;

    app.wait_for("Toggles=0 Listening=false BrowserSpeech=false")?;

    // Unsupported button with default isHiddenWhenUnsupported=true is not rendered
    assert!(!app.screen().matches("role:button[Hidden mic]")?);

    // Unsupported button with isHiddenWhenUnsupported=false renders disabled and ignores press
    app.wait_for("role:button[Disabled mic]")?;
    assert!(
        app.screen()
            .accessibility_state("role:button[Disabled mic]")?
            .disabled
    );
    let _ = app.press("role:button[Disabled mic]");
    app.wait_for("Toggles=0 Listening=false BrowserSpeech=false")?;

    // Supported button starts idle with "Start dictation" label, toggles to "Stop dictation"
    app.wait_for("role:button[Start dictation]")?;
    assert!(
        !app.screen()
            .accessibility_state("role:button[Start dictation]")?
            .disabled
    );
    app.press("role:button[Start dictation]")?;
    app.wait_for("Toggles=1 Listening=true BrowserSpeech=false")?;
    app.wait_for("role:button[Stop dictation]")?;

    // Toggling again returns to idle
    app.press("role:button[Stop dictation]")?;
    app.wait_for("Toggles=2 Listening=false BrowserSpeech=false")?;
    app.wait_for("role:button[Start dictation]")?;

    Ok(())
}

#[test]
fn nav_icon_renders_circular_32pt_container_and_child_icon() -> Result<(), String> {
    let mut app = app(
        r#"
import {mount, View, Text} from 'nsh';
import {NavIcon, Icon} from 'astryx-nsh/native';

mount(() => View({style: {padding: 16, gap: 12}, children: [
  NavIcon({testID: 'named-nav-icon', icon: 'search'}),
  NavIcon({testID: 'custom-nav-icon', icon: Text({children: 'A'})}),
  NavIcon({testID: 'element-nav-icon', icon: Icon({icon: 'clock', size: 'sm'})}),
]}));
"#,
    )?;

    app.wait_for("A")?;
    for id in ["named-nav-icon", "custom-nav-icon", "element-nav-icon"] {
        let bounds = app.screen().layout(id)?.unwrap().bounds;
        assert!(
            (bounds.size.width.0 - 32.0).abs() < 1.0 && (bounds.size.height.0 - 32.0).abs() < 1.0,
            "{id} should be 32x32, got {:?}",
            bounds.size
        );
    }
    Ok(())
}

#[test]
fn nav_heading_menu_supports_sizes_keyboard_nav_disabled_items_and_closes_top_nav_popover()
-> Result<(), String> {
    let mut app = app(
        r#"
import {mount, View, Text, signal} from 'nsh';
import {
  TopNav,
  TopNavHeading,
  NavIcon,
  NavHeadingMenu,
  NavHeadingMenuItem,
} from 'astryx-nsh/native';

mount(() => {
  const chosen = signal('none');
  const blocked = signal(0);
  const standalonePicked = signal('none');
  const standaloneClosed = signal(0);

  return View({style: {width: 600, gap: 16}, children: [
    TopNav({
      heading: TopNavHeading({
        heading: 'Workspace',
        logo: NavIcon({icon: 'search'}),
        menu: NavHeadingMenu({
          size: 'lg',
          children: [
            NavHeadingMenuItem({
              label: 'Dashboard',
              description: 'Overview metrics',
              onClick: () => chosen.set('Dashboard'),
            }),
            NavHeadingMenuItem({
              label: 'Restricted',
              isDisabled: true,
              onClick: () => blocked.set(blocked() + 1),
            }),
            NavHeadingMenuItem({
              label: 'Analytics',
              onClick: () => chosen.set('Analytics'),
            }),
          ],
        }),
      }),
    }),
    View({style: {alignItems: 'flex-start', padding: 12, gap: 8}, children: [
      NavHeadingMenu({
        testID: 'sm-menu',
        size: 'sm',
        onClose: () => standaloneClosed.set(standaloneClosed() + 1),
        children: [
          NavHeadingMenuItem({label: 'Alpha', onClick: () => standalonePicked.set('Alpha')}),
          NavHeadingMenuItem({label: 'Beta', isDisabled: true, onClick: () => standalonePicked.set('Beta')}),
          NavHeadingMenuItem({label: 'Gamma', onClick: () => standalonePicked.set('Gamma')}),
          NavHeadingMenuItem({label: 'Delta', onClick: () => standalonePicked.set('Delta')}),
        ],
      }),
      NavHeadingMenu({
        testID: 'custom-width-menu',
        minWidth: 280,
        children: [
          NavHeadingMenuItem({label: 'Wide item'}),
        ],
      }),
    ]}),
    Text({get children() { return `Top=${chosen()} Blocked=${blocked()} Standalone=${standalonePicked()} Closed=${standaloneClosed()}`; }}),
  ]});
});
"#,
    )?;

    app.wait_for("Top=none Blocked=0 Standalone=none Closed=0")?;

    // Verify size default minWidth (sm=160) and explicit minWidth override (280)
    let sm_bounds = app.screen().layout("sm-menu")?.unwrap().bounds;
    assert!(
        sm_bounds.size.width.0 >= 159.0,
        "sm NavHeadingMenu minWidth should be >= 160, got {}",
        sm_bounds.size.width.0
    );
    let custom_bounds = app.screen().layout("custom-width-menu")?.unwrap().bounds;
    assert!(
        custom_bounds.size.width.0 >= 279.0,
        "custom minWidth should be >= 280, got {}",
        custom_bounds.size.width.0
    );

    // Disabled item exposes disabled state and ignores click
    assert!(
        app.screen()
            .accessibility_state("role:menuitem[Beta]")?
            .disabled
    );
    let _ = app.press("role:menuitem[Beta]");
    app.wait_for("Top=none Blocked=0 Standalone=none Closed=0")?;

    // Open TopNavHeading popover, verify lg menu width (>= 240), disabled item ignored, enabled item closes popover
    app.press("role:button[Workspace]")?;
    app.wait_for("role:menuitem[Dashboard]")?;
    app.wait_for("role:menuitem[Analytics]")?;
    assert!(
        app.screen()
            .accessibility_state("role:menuitem[Restricted]")?
            .disabled
    );
    let _ = app.press("role:menuitem[Restricted]");
    app.wait_for("Top=none Blocked=0 Standalone=none Closed=0")?;

    // Click enabled item -> fires onClick and closes TopNavHeading popover via NavHeadingCloseScope
    app.press("role:menuitem[Analytics]")?;
    app.wait_for("Top=Analytics Blocked=0 Standalone=none Closed=0")?;
    app.wait_for_gone("role:menuitem[Dashboard]", Duration::from_secs(2))?;

    // Reopen TopNavHeading popover and press Escape -> closes popover
    app.press("role:button[Workspace]")?;
    app.wait_for("role:menuitem[Dashboard]")?;
    app.press_key("escape")?;
    app.wait_for_gone("role:menuitem[Dashboard]", Duration::from_secs(2))?;

    // Keyboard roving focus on standalone NavHeadingMenu: ArrowDown (skips disabled Beta -> Gamma), End (Delta), Home (Alpha), Escape
    app.press("role:menuitem[Alpha]")?;
    app.wait_for("Top=Analytics Blocked=0 Standalone=Alpha Closed=1")?;
    app.press_key("down")?;
    app.press_key("return")?;
    app.wait_for("Top=Analytics Blocked=0 Standalone=Gamma Closed=2")?;
    app.press_key("end")?;
    app.press_key("return")?;
    app.wait_for("Top=Analytics Blocked=0 Standalone=Delta Closed=3")?;
    app.press_key("home")?;
    app.press_key("return")?;
    app.wait_for("Top=Analytics Blocked=0 Standalone=Alpha Closed=4")?;
    app.press_key("escape")?;
    app.wait_for("Top=Analytics Blocked=0 Standalone=Alpha Closed=5")?;

    Ok(())
}

#[test]
fn mobile_nav_and_toggle_respond_to_app_shell_breakpoint_and_standalone_controls()
-> Result<(), String> {
    // 1. Inside AppShell: hidden on wide viewport, visible and toggles MobileNav on narrow viewport
    let mut config = EngineConfig::new(Bundle::source(
        r#"
import {mount, View, Text, signal} from 'nsh';
import {AppShell, MobileNav, MobileNavToggle} from 'astryx-nsh/native';

mount(() => {
  const toggleClicks = signal(0);
  return AppShell({
    sideNav: Text({children: 'Desktop Sidebar'}),
    topNav: View({style: {flexDirection: 'row', alignItems: 'center', gap: 8}, children: [
      MobileNavToggle({onClick: () => toggleClicks.set(toggleClicks() + 1)}),
      Text({children: 'App Header'}),
    ]}),
    mobileNav: {
      breakpoint: 'md',
      defaultIsMobile: true,
      hasToggle: false,
      content: MobileNav({
        header: 'Mobile Menu',
        width: 320,
        children: Text({children: 'Drawer Nav Items'}),
      }),
    },
    children: Text({get children() { return `Main Content Toggles=${toggleClicks()}`; }}),
  });
});
"#
        .to_owned(),
    ));
    config.ui_sets = vec![astryx_nsh::registry()];
    config.environment.os = Os::MacOs;
    config.environment.idiom = Idiom::Desktop;
    config.viewport = Size {
        width: px(1024.0),
        height: px(700.0),
    };
    let mut app = Headless::start(config).map_err(|e| e.to_string())?;

    // Wide viewport (>= 768): MobileNavToggle is hidden, Desktop Sidebar is visible
    app.wait_for("Desktop Sidebar")?;
    assert!(!app.screen().matches("role:button[Open navigation]")?);

    // Narrow viewport (< 768): MobileNavToggle appears and toggles MobileNav
    app.set_viewport(size(px(400.0), px(700.0)))?;
    app.wait_for("role:button[Open navigation]")?;
    assert_eq!(
        app.screen()
            .accessibility_state("role:button[Open navigation]")?
            .expanded,
        Some(false)
    );
    assert!(!app.screen().shows("Drawer Nav Items"));

    app.press("role:button[Open navigation]")?;
    app.wait_for("Drawer Nav Items")?;
    app.wait_for("role:navigation[Mobile Menu]")?;
    app.wait_for("role:button[Close navigation]")?;
    app.wait_for("Main Content Toggles=1")?;

    // Close via close button
    app.press("role:button[Close navigation]")?;
    app.wait_for_gone("Drawer Nav Items", Duration::from_secs(2))?;
    assert_eq!(
        app.screen()
            .accessibility_state("role:button[Open navigation]")?
            .expanded,
        Some(false)
    );

    // Reopen and close via Escape
    app.press("role:button[Open navigation]")?;
    app.wait_for("Drawer Nav Items")?;
    app.press_key("escape")?;
    app.wait_for_gone("Drawer Nav Items", Duration::from_secs(2))?;

    // 2. Standalone controlled MobileNav: header, navigation landmark, width clamp, close button & Escape
    let mut standalone_cfg = EngineConfig::new(Bundle::source(
        r#"
import {mount, View, Text, signal} from 'nsh';
import {MobileNav, Button} from 'astryx-nsh/native';

mount(() => {
  const open = signal(true);
  const closeCount = signal(0);
  return View({children: [
    Button({label: 'Reopen drawer', onClick: () => open.set(true)}),
    Text({get children() { return `Open=${open()} Closes=${closeCount()}`; }}),
    MobileNav({
      get isOpen() { return open(); },
      onOpenChange: next => {
        open.set(next);
        if (!next) closeCount.set(closeCount() + 1);
      },
      header: 'Quick Jump',
      side: 'end',
      width: 360,
      children: Text({children: 'Standalone Links'}),
    }),
  ]});
});
"#
        .to_owned(),
    ));
    standalone_cfg.ui_sets = vec![astryx_nsh::registry()];
    standalone_cfg.environment.os = Os::MacOs;
    standalone_cfg.environment.idiom = Idiom::Desktop;
    standalone_cfg.viewport = Size {
        width: px(320.0),
        height: px(600.0),
    };
    let mut standalone = Headless::start(standalone_cfg).map_err(|e| e.to_string())?;

    standalone.wait_for("Standalone Links")?;
    standalone.wait_for("role:header[Quick Jump]")?;
    standalone.wait_for("role:navigation[Quick Jump]")?;
    // Drawer width (360) must be clamped to <= 85% of 320px (272px)
    let nav_bounds = standalone
        .screen()
        .layout("role:navigation[Quick Jump]")?
        .unwrap()
        .bounds;
    assert!(
        nav_bounds.size.width.0 <= 273.0,
        "drawer width should clamp to <= 85% of viewport (272pt), got {}",
        nav_bounds.size.width.0
    );

    // Close via close button
    standalone.press("role:button[Close navigation]")?;
    standalone.wait_for("Open=false Closes=1")?;
    standalone.wait_for_gone("Standalone Links", Duration::from_secs(2))?;

    // Reopen and close via Escape
    standalone.press("role:button[Reopen drawer]")?;
    standalone.wait_for("Standalone Links")?;
    standalone.press_key("escape")?;
    standalone.wait_for("Open=false Closes=2")?;
    standalone.wait_for_gone("Standalone Links", Duration::from_secs(2))?;

    Ok(())
}
