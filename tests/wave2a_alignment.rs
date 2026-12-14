#![cfg(not(target_arch = "wasm32"))]

use astryx_nsh::{
    ChatDensity, ChevronPosition, CollapsibleGroupType, NodeContent, collapsible,
    collapsible_group, theme,
};
use nsh_core::{
    Cursor, MountItem, NodeId, ResizeMode, ViewStyle,
    platform::{Idiom, Os},
    prelude::*,
};
use nsh_engine::{Bundle, EngineConfig};
use nsh_testing::{Headless, windowed_root};
use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
    time::Duration,
};

fn js_app(source: &str) -> Result<Headless, String> {
    let mut config = EngineConfig::new(Bundle::source(source.to_owned()));
    config.ui_sets = astryx_nsh::package_ui_sets();
    config.environment.os = Os::Linux;
    config.environment.idiom = Idiom::Desktop;
    Headless::start(config).map_err(|e| e.to_string())
}

fn observe_styles(app: &mut Headless) -> Arc<Mutex<HashMap<NodeId, ViewStyle>>> {
    let styles = Arc::new(Mutex::new(HashMap::new()));
    let captured = styles.clone();
    app.observe(move |_, batch| {
        let mut map = captured.lock().unwrap();
        for item in &batch.items {
            if let MountItem::ViewStyle { id, style } = item {
                map.insert(*id, (**style).clone());
            }
        }
    });
    styles
}

fn style_of(
    app: &Headless,
    styles: &Arc<Mutex<HashMap<NodeId, ViewStyle>>>,
    selector: &str,
) -> Result<ViewStyle, String> {
    let id = app.screen().id(selector)?;
    styles
        .lock()
        .unwrap()
        .get(&id)
        .cloned()
        .ok_or_else(|| format!("missing observed ViewStyle for {selector}"))
}

#[test]
fn avatar_status_dot_tiers_cutout_ring_glyphs_rounded_radius_and_cover_fit() -> Result<(), String> {
    let mut app = js_app(
        r#"
import {mount, View, Text, signal} from 'nsh';
import {Avatar, AvatarStatusDot, Button} from 'astryx-nsh/native';
mount(() => {
  const ready = signal(false);
  return View({
    style: {width: 600, gap: 16, alignItems: 'flex-start'},
    get children() {
      return [
        Button({label: 'Mount avatars', onClick: () => ready.set(true)}),
        ...(ready() ? [
          Avatar({
            name: 'Ada Lovelace',
            size: 'md',
            status: AvatarStatusDot({
              variant: 'error',
              label: 'Busy',
              icon: Text({children: 'SUPPRESSED_ICON'}),
            }),
          }),
          Avatar({
            name: 'Grace Hopper',
            size: 'lg',
            status: AvatarStatusDot({
              variant: 'neutral',
              label: 'Offline',
            }),
          }),
          Avatar({
            name: 'Linus Torvalds',
            size: 'lg',
            status: AvatarStatusDot({
              variant: 'success',
              label: 'Verified',
              icon: Text({children: 'VISIBLE_ICON'}),
            }),
          }),
          Avatar({
            name: 'Ana Thomas',
            size: 'xl',
            status: AvatarStatusDot({
              variant: 'error',
              label: 'Do not disturb',
            }),
          }),
          Avatar({
            name: 'R X',
            size: 'xsm',
            shape: 'rounded',
          }),
          Avatar({
            name: 'R L',
            size: 'xl',
            shape: 'rounded',
          }),
          Avatar({
            size: 'lg',
          }),
          Avatar({
            name: 'Photo User',
            size: 'lg',
            src: 'data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNk+A8AAQUBAScY42YAAAAASUVORK5CYII=',
          }),
        ] : []),
      ];
    },
  });
});
"#,
    )?;

    let styles: Arc<Mutex<HashMap<NodeId, ViewStyle>>> = Arc::new(Mutex::new(HashMap::new()));
    let image_fits: Arc<Mutex<Vec<ResizeMode>>> = Arc::new(Mutex::new(Vec::new()));
    let svg_canvas_count: Arc<Mutex<usize>> = Arc::new(Mutex::new(0));
    {
        let map = styles.clone();
        let fits = image_fits.clone();
        let canvases = svg_canvas_count.clone();
        app.observe(move |_, batch| {
            for item in &batch.items {
                match item {
                    MountItem::ViewStyle { id, style } => {
                        map.lock().unwrap().insert(*id, (**style).clone());
                    }
                    MountItem::Image {
                        resize_mode,
                        source: Some(_),
                        ..
                    } => {
                        fits.lock().unwrap().push(*resize_mode);
                    }
                    MountItem::Canvas { .. } => {
                        *canvases.lock().unwrap() += 1;
                    }
                    _ => {}
                }
            }
        });
    }

    app.wait_for("role:button[Mount avatars]")?;
    app.press("role:button[Mount avatars]")?;
    app.wait_for("VISIBLE_ICON")?;
    // Small tier (<=36px) suppresses custom icon in favor of built-in glyph.
    assert!(!app.screen().shows("SUPPRESSED_ICON"));

    // Verify 3-tier dot sizing and cutout border widths.
    for (label, expected_size, expected_border) in [
        ("role:image[Busy]", 10.0_f32, 1.0_f32),
        ("role:image[Offline]", 20.0_f32, 2.0_f32),
        ("role:image[Do not disturb]", 32.0_f32, 4.0_f32),
    ] {
        let layout = app
            .screen()
            .layout(label)?
            .ok_or_else(|| format!("missing layout for {label}"))?;
        assert!(
            (layout.bounds.size.width.0 - expected_size).abs() < 1.0,
            "{label} width expected {expected_size}, got {}",
            layout.bounds.size.width.0
        );
        assert!(
            (layout.bounds.size.height.0 - expected_size).abs() < 1.0,
            "{label} height expected {expected_size}, got {}",
            layout.bounds.size.height.0
        );
        let st = style_of(&app, &styles, label)?;
        assert_eq!(st.borders.widths.top, px(expected_border));
    }

    // Verify XL circle placement: dot is inset along the 45° circle edge (~18.7px from corner),
    // not flush at (128, 128).
    let av_xl = app
        .screen()
        .layout("role:image[Ana Thomas, Do not disturb]")?
        .ok_or("missing av-xl layout")?;
    let dot_xl = app
        .screen()
        .layout("role:image[Do not disturb]")?
        .ok_or("missing dot-xl layout")?;
    let expected_inset = 128.0 * (1.0 - std::f32::consts::FRAC_1_SQRT_2) / 2.0;
    let right_gap = (av_xl.bounds.origin.x.0 + av_xl.bounds.size.width.0)
        - (dot_xl.bounds.origin.x.0 + dot_xl.bounds.size.width.0);
    assert!(
        (right_gap - expected_inset).abs() < 2.0,
        "xl circle dot should be inset ~{expected_inset:.1}px before transform, got gap {right_gap:.1}px"
    );

    // Verify shape="rounded" uses theme::radius_element() (10px) consistently at xsm and xl.
    for role_q in ["role:image[R X]", "role:image[R L]"] {
        let st = style_of(&app, &styles, role_q)?;
        assert_eq!(st.border_radius, px(theme::RADIUS_ELEMENT));
    }

    // Verify image uses ResizeMode::Cover and SVG glyphs (Busy, Offline, DND, DefaultIcon) rendered.
    assert!(
        image_fits
            .lock()
            .unwrap()
            .iter()
            .any(|m| *m == ResizeMode::Cover),
        "Avatar photo must use ResizeMode::Cover"
    );
    assert!(
        *svg_canvas_count.lock().unwrap() >= 4,
        "Expected SVG canvas drawings for Busy/Offline/DND glyphs + DefaultIcon, got {}",
        *svg_canvas_count.lock().unwrap()
    );
    Ok(())
}

#[test]
fn avatar_group_member_sizes_href_roving_rtl_and_static_tooltip_focus() -> Result<(), String> {
    let mut app = js_app(
        r#"
import {mount, View, Text, signal} from 'nsh';
import {Avatar, AvatarGroup, AvatarGroupOverflow, Button, InternationalizationProvider} from 'astryx-nsh/native';
mount(() => {
  const ready = signal(false);
  const rtl = signal(false);
  const log = signal('none');
  return View({
    style: {width: 600, alignItems: 'flex-start'},
    get children() {
      return [
        Button({label: 'Mount groups', onClick: () => ready.set(true)}),
        ...(ready() ? [
          AvatarGroup({size: 'lg', label: 'Five members', children: [
            Avatar({name: 'Alex Daniels'}),
            Avatar({name: 'Ann Smith'}),
            Avatar({name: 'Carol Davis'}),
            Avatar({name: 'Gina Wilson'}),
            AvatarGroupOverflow({count: 2}),
          ]}),
          Avatar({name: 'Solo Tip'}),
          Avatar({name: 'Solo NoTip', tooltip: false}),
          InternationalizationProvider({
            get locale() { return rtl() ? 'ar' : 'en'; },
            children: [
              AvatarGroup({size: 'md', label: 'Interactive team', children: [
                Avatar({name: 'Alice Link', href: 'https://example.com/alice', onClick: e => { e.preventDefault(); log.set('alice'); }}),
                Avatar({name: 'Bob Button', onClick: () => log.set('bob')}),
                AvatarGroupOverflow({count: 3, onClick: () => log.set('overflow')}),
              ]}),
            ],
          }),
          Button({label: 'Toggle RTL', onClick: () => rtl.set(!rtl())}),
          Text({get children() { return 'Log ' + log() + ' rtl=' + rtl(); }}),
        ] : []),
      ];
    },
  });
});
"#,
    )?;

    let styles = observe_styles(&mut app);
    app.wait_for("role:button[Mount groups]")?;
    app.press("role:button[Mount groups]")?;
    app.wait_for("role:group[Five members]")?;
    app.wait_for("role:group[Interactive team]")?;

    // Member Avatars and AvatarGroupOverflow both render 52x52 outer, 212px total width for 5.
    let group_layout = app
        .screen()
        .layout("role:group[Five members]")?
        .ok_or("missing Five members layout")?;
    let member_layout = app
        .screen()
        .layout("role:image[Alex Daniels]")?
        .ok_or("missing Alex Daniels layout")?;
    let overflow_layout = app
        .screen()
        .layout("role:image[2 more]")?
        .ok_or("missing 2 more layout")?;
    assert!(
        (member_layout.bounds.size.width.0 - 52.0).abs() < 1.0,
        "grouped lg Avatar outer width should be 52px, got {}",
        member_layout.bounds.size.width.0
    );
    assert!(
        (overflow_layout.bounds.size.width.0 - 52.0).abs() < 1.0,
        "AvatarGroupOverflow lg outer width should be 52px, got {}",
        overflow_layout.bounds.size.width.0
    );
    assert!(
        (group_layout.bounds.size.width.0 - 212.0).abs() < 2.0,
        "5 lg avatars should span 212px, got {}",
        group_layout.bounds.size.width.0
    );

    // Purely static group has no keyboard hint; interactive group exposes described_by hint.
    assert!(
        app.screen()
            .accessibility_described_by("role:group[Five members]")?
            .is_none()
    );
    assert!(
        app.screen()
            .accessibility_described_by("role:group[Interactive team]")?
            .is_some(),
        "Interactive AvatarGroup must expose described_by keyboard hint"
    );

    // Interactive AvatarGroupOverflow and interactive Avatars expose pointer cursor.
    assert_eq!(
        style_of(&app, &styles, "role:link[Alice Link]")?.cursor,
        Cursor::Pointer
    );
    assert_eq!(
        style_of(&app, &styles, "role:button[Bob Button]")?.cursor,
        Cursor::Pointer
    );
    assert_eq!(
        style_of(&app, &styles, "role:button[3 more]")?.cursor,
        Cursor::Pointer
    );

    // Tab 1 focuses 'Mount groups'; Tab 2 skips static group members and lands on standalone Solo Tip
    // (opening its tooltip on keyboard focus).
    app.press_key("tab")?;
    app.press_key("tab")?;
    app.wait_for("Solo Tip")?;
    app.press_key("return")?;
    app.wait_for("Log none rtl=false")?;

    // Tab 3 skips Solo NoTip (tooltip=false) and lands on Alice Link inside Interactive team.
    app.press_key("tab")?;
    app.press_key("return")?;
    app.wait_for("Log alice rtl=false")?;

    // LTR arrow navigation: Right -> Bob -> Overflow -> wrap to Alice.
    app.press_key("right")?;
    app.press_key("return")?;
    app.wait_for("Log bob rtl=false")?;
    app.press_key("right")?;
    app.press_key("return")?;
    app.wait_for("Log overflow rtl=false")?;
    app.press_key("right")?;
    app.press_key("return")?;
    app.wait_for("Log alice rtl=false")?;

    // Toggle RTL (pointer press blurs keyboard focus), then Tab back to Alice Link
    // (Tab 1: Mount groups, Tab 2: Solo Tip, Tab 3: Interactive team roving stop = Alice Link).
    // Verify ArrowLeft advances to Bob and ArrowRight moves back to Alice in RTL.
    app.press("role:button[Toggle RTL]")?;
    app.wait_for("Log alice rtl=true")?;
    app.press_key("tab")?;
    app.press_key("tab")?;
    app.press_key("tab")?;
    app.press_key("left")?;
    app.press_key("return")?;
    app.wait_for("Log bob rtl=true")?;
    app.press_key("right")?;
    app.press_key("return")?;
    app.wait_for("Log alice rtl=true")?;
    Ok(())
}

#[test]
fn collapsible_chevron_style_animation_typography_cursor_and_nested_reset() -> Result<(), String> {
    #[component]
    fn CollapsibleScene() -> impl IntoElement {
        view()
            .w(px(420.))
            .child(
                collapsible()
                    .trigger("Standalone Details")
                    .default_is_open(false)
                    .children(Some(NodeContent::from("Standalone body"))),
            )
            .child(
                collapsible()
                    .trigger("Leading Section")
                    .chevron_position(Some(ChevronPosition::Start))
                    .default_is_open(false)
                    .children(Some(NodeContent::from("Leading body"))),
            )
            .child(
                collapsible()
                    .trigger("Disabled Section")
                    .is_disabled(true)
                    .default_is_open(false)
                    .children(Some(NodeContent::from("Locked body"))),
            )
            .child(
                collapsible_group()
                    .group_type(CollapsibleGroupType::Single)
                    .has_dividers(true)
                    .density(Some(ChatDensity::Spacious))
                    .chevron_position(Some(ChevronPosition::Start))
                    .default_value(Some(astryx_nsh::CollapsibleValue::Single("outer".into())))
                    .children(NodeContent::new(|| {
                        collapsible()
                            .trigger("Outer Grouped")
                            .value(Some("outer".into()))
                            .children(Some(NodeContent::new(|| {
                                collapsible()
                                    .trigger("Nested Child")
                                    .default_is_open(false)
                                    .children(Some(NodeContent::from("Nested body")))
                            })))
                    })),
            )
    }

    let mut config = EngineConfig::new(windowed_root::<CollapsibleScene>());
    config.environment.os = Os::Linux;
    config.environment.idiom = Idiom::Desktop;
    let mut app = Headless::start(config).map_err(|e| e.to_string())?;
    let styles = observe_styles(&mut app);

    app.wait_for("role:button[Standalone Details]")?;

    // Enabled trigger: pointer cursor, 17px semibold typography.
    let details_style = style_of(&app, &styles, "role:button[Standalone Details]")?;
    assert_eq!(details_style.cursor, Cursor::Pointer);
    let details_text = app.screen().span_style("text:Standalone Details")?;
    assert_eq!(details_text.font_size, px(17.));
    assert_eq!(details_text.font_weight, 600);

    // Disabled trigger: default cursor, opacity 0.5, aria-disabled, press blocked.
    let disabled_style = style_of(&app, &styles, "role:button[Disabled Section]")?;
    assert_eq!(disabled_style.cursor, Cursor::Default);
    assert!((disabled_style.opacity - 0.5).abs() < 0.01);
    assert!(
        app.screen()
            .accessibility(Some("role:button[Disabled Section]"))?
            .expect("disabled a11y")
            .disabled
    );
    assert!(app.press("role:button[Disabled Section]").is_err());
    assert!(!app.screen().shows("Locked body"));

    // Toggle Standalone Details and Leading Section.
    app.press("role:button[Standalone Details]")?;
    app.wait_for("Standalone body")?;
    app.press("role:button[Leading Section]")?;
    app.wait_for("Leading body")?;

    // Outer grouped trigger inherits Spacious padding (py = 12px) and Start chevron.
    // Nested child inside Outer Grouped MUST reset group presentation context: py = 0px and End chevron.
    let outer_trigger = app
        .screen()
        .layout("role:button[Outer Grouped]")?
        .ok_or("missing Outer Grouped layout")?;
    let nested_trigger = app
        .screen()
        .layout("role:button[Nested Child]")?
        .ok_or("missing Nested Child layout")?;
    assert!(
        outer_trigger.bounds.size.height.0 - nested_trigger.bounds.size.height.0 >= 20.0,
        "Outer Spacious trigger ({:.1}px) must be taller than reset Nested trigger ({:.1}px)",
        outer_trigger.bounds.size.height.0,
        nested_trigger.bounds.size.height.0
    );
    let outer_text = app
        .screen()
        .layout("text:Outer Grouped")?
        .ok_or("missing Outer Grouped text layout")?;
    let nested_text = app
        .screen()
        .layout("text:Nested Child")?
        .ok_or("missing Nested Child text layout")?;
    assert!(
        outer_text.bounds.origin.x.0 - outer_trigger.bounds.origin.x.0 >= 20.0,
        "Outer trigger should have leading chevron before text"
    );
    assert!(
        nested_text.bounds.origin.x.0 - nested_trigger.bounds.origin.x.0 < 4.0,
        "Nested trigger must reset chevronPosition back to trailing 'end'"
    );
    Ok(())
}

#[test]
fn command_palette_inline_card_non_focusable_options_inline_close_and_spinner_delay()
-> Result<(), String> {
    let mut app = js_app(
        r#"
import {mount, View, Text, signal} from 'nsh';
import {Button, CommandPalette} from 'astryx-nsh/native';
mount(() => {
  const chosen = signal('none');
  const afterClicks = signal(0);
  const pending = signal(null);
  const items = [
    {id: 'home', label: 'Home'},
    {id: 'settings', label: 'Settings'},
    {id: 'dashboard', label: 'Dashboard'},
  ];
  const source = {
    bootstrap: () => items,
    search: query => {
      if (query === 'slow') {
        return new Promise(resolve => { pending.set(() => resolve([{id: 'done', label: 'Done'}])); });
      }
      const lower = query.toLowerCase();
      return items.filter(i => i.label.toLowerCase().includes(lower));
    },
  };
  return View({style: {width: 800, height: 600}, children: [
    CommandPalette({
      isOpen: true,
      isInline: true,
      onOpenChange: () => {},
      searchSource: source,
      onValueChange: v => chosen.set(v),
    }),
    Button({label: 'After palette', onClick: () => afterClicks.update(n => n + 1)}),
    Button({label: 'Resolve slow', onClick: () => { const fn = pending(); if (fn) { pending.set(null); fn(); } }}),
    Text({get children() { return 'Chosen ' + chosen() + ' after=' + afterClicks(); }}),
  ]});
});
"#,
    )?;

    let styles = observe_styles(&mut app);
    app.wait_for("role:option[Home]")?;

    // Inline card renders at 640px width with 12px radius and 1px border.
    let card_layout = app
        .screen()
        .layout("role:group[Command palette]")?
        .ok_or("missing inline CommandPalette card group")?;
    assert!(
        (card_layout.bounds.size.width.0 - 640.0).abs() < 2.0,
        "inline CommandPalette should default to 640px wide, got {}",
        card_layout.bounds.size.width.0
    );
    let card_style = style_of(&app, &styles, "role:group[Command palette]")?;
    assert_eq!(card_style.border_radius, px(12.));
    assert_eq!(card_style.borders.widths.top, px(1.));

    // Option uses theme::radius_inner() (6px) and pointer cursor.
    let home_style = style_of(&app, &styles, "role:option[Home]")?;
    assert_eq!(home_style.border_radius, px(theme::RADIUS_INNER));
    assert_eq!(home_style.cursor, Cursor::Pointer);

    // Tab 1 focuses the combobox input; Tab 2 skips all non-focusable options and lands
    // directly on 'After palette' button!
    app.press_key("tab")?;
    app.press_key("tab")?;
    app.press_key("space")?;
    app.wait_for("Chosen none after=1")?;

    // Shift+Tab back to input -> ArrowDown + Enter selects Home and clears inline results to bootstrap empty text.
    app.press_key("shift+tab")?;
    app.press_key("down")?;
    app.press_key("return")?;
    app.wait_for("Chosen home after=1")?;
    app.wait_for("Type to search")?;
    assert!(!app.screen().matches("role:option[Home]")?);

    // Typing after inline close resumes searching immediately.
    app.type_text("role:combobox[Search commands]", "set")?;
    app.wait_for("role:option[Settings]")?;

    // Escape in inline mode also clears results to 'Type to search'.
    app.press_key("escape")?;
    app.wait_for("Type to search")?;
    assert!(!app.screen().matches("role:option[Settings]")?);

    // Slow search: spinner does NOT appear immediately (150ms anti-flicker delay), then settles cleanly.
    app.type_text("role:combobox[Search commands]", "slow")?;
    assert!(
        !app.screen().matches("role:progressbar")?,
        "Spinner must be delayed by 150ms to prevent flicker"
    );
    std::thread::sleep(Duration::from_millis(200));
    app.press("role:button[Resolve slow]")?;
    app.wait_for("role:option[Done]")?;
    Ok(())
}

#[test]
fn command_palette_modal_escape_cooperates_with_nested_popover_and_dialog_stack()
-> Result<(), String> {
    let mut app = js_app(
        r#"
import {mount, View, Text, signal} from 'nsh';
import {Button, CommandPalette, Popover} from 'astryx-nsh/native';
mount(() => {
  const paletteOpen = signal(true);
  const popOpen = signal(false);
  const source = {
    bootstrap: () => [{id: 'home', label: 'Home'}],
    search: () => [{id: 'home', label: 'Home'}],
  };
  return View({style: {width: 800, height: 600}, children: [
    CommandPalette({
      get isOpen() { return paletteOpen(); },
      onOpenChange: v => paletteOpen.set(v),
      searchSource: source,
      footer: Popover({
        get isOpen() { return popOpen(); },
        onOpenChange: v => popOpen.set(v),
        content: Text({children: 'Filter options body'}),
        children: Button({label: 'Palette filter'}),
      }),
    }),
    Text({get children() { return 'palette=' + paletteOpen() + ' pop=' + popOpen(); }}),
  ]});
});
"#,
    )?;

    app.wait_for("role:option[Home]")?;
    app.wait_for("palette=true pop=false")?;

    // Open nested Popover inside modal CommandPalette.
    app.press("role:button[Palette filter]")?;
    app.wait_for("Filter options body")?;
    app.wait_for("palette=true pop=true")?;

    // First Escape closes ONLY the nested Popover; modal CommandPalette stays open!
    app.press_key("escape")?;
    app.wait_for("palette=true pop=false")?;
    assert!(app.screen().matches("role:combobox[Search commands]")?);

    // Focus back on CommandPalette input and press Escape -> Dialog stack dismisses CommandPalette.
    app.press("role:combobox[Search commands]")?;
    app.press_key("escape")?;
    app.wait_for("palette=false pop=false")?;
    Ok(())
}
