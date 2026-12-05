#![cfg(not(target_arch = "wasm32"))]

use nsh_core::platform::{Idiom, Os};
use nsh_engine::{Bundle, EngineConfig};
use nsh_testing::Headless;

fn app(source: &str) -> Result<Headless, String> {
    let mut config = EngineConfig::new(Bundle::source(source.to_owned()));
    config.ui_sets = vec![astryx_nsh::registry()];
    config.environment.os = Os::MacOs;
    config.environment.idiom = Idiom::Desktop;
    Headless::start(config).map_err(|e| e.to_string())
}

#[test]
fn bottom_sheet_opens_and_respects_purpose_dismissal() -> Result<(), String> {
    let mut app = app(
        r#"
import {mount, View, Text, signal} from 'nsh';
import {BottomSheet, Button} from 'astryx-nsh/native';
mount(() => {
  const open = signal(false);
  const purpose = signal('info');
  return View({children: [
    Button({label: 'Open sheet', onClick: () => open.set(true)}),
    Button({label: 'Make required', onClick: () => purpose.set('required')}),
    BottomSheet({
      get isOpen() { return open(); },
      get purpose() { return purpose(); },
      label: 'Details sheet',
      onOpenChange: next => open.set(next),
      children: [
        Text({children: 'Sheet body'}),
        Button({label: 'Close inside', onClick: () => open.set(false)}),
      ]
    }),
    Text({get children() { return open() ? 'Sheet Open' : 'Sheet Closed'; }})
  ]});
});
"#,
    )?;
    app.wait_for("Sheet Closed")?;
    app.press("role:button[Open sheet]")?;
    app.wait_for("Sheet body")?;
    app.press_key("escape")?;
    app.wait_for("Sheet Closed")?;

    app.press("role:button[Make required]")?;
    app.press("role:button[Open sheet]")?;
    app.wait_for("Sheet body")?;
    app.press_key("escape")?;
    assert!(app.screen().shows("Sheet body"));
    app.press("role:button[Close inside]")?;
    app.wait_for("Sheet Closed")?;
    Ok(())
}

#[test]
fn lightbox_navigates_gallery_zooms_and_closes() -> Result<(), String> {
    let mut app = app(
        r#"
import {mount, View, Text, signal} from 'nsh';
import {Lightbox, Button} from 'astryx-nsh/native';
mount(() => {
  const open = signal(false);
  const index = signal(0);
  return View({children: [
    Button({label: 'Open gallery', onClick: () => open.set(true)}),
    Lightbox({
      get isOpen() { return open(); },
      get index() { return index(); },
      hasZoom: true,
      media: [
        {src: 'https://example.com/a.png', alt: 'First photo', caption: 'Caption A'},
        {src: 'https://example.com/b.png', alt: 'Second photo', caption: 'Caption B'},
      ],
      onOpenChange: next => open.set(next),
      onIndexChange: i => index.set(i),
    }),
    Text({get children() { return 'Index ' + index() + ' ' + (open() ? 'Open' : 'Closed'); }})
  ]});
});
"#,
    )?;
    app.wait_for("Index 0 Closed")?;
    app.press("role:button[Open gallery]")?;
    app.wait_for("1 / 2")?;
    app.wait_for("Caption A")?;
    app.press("role:button[Next item]")?;
    app.wait_for("2 / 2")?;
    app.wait_for("Caption B")?;
    app.press("role:button[Zoom in]")?;
    app.wait_for("150%")?;
    app.press("role:button[Close lightbox]")?;
    app.wait_for("Index 1 Closed")?;
    Ok(())
}

#[test]
fn top_nav_family_renders_items_menus_and_mega_menu_featured_card() -> Result<(), String> {
    let mut app = app(
        r#"
import {mount, View, Text, signal} from 'nsh';
import {
  TopNav, TopNavHeading, TopNavItem, TopNavMenu,
  TopNavMegaMenu, TopNavMegaMenuItem, TopNavMegaMenuFeaturedCard
} from 'astryx-nsh/native';
mount(() => {
  const picked = signal('None');
  return View({children: [
    TopNav({
      heading: TopNavHeading({heading: 'Astryx', subheading: 'Design System'}),
      startContent: View({children: [
        TopNavItem({label: 'Docs', isSelected: true, onClick: () => picked.set('Docs')}),
        TopNavMenu({
          label: 'Resources',
          items: [
            {title: 'Changelog', description: 'Recent releases', onClick: () => picked.set('Changelog')},
          ],
        }),
        TopNavMegaMenu({
          label: 'Products',
          items: TopNavMegaMenuItem({
            title: 'Core UI',
            description: 'Accessible components',
            onClick: () => picked.set('Core UI'),
          }),
          featured: TopNavMegaMenuFeaturedCard({
            title: 'Release 0.8',
            description: 'Now on NSH',
          }),
        }),
      ]}),
    }),
    Text({get children() { return 'Picked ' + picked(); }})
  ]});
});
"#,
    )?;
    app.wait_for("role:navigation[Top navigation]")?;
    app.wait_for("Astryx")?;
    app.press("role:button[Docs]")?;
    app.wait_for("Picked Docs")?;
    app.press("role:button[Resources]")?;
    app.wait_for("Recent releases")?;
    app.press("role:menuitem[Changelog]")?;
    app.wait_for("Picked Changelog")?;
    app.press("role:button[Products]")?;
    app.wait_for("Release 0.8")?;
    app.press("role:button[Core UI]")?;
    app.wait_for("Picked Core UI")?;
    Ok(())
}

#[test]
fn complex_selector_opens_via_trigger_and_imperative_handle() -> Result<(), String> {
    let mut app = app(
        r#"
import {mount, View, Text, signal} from 'nsh';
import {ComplexSelector, Button} from 'astryx-nsh/native';
const handle = {current: null};
mount(() => {
  const chosen = signal('Red');
  return View({children: [
    ComplexSelector({
      label: 'Theme color',
      handleRef: handle,
      get triggerLabel() { return chosen(); },
      content: View({children: [
        Button({label: 'Pick Blue', onClick: () => { chosen.set('Blue'); handle.current?.close(); }}),
      ]}),
    }),
    Button({label: 'Open via ref', onClick: () => handle.current?.open()}),
    Text({get children() { return 'Chosen ' + chosen(); }})
  ]});
});
"#,
    )?;
    app.wait_for("Chosen Red")?;
    app.press("role:combobox[Theme color]")?;
    app.wait_for("role:button[Pick Blue]")?;
    app.press("role:button[Pick Blue]")?;
    app.wait_for("Chosen Blue")?;
    app.press("role:button[Open via ref]")?;
    app.wait_for("role:button[Pick Blue]")?;
    Ok(())
}
