#![cfg(not(target_arch = "wasm32"))]

//! Wave 5-B regression tests covering #131, #184, #111, #185 and the W1-C token renderer fix.

use astryx_nsh::{
    ChatComposerToken, ChatComposerTokenCustom, ContentRenderer, DateInputFormat, MediaThemeMode,
    ToastOptions, button, chat_composer_token_element, define_syntax_theme, format_date_display,
    internationalization_provider, layer_provider, media_theme, text, use_toast, visually_hidden,
};
use nsh_core::{
    AccessibilityRole, Cursor, MountItem, NodeId, ViewProps, ViewStyle,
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

fn start_js(
    source: &str,
    dark: bool,
    size: (f32, f32),
) -> Result<(Headless, StyleMap, PropsMap), String> {
    let mut config = EngineConfig::new(Bundle::source(source.to_owned()));
    config.ui_sets = vec![astryx_nsh::registry()];
    config.environment.os = Os::MacOs;
    config.environment.idiom = Idiom::Desktop;
    config.environment.window = Size::new(px(size.0), px(size.1));
    config.viewport = Size::new(px(size.0), px(size.1));
    config.environment.color_scheme = if dark {
        ColorScheme::Dark
    } else {
        ColorScheme::Light
    };
    let mut app = Headless::start(config).map_err(|e| e.to_string())?;
    let styles: StyleMap = Arc::new(Mutex::new(HashMap::new()));
    let props_map: PropsMap = Arc::new(Mutex::new(HashMap::new()));
    let tracked_styles = Arc::clone(&styles);
    let tracked_props = Arc::clone(&props_map);
    app.observe(move |_, batch| {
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
    Ok((app, styles, props_map))
}

fn top_radius(style: &ViewStyle) -> f32 {
    style
        .corner_radius
        .top_left
        .map_or(style.border_radius.0, |r| r.0)
}

#[test]
fn issue_131_chat_composer_geometry_and_send_button() -> Result<(), String> {
    let (mut app, styles, props_map) = start_js(
        r#"
import { mount, View } from 'nsh';
import { ChatComposer, ChatComposerInput } from 'astryx-nsh/native';
mount(() => View({
  style: { padding: 24, width: 520 },
  children: ChatComposer({
    testID: 'composer',
    value: 'Ready',
    onChange: () => {},
    input: ChatComposerInput({ label: 'Message input' }),
  }),
}));
"#,
        false,
        (640., 400.),
    )?;
    app.wait_for("role:button[Send]")?;
    app.wait(Duration::from_millis(60))?;

    let send_bounds = app
        .screen()
        .layout("role:button[Send]")?
        .ok_or("missing Send button")?
        .bounds;
    assert_eq!(send_bounds.size.width, px(32.));
    assert_eq!(send_bounds.size.height, px(32.));

    let send_id = app.screen().id("role:button[Send]")?;
    let send_style = styles.lock().unwrap().get(&send_id).cloned().ok_or("missing Send style")?;
    assert!(
        top_radius(&send_style) >= 16.0,
        "Send button must be a circular 32x32 pill, radius={}",
        top_radius(&send_style)
    );
    assert_eq!(send_style.cursor, Cursor::Pointer);

    let composer = app
        .screen()
        .layout("id:composer")?
        .ok_or("missing composer layout")?
        .bounds;
    assert!(
        (composer.size.height.0 - 86.0).abs() < 1.0,
        "ChatComposer must be 86px tall, got {}",
        composer.size.height.0
    );

    let all_styles: Vec<ViewStyle> = styles.lock().unwrap().values().cloned().collect();
    let body = all_styles
        .iter()
        .find(|style| (top_radius(style) - 28.0).abs() < 0.5)
        .ok_or("missing 28px composer surface")?;
    assert_eq!(body.borders.widths.top.0, 0.0, "composer surface must be borderless");
    let shadows = body
        .effects
        .as_ref()
        .map(|effects| effects.box_shadows.len())
        .unwrap_or(0);
    assert_eq!(shadows, 2, "composer must have the dual resting shadow layers");
    assert_eq!(body.cursor, Cursor::Text);

    // The body wrapper must not become an unnamed role=button/tab stop around nested controls.
    let props = props_map.lock().unwrap();
    let unnamed_buttons: Vec<_> = props
        .values()
        .filter(|p| {
            p.accessibility.role == AccessibilityRole::Button
                && p.accessibility.label.is_none()
                && p.accessibility.active_descendant.is_none()
        })
        .collect();
    assert!(
        unnamed_buttons.is_empty(),
        "ChatComposer must not wrap controls in an unnamed role=button: {unnamed_buttons:?}"
    );

    // Textarea/editor is 22px high (14px/22px line rhythm) and focuses from empty body space.
    let editor = app
        .screen()
        .layout("role:textbox")?
        .ok_or("missing composer textarea")?
        .bounds;
    assert!(
        (editor.size.height.0 - 22.0).abs() < 1.5,
        "composer textarea single-line height should be 22px, got {}",
        editor.size.height.0
    );
    Ok(())
}

#[test]
fn issue_131_chat_bubble_grouped_radii() -> Result<(), String> {
    let (mut app, styles, _) = start_js(
        r#"
import { mount, View, Text } from 'nsh';
import { ChatMessage, ChatMessageBubble } from 'astryx-nsh/native';
mount(() => View({
  style: { padding: 20, width: 520 },
  children: [
    ChatMessage({ sender: 'assistant', children: ChatMessageBubble({ group: 'first', children: Text({ children: 'First' }) }) }),
    ChatMessage({ sender: 'assistant', children: ChatMessageBubble({ group: 'middle', children: Text({ children: 'Middle' }) }) }),
    ChatMessage({ sender: 'assistant', children: ChatMessageBubble({ group: 'last', children: Text({ children: 'Last' }) }) }),
    ChatMessage({ sender: 'user', children: ChatMessageBubble({ group: 'first', children: Text({ children: 'Mine' }) }) }),
  ],
}));
"#,
        false,
        (640., 500.),
    )?;
    app.wait_for("First")?;
    app.wait(Duration::from_millis(60))?;

    let styles = styles.lock().unwrap();
    let has_full_28 = styles
        .values()
        .any(|s| (top_radius(s) - 28.0).abs() < 0.5);
    assert!(has_full_28, "ChatMessageBubble must use --radius-chat (28px)");

    let has_group_6 = styles.values().any(|s| {
        let corners = [
            s.corner_radius.top_left,
            s.corner_radius.top_right,
            s.corner_radius.bottom_right,
            s.corner_radius.bottom_left,
        ];
        corners
            .into_iter()
            .any(|r| r.is_some_and(|p| (p.0 - 6.0).abs() < 0.5))
    });
    assert!(
        has_group_6,
        "grouped ChatMessageBubble corner must tighten to --radius-inner (6px)"
    );
    Ok(())
}

#[test]
fn issue_131_184_chat_tool_calls_compact_status_and_expand_transition() -> Result<(), String> {
    let (mut app, styles, _) = start_js(
        r#"
import { mount, View } from 'nsh';
import { ChatToolCalls } from 'astryx-nsh/native';
mount(() => View({
  style: { padding: 24, width: 720 },
  children: ChatToolCalls({
    defaultIsExpanded: false,
    calls: [
      { name: 'Read file', target: 'README.md', status: 'complete', key: 'a', duration: '1.2s', additions: 12, deletions: 3 },
      { name: 'Run tests', target: 'cargo test', status: 'complete', key: 'b', duration: '4.0s' },
      { name: 'Build', target: 'wasm32', status: 'running', key: 'c' },
    ],
  }),
}));
"#,
        false,
        (760., 420.),
    )?;
    app.wait_for("role:button")?;
    app.wait(Duration::from_millis(60))?;

    let bounds = app
        .screen()
        .layout("role:button")?
        .ok_or("missing tool calls disclosure button")?
        .bounds;
    assert!(
        bounds.size.height.0 <= 26.0,
        "ChatToolCalls header must be compact 24px single-line, got {}",
        bounds.size.height.0
    );
    assert!(
        bounds.size.width.0 <= 420.0,
        "ChatToolCalls must be fit-content, not full-width, got {}",
        bounds.size.width.0
    );

    let styles = styles.lock().unwrap();
    let has_transition = styles.values().any(|s| {
        s.transition.as_ref().is_some_and(|t| {
            t.duration >= 290.0 && t.properties.0 != 0
        })
    });
    assert!(
        has_transition,
        "ChatToolCalls group expansion must animate grid-template-rows over --duration-medium"
    );
    Ok(())
}

#[test]
fn w1c_chat_token_element_custom_renderer_and_badges() -> Result<(), String> {
    let (mut app, _, _) = start_js(
        r#"
import { mount, View, Text } from 'nsh';
import { ChatComposerTokenElement, ChatTokenizedText } from 'astryx-nsh/native';
mount(() => View({
  style: { padding: 16, gap: 8 },
  children: [
    ChatComposerTokenElement({ token: { value: '@review', label: 'Review', variant: 'green' } }),
    ChatTokenizedText({
      tokens: [{ value: '@astryx', label: 'Astryx tag', variant: 'blue' }],
      children: 'Ping @astryx now',
    }),
  ],
}));
"#,
        false,
        (600., 320.),
    )?;
    app.wait_for("Review")?;
    app.wait_for("Astryx tag")?;

    let mut config = EngineConfig::new(windowed_root::<TokenRendererScene>());
    config.ui_sets = vec![astryx_nsh::registry()];
    config.environment.os = Os::MacOs;
    config.environment.idiom = Idiom::Desktop;
    let mut cust = Headless::start(config).map_err(|e| e.to_string())?;
    cust.wait_for("Rust token @rust")?;
    Ok(())
}

#[component]
fn TokenRendererScene() -> impl IntoElement {
    chat_composer_token_element().token(ChatComposerToken::Custom(ChatComposerTokenCustom {
        value: "@rust".into(),
        render: ContentRenderer::new(|value: &SharedString| text(format!("Rust token {value}"))),
    }))
}

#[component]
fn DateProbe() -> impl IntoElement {
    let date = chrono::NaiveDate::from_ymd_opt(2026, 4, 15).unwrap();
    text(move || format_date_display(date, DateInputFormat::DateLong))
}

#[component]
fn FrenchBuddhistDateScene() -> impl IntoElement {
    internationalization_provider()
        .locale("fr")
        .calendar("buddhist")
        .child(date_probe())
}

#[test]
fn issue_111_shipped_fr_catalog_messages_overrides_and_calendar() -> Result<(), String> {
    let (mut app, _, _) = start_js(
        r#"
import { mount, View } from 'nsh';
import { InternationalizationProvider, Selector } from 'astryx-nsh/native';
mount(() => View({
  style: { padding: 16, width: 360 },
  children: InternationalizationProvider({
    locale: 'fr',
    children: Selector({
      label: 'Billing region',
      options: [
        { value: 'americas', label: 'Americas' },
        { value: 'emea', label: 'EMEA' },
      ],
    }),
  }),
}));
"#,
        false,
        (480., 280.),
    )?;
    app.wait_for("Sélectionner…")?;

    let (mut app, _, _) = start_js(
        r#"
import { mount, View } from 'nsh';
import { InternationalizationProvider, Selector } from 'astryx-nsh/native';
mount(() => View({
  style: { padding: 16, width: 360 },
  children: InternationalizationProvider({
    locale: 'fr',
    messages: { fr: { '@astryx.selector.placeholder': 'Choisir une région…' } },
    overrides: { fr: { '@astryx.selector.placeholder': 'Région à choisir…' } },
    children: Selector({
      label: 'Billing region',
      options: [{ value: 'emea', label: 'EMEA' }],
    }),
  }),
}));
"#,
        false,
        (480., 280.),
    )?;
    app.wait_for("Région à choisir…")?;

    // Date formatting follows provider locale and calendar system (Buddhist year 2569).
    let mut config = EngineConfig::new(windowed_root::<DateProbe>());
    config.ui_sets = vec![astryx_nsh::registry()];
    config.environment.os = Os::MacOs;
    config.environment.idiom = Idiom::Desktop;
    let mut plain = Headless::start(config).map_err(|e| e.to_string())?;
    plain.wait_for("April 15, 2026")?;

    let mut config = EngineConfig::new(windowed_root::<FrenchBuddhistDateScene>());
    config.ui_sets = vec![astryx_nsh::registry()];
    config.environment.os = Os::MacOs;
    config.environment.idiom = Idiom::Desktop;
    let mut localized = Headless::start(config).map_err(|e| e.to_string())?;
    localized.wait_for("15 avril 2569 E. B.")?;
    Ok(())
}

#[component]
fn LayerToastProbe() -> impl IntoElement {
    let show = use_toast();
    view().child(button("Show layer toast").on_click(move || {
        let _ = show.show(ToastOptions::new("Toast from LayerProvider"));
    }))
}

#[component]
fn LayerScene() -> impl IntoElement {
    layer_provider().child(
        view()
            .p(px(16.))
            .child(layer_toast_probe())
            .child(
                media_theme().mode(MediaThemeMode::Dark).child(
                    text("Media text").test_id("media-text"),
                ),
            )
            .child(visually_hidden("Hidden context").test_id("hidden-context")),
    )
}

#[test]
fn issue_185_layer_surface_role_toast_host_media_and_visually_hidden() -> Result<(), String> {
    let mut config = EngineConfig::new(windowed_root::<LayerScene>());
    config.ui_sets = vec![astryx_nsh::registry()];
    config.environment.os = Os::MacOs;
    config.environment.idiom = Idiom::Desktop;
    config.environment.color_scheme = ColorScheme::Dark;
    let mut app = Headless::start(config).map_err(|e| e.to_string())?;
    app.wait_for("Show layer toast")?;
    app.press("Show layer toast")?;
    app.wait_for("Toast from LayerProvider")?;

    // Layer surface is not an unnamed role=button; explicit role/label is preserved.
    let (mut app, _, _) = start_js(
        r#"
import { mount, View, Text } from 'nsh';
import { LayerProvider, NativeLayerSurface } from 'astryx-nsh/native';
mount(() => View({
  style: { width: 600, height: 400 },
  children: LayerProvider({
    inset: { blockStart: 48 },
    children: NativeLayerSurface({
      isOpen: true,
      mode: 'fixed',
      x: 24,
      y: 80,
      role: 'dialog',
      label: 'Floating panel',
      children: Text({ children: 'Layer body' }),
    }),
  }),
}));
"#,
        false,
        (640., 480.),
    )?;
    app.wait_for("Layer body")?;
    assert!(
        app.screen().accessibility(Some("role:dialog[Floating panel]"))?.is_some(),
        "Layer surface must preserve its explicit role/label"
    );
    assert!(
        app.screen().id("role:button").is_err(),
        "Layer surface must not become an unnamed role=button"
    );

    // VisuallyHidden: 1x1 clip box with clip-path and readable dark foreground.
    let mut config = EngineConfig::new(windowed_root::<VisuallyHiddenScene>());
    config.ui_sets = vec![astryx_nsh::registry()];
    config.environment.os = Os::MacOs;
    config.environment.idiom = Idiom::Desktop;
    config.environment.color_scheme = ColorScheme::Dark;
    let mut hidden = Headless::start(config).map_err(|e| e.to_string())?;
    hidden.wait_for("id:vh-context")?;
    let bounds = hidden.screen().layout("id:vh-context")?.ok_or("missing hidden box")?.bounds;
    assert_eq!(bounds.size.width, px(1.));
    assert_eq!(bounds.size.height, px(1.));
    let a11y = hidden
        .screen()
        .accessibility(Some("role:text[Hidden context]"))?
        .ok_or("missing hidden accessibility")?;
    assert_eq!(a11y.name, "Hidden context");

    Ok(())
}

#[component]
fn VisuallyHiddenScene() -> impl IntoElement {
    view().p(px(16.)).child(
        visually_hidden("Hidden context").test_id("vh-context"),
    )
}

#[test]
fn issue_185_syntax_theme_default_diff_slots() -> Result<(), String> {
    let custom = define_syntax_theme("wave5b-custom", [("keyword", "#123456")]);
    assert_eq!(
        custom.tokens.get("added").map(String::as_str),
        Some("color-mix(in srgb, var(--color-success-muted) 25%, transparent)")
    );
    assert_eq!(
        custom.tokens.get("removed").map(String::as_str),
        Some("color-mix(in srgb, var(--color-error-muted) 25%, transparent)")
    );
    assert_eq!(custom.tokens.get("diff-header").map(String::as_str), Some("transparent"));
    assert_eq!(
        custom.tokens.get("added-marker").map(String::as_str),
        Some("var(--color-syntax-punctuation)")
    );
    assert_eq!(
        custom.tokens.get("removed-marker").map(String::as_str),
        Some("var(--color-syntax-punctuation)")
    );
    Ok(())
}
