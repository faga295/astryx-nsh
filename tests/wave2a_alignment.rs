#![cfg(not(target_arch = "wasm32"))]

use astryx_nsh::{
    AvatarSize, ButtonClickHandler, CallbackProp, ChatDensity, ChevronPosition,
    CollapsibleGroupType, ContentRenderer, LinkComponentType, LinkRenderProps, NodeContent,
    SearchSource, SearchableItem, avatar, avatar_group, avatar_group_overflow, button, collapsible,
    collapsible_group, command_palette, command_palette_input, dialog, theme,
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
    js_app_sized(source, None)
}

fn js_app_sized(source: &str, window: Option<(f32, f32)>) -> Result<Headless, String> {
    let mut config = EngineConfig::new(Bundle::source(source.to_owned()));
    config.ui_sets = astryx_nsh::package_ui_sets();
    config.environment.os = Os::Linux;
    config.environment.idiom = Idiom::Desktop;
    if let Some((w, h)) = window {
        config.environment.window = size(px(w), px(h));
    }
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

#[test]
fn avatar_custom_link_component_renders_in_js_and_roves_in_group() -> Result<(), String> {
    // 1. JS/TSX custom LinkComponentType via `as` and `<LinkProvider>` renders cleanly without PropError.
    let mut app = js_app_sized(
        r#"
import {mount, View, Text, signal} from 'nsh';
import {Avatar, LinkProvider} from 'astryx-nsh/native';
mount(() => {
  const calls = signal(0);
  const CustomLink = (p) => {
    calls.update(n => n + 1);
    return View({
      role: 'link',
      accessibilityLabel: p.label || 'Custom',
      focusable: true,
      children: [Text({children: 'CUSTOM_RENDERED:' + p.href}), p.children],
    });
  };
  return View({style: {width: 600, alignItems: 'flex-start'}, children: [
    Avatar({name: 'Alice Custom', href: '/users/alice', as: CustomLink}),
    LinkProvider({
      component: CustomLink,
      children: [
        Avatar({name: 'Bob Provider', href: '/users/bob'}),
      ],
    }),
    Text({get children() { return 'RendererCalls=' + calls(); }}),
  ]});
});
"#,
        Some((800.0, 600.0)),
    )?;

    app.wait_for("CUSTOM_RENDERED:/users/alice")?;
    app.wait_for("CUSTOM_RENDERED:/users/bob")?;
    app.wait_for("RendererCalls=2")?;
    assert!(app.screen().matches("role:link[Alice Custom]")?);
    assert!(app.screen().matches("role:link[Bob Provider]")?);
    assert!(app.screen().shows("AC"));
    assert!(app.screen().shows("BP"));

    // 2. Rust custom LinkComponentType inside AvatarGroup participates in bidirectional roving focus.
    #[component]
    fn RustCustomLinkGroupScene() -> impl IntoElement {
        let log = signal(SharedString::new_static("none"));
        let custom_link = LinkComponentType::Custom(ContentRenderer::new(
            move |p: &LinkRenderProps| {
                let dest = match &p.href {
                    Some(astryx_nsh::LinkDestination::Path(path)) => path.clone(),
                    _ => SharedString::new_static("?"),
                };
                let label = p.label.clone();
                view()
                    .role(AccessibilityRole::Link)
                    .optional_label(move || label.clone())
                    .focusable(true)
                    .on_press(move || log.set(format!("custom:{dest}").into()))
                    .child(p.children.render(nsh_core::NodeId::default(), "custom"))
            },
        ));
        view()
            .w(px(600.))
            .items_start()
            .child(button("Before").on_click(move || log.set("before".into())))
            .child(
                avatar_group()
                    .size(AvatarSize::Md)
                    .label("Rust custom group")
                    .child(
                        avatar()
                            .name("Alice Custom")
                            .href("/users/alice")
                            .link_as(Some(custom_link)),
                    )
                    .child(
                        avatar()
                            .name("Bob Button")
                            .click_handler(Some(ButtonClickHandler::new(move |_| {
                                log.set("bob".into());
                            }))),
                    )
                    .child(
                        avatar_group_overflow()
                            .count(2)
                            .click_handler(Some(ButtonClickHandler::new(move |_| {
                                log.set("overflow".into());
                            }))),
                    ),
            )
            .child(button("After").on_click(move || log.set("after".into())))
            .child(text(move || format!("Log={}", log.get())))
    }

    let mut config = EngineConfig::new(windowed_root::<RustCustomLinkGroupScene>());
    config.environment.os = Os::Linux;
    config.environment.idiom = Idiom::Desktop;
    let mut rust_app = Headless::start(config).map_err(|e| e.to_string())?;

    rust_app.wait_for("role:link[Alice Custom]")?;
    rust_app.wait_for("role:button[Bob Button]")?;

    rust_app.press_key("tab")?;
    rust_app.press_key("return")?;
    rust_app.wait_for("Log=before")?;

    // Tab enters AvatarGroup on Alice Custom -> delegates focus to custom link -> Return activates it.
    rust_app.press_key("tab")?;
    rust_app.press_key("return")?;
    rust_app.wait_for("Log=custom:/users/alice")?;

    // ArrowRight moves focus to Bob Button -> Return activates Bob.
    rust_app.press_key("right")?;
    rust_app.press_key("return")?;
    rust_app.wait_for("Log=bob")?;

    // ArrowLeft moves focus back to Alice Custom -> Return activates Alice again.
    rust_app.press_key("left")?;
    rust_app.press_key("return")?;
    rust_app.wait_for("Log=custom:/users/alice")?;
    Ok(())
}

#[test]
fn avatar_status_dot_ignores_empty_and_whitespace_labels() -> Result<(), String> {
    let mut app = js_app_sized(
        r#"
import {mount, View, Text} from 'nsh';
import {Avatar, AvatarStatusDot} from 'astryx-nsh/native';
mount(() => View({
  style: {width: 600, gap: 12},
  children: [
    Avatar({
      name: 'Ada Lovelace',
      status: AvatarStatusDot({variant: 'success', label: ''}),
    }),
    Avatar({
      name: 'Grace Hopper',
      status: AvatarStatusDot({variant: 'warning', label: '   '}),
    }),
    Avatar({
      status: AvatarStatusDot({variant: 'neutral', label: ''}),
    }),
    Text({children: 'READY_A11Y'}),
  ],
}));
"#,
        Some((800.0, 600.0)),
    )?;

    app.wait_for("READY_A11Y")?;
    assert!(app.screen().matches("role:image[Ada Lovelace]")?);
    assert!(!app.screen().matches("role:image[Ada Lovelace, ]")?);
    assert!(app.screen().matches("role:image[Grace Hopper]")?);
    assert!(!app.screen().matches("role:image[Grace Hopper,    ]")?);
    assert!(!app.screen().matches("role:image[]")?);
    Ok(())
}

#[test]
fn command_palette_keeps_footer_within_card_for_small_tall_and_percentage_max_heights()
-> Result<(), String> {
    // 1. Small explicit maxHeight=180 keeps default footer inside card bounds.
    let mut small = js_app_sized(
        r#"
import {mount, View} from 'nsh';
import {CommandPalette} from 'astryx-nsh/native';
mount(() => {
  const items = Array.from({length: 20}, (_, i) => ({id: 'item-' + i, label: 'Command Item ' + i}));
  const source = { bootstrap: () => items, search: () => items };
  return View({style: {width: 800, height: 800}, children: [
    CommandPalette({
      isOpen: true,
      isInline: true,
      label: 'Small MaxHeight Palette',
      maxHeight: 180,
      onOpenChange: () => {},
      searchSource: source,
    }),
  ]});
});
"#,
        Some((900.0, 800.0)),
    )?;
    small.wait_for("role:option[Command Item 0]")?;
    small.wait_for("text:Navigate")?;
    let small_card = small
        .screen()
        .layout("role:group[Small MaxHeight Palette]")?
        .ok_or("missing small card")?
        .bounds;
    let small_footer = small
        .screen()
        .layout("text:Navigate")?
        .ok_or("missing small footer")?
        .bounds;
    assert!(
        small_footer.origin.y.0 + small_footer.size.height.0
            <= small_card.origin.y.0 + small_card.size.height.0 + 1.0,
        "maxHeight=180 footer overflowed card: footer={small_footer:?} card={small_card:?}"
    );

    // 2. Default maxHeight=480 with tall multi-row custom footer keeps footer inside card bounds.
    let mut tall = js_app_sized(
        r#"
import {mount, View, Text} from 'nsh';
import {Button, CommandPalette} from 'astryx-nsh/native';
mount(() => {
  const items = Array.from({length: 20}, (_, i) => ({id: 'item-' + i, label: 'Command Item ' + i}));
  const source = { bootstrap: () => items, search: () => items };
  return View({style: {width: 800, height: 800}, children: [
    CommandPalette({
      isOpen: true,
      isInline: true,
      label: 'Tall Footer Palette',
      maxHeight: 480,
      onOpenChange: () => {},
      searchSource: source,
      footer: View({
        testID: 'tall-footer',
        children: [
          Button({label: 'Footer Row 1'}),
          Button({label: 'Footer Row 2'}),
          Button({label: 'Footer Row 3'}),
          Text({children: 'TALL_FOOTER_BOTTOM'}),
        ],
      }),
    }),
  ]});
});
"#,
        Some((900.0, 800.0)),
    )?;
    tall.wait_for("TALL_FOOTER_BOTTOM")?;
    let tall_card = tall
        .screen()
        .layout("role:group[Tall Footer Palette]")?
        .ok_or("missing tall card")?
        .bounds;
    let tall_footer = tall
        .screen()
        .layout("id:tall-footer")?
        .ok_or("missing tall footer")?
        .bounds;
    assert!(
        tall_footer.origin.y.0 + tall_footer.size.height.0
            <= tall_card.origin.y.0 + tall_card.size.height.0 + 1.0,
        "tall custom footer overflowed card: footer={tall_footer:?} card={tall_card:?}"
    );

    // 3. Inline percentage maxHeight='30%' keeps footer inside 270px card bounds.
    let mut inline_pct = js_app_sized(
        r#"
import {mount, View} from 'nsh';
import {CommandPalette} from 'astryx-nsh/native';
mount(() => {
  const items = Array.from({length: 16}, (_, i) => ({id: 'cmd-' + i, label: 'Command item ' + i}));
  const source = { bootstrap: () => items, search: () => items };
  return View({style: {width: 800, height: 900}, children: [
    CommandPalette({
      isOpen: true,
      isInline: true,
      label: 'Pct palette',
      maxHeight: '30%',
      onOpenChange: () => {},
      searchSource: source,
    }),
  ]});
});
"#,
        Some((800.0, 900.0)),
    )?;
    inline_pct.wait_for("role:option[Command item 15]")?;
    inline_pct.wait_for("text:Navigate")?;
    let ip_card = inline_pct
        .screen()
        .layout("role:group[Pct palette]")?
        .ok_or("missing pct card")?
        .bounds;
    let ip_footer = inline_pct
        .screen()
        .layout("text:Navigate")?
        .ok_or("missing pct footer")?
        .bounds;
    assert!(
        ip_footer.origin.y.0 + ip_footer.size.height.0
            <= ip_card.origin.y.0 + ip_card.size.height.0 + 1.0,
        "inline maxHeight='30%' footer overflowed card: footer={ip_footer:?} card={ip_card:?}"
    );

    // 4. Modal percentage maxHeight='30%' keeps footer inside modal card bounds.
    let mut modal_pct = js_app_sized(
        r#"
import {mount, View} from 'nsh';
import {CommandPalette} from 'astryx-nsh/native';
mount(() => {
  const items = Array.from({length: 20}, (_, i) => ({id: 'item-' + i, label: 'Command Item ' + i}));
  const source = { bootstrap: () => items, search: () => items };
  return View({style: {width: 800, height: 800}, children: [
    CommandPalette({
      isOpen: true,
      isInline: false,
      label: 'Modal Percent Palette',
      maxHeight: '30%',
      onOpenChange: () => {},
      searchSource: source,
    }),
  ]});
});
"#,
        Some((900.0, 800.0)),
    )?;
    modal_pct.wait_for("role:option[Command Item 0]")?;
    modal_pct.wait_for("text:Navigate")?;
    let mp_card = modal_pct
        .screen()
        .layout("role:group")?
        .ok_or("missing modal card")?
        .bounds;
    let mp_footer = modal_pct
        .screen()
        .layout("text:Navigate")?
        .ok_or("missing modal footer")?
        .bounds;
    assert!(
        mp_footer.origin.y.0 + mp_footer.size.height.0
            <= mp_card.origin.y.0 + mp_card.size.height.0 + 1.0,
        "modal maxHeight='30%' footer overflowed card: footer={mp_footer:?} card={mp_card:?}"
    );
    Ok(())
}

#[test]
fn avatar_js_custom_link_children_only_preserves_full_hit_box_and_clicks() -> Result<(), String> {
    let mut app = js_app(
        r#"
import {mount, View, Text, signal} from 'nsh';
import {Avatar, AvatarLinkContent, NativeRouterLink} from 'astryx-nsh/native';
mount(() => {
  const calls = signal(0);
  const clickedView = signal('none');
  const clickedNative = signal('none');
  const ViewRouterLink = (p) => {
    calls.update(n => n + 1);
    return View({
      testID: 'alice-link',
      role: 'link',
      accessibilityLabel: p.label || 'Custom',
      focusable: true,
      onPress: (e) => {
        if (p.onClick) p.onClick(e);
        clickedView.set(String(p.href));
      },
      children: p.children,
    });
  };
  const NativeAnchorRouterLink = (p) => {
    calls.update(n => n + 1);
    return NativeRouterLink({
      ...p,
      as: 'a',
      onClick: (e) => {
        if (p.onClick) p.onClick(e);
        clickedNative.set(String(p.href));
      },
    });
  };
  return View({
    testID: 'stage',
    style: {width: 300, height: 200, alignItems: 'flex-start', gap: 10},
    children: [
      Avatar({
        name: 'Alice ViewLink',
        href: '/users/alice',
        size: 'md',
        as: ViewRouterLink,
        __linkContent: AvatarLinkContent({}),
      }),
      Avatar({
        name: 'Bob NativeLink',
        href: '/users/bob',
        size: 'md',
        as: NativeAnchorRouterLink,
        __linkContent: AvatarLinkContent({}),
      }),
      Text({get children() { return 'Calls=' + calls() + ' View=' + clickedView() + ' Native=' + clickedNative(); }}),
    ],
  });
});
"#,
    )?;

    app.wait_for("Calls=2 View=none Native=none")?;
    app.wait(Duration::from_millis(50))?;

    let alice_bounds = app
        .screen()
        .layout_nodes()
        .into_iter()
        .find(|n| n.test_id.as_deref() == Some("alice-link"))
        .map(|n| n.bounds);
    assert!(
        alice_bounds.is_some_and(|b| b.size.width.0 >= 35.0 && b.size.height.0 >= 35.0),
        "ViewRouterLink collapsed: alice_bounds={alice_bounds:?}"
    );
    app.press("role:link[Alice ViewLink]")?;
    app.press("role:link[Bob NativeLink]")?;
    app.wait_for("Calls=2 View=/users/alice Native=/users/bob")?;
    Ok(())
}

#[test]
fn avatar_js_custom_link_tracks_status_dot_and_reactive_prop_updates() -> Result<(), String> {
    let mut app = js_app(
        r#"
import {mount, View, Text, signal} from 'nsh';
import {Avatar, AvatarLinkContent, AvatarStatusDot, Button} from 'astryx-nsh/native';
mount(() => {
  const user = signal('alice');
  const statusLabel = signal('Online');
  const CustomLink = (p) => View({
    role: 'link',
    accessibilityLabel: p.label,
    focusable: true,
    children: [Text({children: 'DEST=' + p.href + '|LABEL=' + p.label}), p.children],
  });
  return View({
    style: {width: 360, alignItems: 'flex-start'},
    children: [
      Avatar({
        get name() { return user() === 'alice' ? 'Alice' : 'Bob'; },
        get href() { return '/users/' + user(); },
        as: CustomLink,
        __linkContent: AvatarLinkContent({}),
        status: AvatarStatusDot({
          variant: 'success',
          get label() { return statusLabel(); },
        }),
      }),
      Button({label: 'Switch user', onClick: () => user.set('bob')}),
      Button({label: 'Switch status', onClick: () => statusLabel.set('Busy')}),
    ],
  });
});
"#,
    )?;

    app.wait_for("role:link[Alice, Online]")?;
    app.wait_for("DEST=/users/alice|LABEL=Alice, Online")?;

    app.press("role:button[Switch user]")?;
    app.press("role:button[Switch status]")?;
    app.wait_for("role:link[Bob, Busy]")?;
    app.wait_for("DEST=/users/bob|LABEL=Bob, Busy")?;
    Ok(())
}

#[test]
fn avatar_group_custom_links_preserve_single_tab_stop_shift_tab_and_non_focusable_guard()
-> Result<(), String> {
    // 1. JS <LinkProvider> + <AvatarGroup> exposes a single Tab stop in forward traversal.
    let mut js = js_app(
        r#"
import {mount, View, Text, signal} from 'nsh';
import {Avatar, AvatarGroup, Button, LinkProvider} from 'astryx-nsh/native';
mount(() => {
  const log = signal('none');
  const calls = signal(0);
  const RouterLink = (p) => {
    calls.update(n => n + 1);
    const dest = String(p.href);
    return View({
      role: 'link',
      accessibilityLabel: p.label,
      focusable: true,
      style: {width: 36, height: 36},
      onPress: () => log.set('link:' + dest),
      children: p.children,
    });
  };
  return View({
    style: {width: 360, alignItems: 'flex-start'},
    children: [
      Button({label: 'Before', onClick: () => log.set('before')}),
      LinkProvider({
        component: RouterLink,
        children: [
          AvatarGroup({
            label: 'Team',
            children: [
              Avatar({name: 'Alice', href: '/alice'}),
              Avatar({name: 'Bob', href: '/bob'}),
              Avatar({name: 'Carol', href: '/carol'}),
            ],
          }),
        ],
      }),
      Button({label: 'After', onClick: () => log.set('after')}),
      Text({get children() { return 'Calls=' + calls() + ' Log=' + log(); }}),
    ],
  });
});
"#,
    )?;

    js.wait_for("Calls=3 Log=none")?;
    js.press_key("tab")?;
    js.press_key("return")?;
    js.wait_for("Calls=3 Log=before")?;

    js.press_key("tab")?;
    js.press_key("return")?;
    js.wait_for("Calls=3 Log=link:/alice")?;

    js.press_key("tab")?;
    js.press_key("return")?;
    js.wait_for("Calls=3 Log=after")?;

    // 2. Rust mixed group: Shift+Tab from active stop Bob exits directly to Before.
    #[component]
    fn MixedGroupScene() -> impl IntoElement {
        let log = signal(SharedString::new_static("none"));
        let custom_link = LinkComponentType::Custom(ContentRenderer::new(
            move |p: &LinkRenderProps| {
                let label = p.label.clone();
                view()
                    .role(AccessibilityRole::Link)
                    .optional_label(move || label.clone())
                    .focusable(true)
                    .on_press(move || log.set("alice".into()))
                    .child(p.children.render(nsh_core::NodeId::default(), "custom"))
            },
        ));
        view()
            .w(px(360.))
            .items_start()
            .child(button("Before").on_click(move || log.set("before".into())))
            .child(
                avatar_group()
                    .size(AvatarSize::Md)
                    .label("Mixed group")
                    .child(
                        avatar()
                            .name("Alice Custom")
                            .href("/users/alice")
                            .link_as(Some(custom_link)),
                    )
                    .child(avatar().name("Bob Button").click_handler(Some(
                        ButtonClickHandler::new(move |_| log.set("bob".into())),
                    ))),
            )
            .child(button("After").on_click(move || log.set("after".into())))
            .child(text(move || format!("Log={}", log.get())))
    }

    let mut config = EngineConfig::new(windowed_root::<MixedGroupScene>());
    config.environment.os = Os::Linux;
    config.environment.idiom = Idiom::Desktop;
    let mut rust_app = Headless::start(config).map_err(|e| e.to_string())?;

    rust_app.wait_for("Log=none")?;
    rust_app.press_key("tab")?;
    rust_app.press_key("return")?;
    rust_app.wait_for("Log=before")?;
    rust_app.press_key("tab")?;
    rust_app.press_key("return")?;
    rust_app.wait_for("Log=alice")?;
    rust_app.press_key("right")?;
    rust_app.press_key("return")?;
    rust_app.wait_for("Log=bob")?;
    rust_app.press_key("tab")?;
    rust_app.press_key("return")?;
    rust_app.wait_for("Log=after")?;
    rust_app.press_key("shift+tab")?;
    rust_app.press_key("shift+tab")?;
    rust_app.press_key("return")?;
    rust_app.wait_for("Log=before")?;

    // 3. Non-focusable custom link inside AvatarGroup never skips the group to After.
    #[component]
    fn NonFocusableCustomLinkScene() -> impl IntoElement {
        let log = signal(SharedString::new_static("none"));
        let custom_link = LinkComponentType::Custom(ContentRenderer::new(
            move |p: &LinkRenderProps| {
                let label = p.label.clone();
                view()
                    .role(AccessibilityRole::Link)
                    .optional_label(move || label.clone())
                    .focusable(false)
                    .on_press(move || log.set("alice".into()))
                    .child(p.children.render(nsh_core::NodeId::default(), "custom"))
            },
        ));
        view()
            .w(px(360.))
            .items_start()
            .child(button("Before").on_click(move || log.set("before".into())))
            .child(
                avatar_group()
                    .size(AvatarSize::Md)
                    .child(
                        avatar()
                            .name("Alice NonFocus")
                            .href("/users/alice")
                            .link_as(Some(custom_link)),
                    )
                    .child(avatar().name("Bob Button").click_handler(Some(
                        ButtonClickHandler::new(move |_| log.set("bob".into())),
                    ))),
            )
            .child(button("After").on_click(move || log.set("after".into())))
            .child(text(move || format!("Log={}", log.get())))
    }

    let mut nf_cfg = EngineConfig::new(windowed_root::<NonFocusableCustomLinkScene>());
    nf_cfg.environment.os = Os::Linux;
    nf_cfg.environment.idiom = Idiom::Desktop;
    let mut nf_app = Headless::start(nf_cfg).map_err(|e| e.to_string())?;
    nf_app.wait_for("Log=none")?;
    nf_app.press_key("tab")?;
    nf_app.press_key("return")?;
    nf_app.wait_for("Log=before")?;
    nf_app.press_key("tab")?;
    nf_app.press_key("return")?;
    assert!(
        !nf_app.screen().shows("Log=after"),
        "non-focusable custom link skipped AvatarGroup to After: {:?}",
        nf_app.screen().texts()
    );
    nf_app.press_key("right")?;
    nf_app.press_key("return")?;
    nf_app.wait_for("Log=bob")?;
    Ok(())
}

#[test]
fn command_palette_isolates_container_padding_and_nested_inline_dialog_context()
-> Result<(), String> {
    // Part A: Modal CommandPalette inside a padded Card isolates ContainerPadding & ListContainerPadding.
    let mut app = js_app(
        r#"
import {mount, View, Text} from 'nsh';
import {Card, CommandPalette, Divider} from 'astryx-nsh/native';
mount(() => {
  const items = [{id: 'a', label: 'Alpha'}];
  const source = { bootstrap: () => items, search: () => items };
  return View({
    style: {width: 390, height: 600},
    children: [
      Card({
        padding: 8,
        children: CommandPalette({
          isOpen: true,
          isInline: false,
          label: 'Palette In Padded Card',
          onOpenChange: () => {},
          searchSource: source,
          footer: View({
            testID: 'bleed-wrap',
            children: [
              Divider({isFullBleed: true}),
              Text({children: 'FOOTER_READY'}),
            ],
          }),
        }),
      }),
    ],
  });
});
"#,
    )?;
    app.wait_for("FOOTER_READY")?;
    let bleed_wrap = app
        .screen()
        .layout("id:bleed-wrap")?
        .ok_or("missing bleed-wrap")?
        .bounds;
    let overflowing_divider = app.screen().layout_nodes().into_iter().find(|n| {
        (n.bounds.origin.y.0 - bleed_wrap.origin.y.0).abs() < 2.0
            && n.bounds.size.width.0 > bleed_wrap.size.width.0 + 2.0
    });
    assert!(
        overflowing_divider.is_none(),
        "Divider overflowed CommandPalette modal card: {overflowing_divider:?} vs {bleed_wrap:?}"
    );

    // Part B: Modal CommandPalette inside an inline Dialog still auto-focuses CommandPaletteInput.
    #[component]
    fn RustInlineDialogHostScene() -> impl IntoElement {
        let log = signal(SharedString::new_static("none"));
        let items = vec![SearchableItem {
            id: "alpha".into(),
            label: "Alpha Command".into(),
            ..Default::default()
        }];
        let items_b = items.clone();
        let source = SearchSource {
            bootstrap: CallbackProp::sync(move |()| items.clone()),
            search: CallbackProp::sync(move |_| items_b.clone()),
            cancel: None,
        };
        view().w(px(390.)).h(px(600.)).child(
            dialog("Inline host dialog")
                .is_open(Some(true))
                .is_inline(true)
                .children(NodeContent::new(move || {
                    let source = source.clone();
                    command_palette()
                        .is_open(true)
                        .is_inline(false)
                        .search_source(source)
                        .input(NodeContent::new(move || {
                            command_palette_input().start_content(NodeContent::new(move || {
                                button("Scope").on_click(move || log.set("scope-button".into()))
                            }))
                        }))
                        .on_value_change(move |v: &SharedString| log.set(v.clone()))
                }))
                .child(text(move || format!("Action={}", log.get()))),
        )
    }

    let mut config = EngineConfig::new(windowed_root::<RustInlineDialogHostScene>());
    config.environment.os = Os::Linux;
    config.environment.idiom = Idiom::Desktop;
    let mut rust_app = Headless::start(config).map_err(|e| e.to_string())?;
    rust_app.wait_for("role:option[Alpha Command]")?;
    rust_app.press_key("down")?;
    rust_app.press_key("return")?;
    rust_app.wait_for("Action=alpha")?;
    Ok(())
}
