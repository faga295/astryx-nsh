#![cfg(not(target_arch = "wasm32"))]

//! Wave 6-A regression tests for #141 CommentPin, #142 SelectableCardGroup,
//! #144 InputClearButton, and #146 Theme provider.

use astryx_nsh::{ThemeMode, theme_provider, theme_tokens};
use nsh_core::{
    Cursor, MountItem, NodeId, ViewStyle,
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

type StyleMap = Arc<Mutex<HashMap<NodeId, ViewStyle>>>;

fn start_js(
    source: &str,
    dark: bool,
    viewport: (f32, f32),
) -> Result<(Headless, StyleMap), String> {
    let mut config = EngineConfig::new(Bundle::source(source.to_owned()));
    config.ui_sets = vec![astryx_nsh::registry()];
    config.environment.os = Os::MacOs;
    config.environment.idiom = Idiom::Desktop;
    config.environment.color_scheme = if dark {
        ColorScheme::Dark
    } else {
        ColorScheme::Light
    };
    config.environment.window = size(px(viewport.0), px(viewport.1));
    config.viewport = size(px(viewport.0), px(viewport.1));
    let mut app = Headless::start(config).map_err(|e| e.to_string())?;
    let styles: StyleMap = Arc::new(Mutex::new(HashMap::new()));
    let tracked = Arc::clone(&styles);
    app.observe(move |_, batch| {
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
    Ok((app, styles))
}

fn style_of(app: &Headless, styles: &StyleMap, selector: &str) -> Result<ViewStyle, String> {
    let id = app.screen().id(selector)?;
    styles
        .lock()
        .unwrap()
        .get(&id)
        .cloned()
        .ok_or_else(|| format!("missing ViewStyle for {selector}"))
}

fn bounds(app: &Headless, selector: &str) -> Result<(f32, f32, f32, f32), String> {
    let b = app
        .screen()
        .layout(selector)?
        .ok_or_else(|| format!("missing layout for {selector}"))?
        .bounds;
    Ok((b.origin.x.0, b.origin.y.0, b.size.width.0, b.size.height.0))
}

#[test]
fn comment_pin_sizes_group_overflow_states_and_accessibility() -> Result<(), String> {
    let source = r#"
import { mount, View, Text, signal } from "nsh";
import { Button, CommentPin } from "astryx-nsh/native";

mount(() => {
  const clicks = signal(0);
  const highlighted = signal(true);
  return View({
    style: { padding: 16, gap: 12, width: 560 },
    children: [
      CommentPin({
        testID: "pin-sm",
        label: "Open comment from Ada",
        participants: [{ id: "ada", name: "Ada Lovelace" }],
        size: "sm",
        onClick: () => clicks.update((n) => n + 1),
      }),
      CommentPin({
        testID: "pin-md",
        label: "Medium pin",
        participants: [{ id: "ada", name: "Ada Lovelace" }],
        size: "md",
      }),
      CommentPin({
        testID: "pin-lg",
        label: "Large pin",
        participants: [{ id: "ada", name: "Ada Lovelace" }],
        size: "lg",
        unreadCount: 1,
      }),
      CommentPin({
        testID: "pin-highlighted",
        label: "Highlighted pin",
        participants: [{ id: "ada", name: "Ada Lovelace" }],
        isHighlighted: highlighted(),
      }),
      CommentPin({
        testID: "pin-group",
        label: "Open 6 grouped annotations from Ada, Lin, and others, 2 unread",
        participants: [
          { id: "ada", name: "Ada Lovelace" },
          { id: "lin", name: "Lin Chen" },
          { id: "mira", name: "Mira Patel" },
          { id: "noah", name: "Noah Kim" },
          { id: "sam", name: "Sam Ortiz" },
          { id: "ada", name: "Ada Lovelace" },
        ],
        threadCount: 6,
        unreadCount: 2,
        size: "md",
      }),
      CommentPin({
        testID: "pin-disabled",
        label: "Pending comment anchor",
        participants: [{ id: "ada", name: "Ada Lovelace" }],
        isDisabled: true,
        onClick: () => clicks.set(99),
      }),
      Button({ label: "Toggle highlight", onClick: () => highlighted.set(!highlighted()) }),
      Text({ get children() { return "Clicks=" + clicks(); } }),
    ],
  });
});
"#;
    let (mut app, styles) = start_js(source, false, (620., 520.))?;
    app.wait_for("role:button[Open comment from Ada]")?;
    app.wait_for("Clicks=0")?;
    app.wait(Duration::from_millis(60))?;

    assert_eq!(bounds(&app, "id:pin-sm")?.3, 28.0);
    assert_eq!(bounds(&app, "id:pin-md")?.3, 32.0);
    assert_eq!(bounds(&app, "id:pin-lg")?.3, 36.0);
    let group = bounds(&app, "id:pin-group")?;
    assert_eq!(group.3, 32.0);
    assert!(group.2 > 90.0, "grouped pin should include avatars, count and unread dot: {group:?}");

    let sm_style = style_of(&app, &styles, "id:pin-sm")?;
    assert_eq!(sm_style.cursor, Cursor::Pointer);
    let highlighted_style = style_of(&app, &styles, "id:pin-highlighted")?;
    let highlighted_shadows = highlighted_style
        .effects
        .as_ref()
        .map(|e| e.box_shadows.len())
        .unwrap_or(0);
    let plain_shadows = style_of(&app, &styles, "id:pin-sm")?
        .effects
        .as_ref()
        .map(|e| e.box_shadows.len())
        .unwrap_or(0);
    assert!(
        highlighted_shadows > plain_shadows,
        "highlighted pin should add a 2px accent ring shadow: plain={plain_shadows}, highlighted={highlighted_shadows}"
    );
    assert_eq!(
        sm_style.background_color.0, 0xffffffff,
        "light pin popover surface should be opaque white"
    );

    let disabled_a11y = app
        .screen()
        .accessibility(Some("role:button[Pending comment anchor]"))?
        .ok_or("missing disabled pin accessibility")?;
    assert!(
        disabled_a11y
            .description
            .as_deref()
            .is_some_and(|d| d.contains("Disabled")),
        "disabled pin must announce Disabled: {disabled_a11y:?}"
    );
    let disabled_style = style_of(&app, &styles, "id:pin-disabled")?;
    assert_eq!(disabled_style.cursor, Cursor::Default);
    assert!((disabled_style.opacity - 0.5).abs() < 0.01);

    app.press("role:button[Open comment from Ada]")?;
    app.wait_for("Clicks=1")?;
    let _ = app.press("role:button[Pending comment anchor]");
    app.wait(Duration::from_millis(40))?;
    assert!(app.screen().shows("Clicks=1"), "disabled pin activation must be blocked");

    // Dark mode uses the dark popover surface (#262626), never light surface.
    let (mut dark_app, dark_styles) = start_js(source, true, (620., 520.))?;
    dark_app.wait_for("role:button[Open comment from Ada]")?;
    dark_app.wait(Duration::from_millis(60))?;
    let dark_style = style_of(&dark_app, &dark_styles, "id:pin-sm")?;
    assert_eq!(dark_style.background_color.0, 0x262626ff, "dark pin surface must be #262626");
    Ok(())
}

#[test]
fn selectable_card_group_radio_roving_clearable_and_multiple() -> Result<(), String> {
    let source = r#"
import { mount, View, Text, signal } from "nsh";
import { SelectableCard, SelectableCardGroup } from "astryx-nsh/native";

mount(() => {
  const plan = signal("pro");
  const appearance = signal("dark");
  const addons = signal(["backups"]);
  return View({
    style: { padding: 16, width: 600, gap: 16 },
    children: [
      SelectableCardGroup({
        label: "Plan",
        get value() { return plan(); },
        onChange: (next) => plan.set(next),
        children: [
          SelectableCard({ label: "Basic", value: "basic", children: Text({ children: "Basic body" }) }),
          SelectableCard({ label: "Pro", value: "pro", children: Text({ children: "Pro body" }) }),
          SelectableCard({ label: "Team", value: "team", children: Text({ children: "Team body" }) }),
        ],
      }),
      SelectableCardGroup({
        label: "Appearance",
        type: "singleClearable",
        get value() { return appearance(); },
        onChange: (next) => appearance.set(next),
        children: [
          SelectableCard({ label: "Light", value: "light", children: Text({ children: "Light body" }) }),
          SelectableCard({ label: "Dark", value: "dark", children: Text({ children: "Dark body" }) }),
        ],
      }),
      SelectableCardGroup({
        label: "Add-ons",
        type: "multiple",
        orientation: "vertical",
        get value() { return addons(); },
        onChange: (next) => addons.set(next),
        children: [
          SelectableCard({ label: "Extra storage", value: "storage", children: Text({ children: "Storage body" }) }),
          SelectableCard({ label: "Priority support", value: "support", children: Text({ children: "Support body" }) }),
          SelectableCard({ label: "Daily backups", value: "backups", children: Text({ children: "Backups body" }) }),
        ],
      }),
      Text({ get children() { return "State=" + plan() + "|" + (appearance() ?? "none") + "|" + addons().join(","); } }),
    ],
  });
});
"#;
    let (mut app, _) = start_js(source, false, (640., 720.))?;
    app.wait_for("role:radiogroup[Plan]")?;
    app.wait_for("role:radiogroup[Appearance]")?;
    app.wait_for("role:group[Add-ons]")?;
    app.wait_for("State=pro|dark|backups")?;

    assert!(
        app.screen().accessibility(Some("role:radio[Pro]"))?.is_some(),
        "single group cards must expose radio role"
    );
    assert!(
        app.screen().accessibility(Some("role:checkbox[Daily backups]"))?.is_some(),
        "multiple group cards must expose checkbox role"
    );

    // Pointer selection.
    app.press("role:radio[Basic]")?;
    app.wait_for("State=basic|dark|backups")?;

    // Roving arrow-key selection.
    app.press_key("right")?;
    app.wait_for("State=pro|dark|backups")?;
    app.press_key("down")?;
    app.wait_for("State=team|dark|backups")?;

    // singleClearable: pointer press clears selected, then Enter does not clear,
    // while Space clears.
    app.press("role:radio[Dark]")?;
    app.wait_for("State=team|none|backups")?;
    app.press("role:radio[Dark]")?;
    app.wait_for("State=team|dark|backups")?;
    app.press_key("return")?;
    app.wait_for("State=team|dark|backups")?;
    app.press_key("space")?;
    app.wait_for("State=team|none|backups")?;

    // Multiple toggles independent checkboxes.
    app.press("role:checkbox[Extra storage]")?;
    app.wait_for("State=team|none|backups,storage")?;
    app.press("role:checkbox[Daily backups]")?;
    app.wait_for("State=team|none|storage")?;
    Ok(())
}

#[test]
fn input_clear_button_geometry_cursor_label_and_activation() -> Result<(), String> {
    let source = r#"
import { mount, View, Text, signal } from "nsh";
import { InputClearButton, TextInput } from "astryx-nsh/native";

mount(() => {
  const query = signal("Design review");
  const cleared = signal(0);
  return View({
    style: { padding: 16, width: 360, gap: 12 },
    children: [
      TextInput({
        label: "Search projects",
        hasClear: true,
        get value() { return query(); },
        onChange: (next) => query.set(next),
      }),
      InputClearButton({
        testID: "custom-clear",
        label: "Clear search results",
        onClick: () => {
          query.set("");
          cleared.update((n) => n + 1);
        },
      }),
      Text({ get children() { return "Query=" + query() + ";Cleared=" + cleared(); } }),
    ],
  });
});
"#;
    let (mut app, styles) = start_js(source, false, (420., 300.))?;
    app.wait_for("role:button[Clear Search projects]")?;
    app.wait_for("role:button[Clear search results]")?;
    app.wait_for("Query=Design review;Cleared=0")?;
    app.wait(Duration::from_millis(50))?;

    assert_eq!(bounds(&app, "id:custom-clear")?.2, 20.0);
    assert_eq!(bounds(&app, "id:custom-clear")?.3, 20.0);
    assert_eq!(
        style_of(&app, &styles, "id:custom-clear")?.cursor,
        Cursor::Pointer
    );
    let custom_id = app.screen().id("id:custom-clear")?;
    let custom_a11y = app
        .screen()
        .accessibility(Some(&format!("role:button[Clear search results]")))?;
    assert!(custom_a11y.is_some(), "clear button must expose accessible name");
    let _ = custom_id;

    // Built-in clear inside TextInput clears its value (shared shared primitive).
    app.press("role:button[Clear Search projects]")?;
    app.wait_for("Query=;Cleared=0")?;

    // Type again and use the standalone clear button.
    app.type_text("role:textbox[Search projects]", "budget")?;
    app.wait_for("Query=budget;Cleared=0")?;
    app.press("role:button[Clear search results]")?;
    app.wait_for("Query=;Cleared=1")?;

    // Keyboard activation through Tab/Enter and Space.
    let keyboard_source = r#"
import { mount, View, Text, signal } from "nsh";
import { InputClearButton } from "astryx-nsh/native";
mount(() => {
  const count = signal(0);
  return View({ style: { padding: 16 },
    children: [
      InputClearButton({ label: "Clear filter", onClick: () => count.update((n) => n + 1) }),
      Text({ get children() { return "Count=" + count(); } }),
    ],
  });
});
"#;
    let (mut key_app, _) = start_js(keyboard_source, false, (360., 220.))?;
    key_app.wait_for("role:button[Clear filter]")?;
    key_app.press_key("tab")?;
    key_app.press_key("return")?;
    key_app.wait_for("Count=1")?;
    key_app.press_key("space")?;
    key_app.wait_for("Count=2")?;
    Ok(())
}

#[derive(Debug, Clone, PartialEq, Props)]
struct ThemeProbeProps {
    pub name: Prop<SharedString>,
}

#[component]
fn ThemeProbe(props: ThemeProbeProps) -> impl IntoElement {
    view()
        .test_id(&props.name.get())
        .bg(theme_surface())
        .text_color(theme_foreground())
        .child(text("Theme probe"))
}

fn theme_surface() -> AdaptiveColor {
    astryx_nsh::theme::surface()
}

fn theme_foreground() -> AdaptiveColor {
    astryx_nsh::theme::foreground()
}

#[component]
fn ThemeProviderScene() -> impl IntoElement {
    let tokens = theme_tokens([
        ("--color-accent", "#0077B6", "#48CAE4"),
        ("--color-background-surface", "#F0F8FF", "#0A1628"),
        ("--color-text-primary", "#0A1317", "#FFFFFF"),
        ("--radius-container", "16px", "16px"),
    ]);
    view()
        .p(px(16.))
        .gap(px(12.))
        .child(
            theme_provider()
                .mode(ThemeMode::Light)
                .tokens(tokens.clone())
                .child(theme_probe().name("theme-light")),
        )
        .child(
            theme_provider()
                .mode(ThemeMode::Dark)
                .tokens(tokens.clone())
                .child(theme_probe().name("theme-dark")),
        )
        .child(
            theme_provider()
                .mode(ThemeMode::Dark)
                .tokens(tokens.clone())
                .child(
                    theme_provider()
                        .mode(ThemeMode::System)
                        .child(theme_probe().name("theme-system")),
                ),
        )
}

#[test]
fn theme_provider_rust_scopes_light_dark_and_system_modes() -> Result<(), String> {
    let mut config = EngineConfig::new(windowed_root::<ThemeProviderScene>());
    config.ui_sets = vec![astryx_nsh::registry()];
    config.environment.os = Os::MacOs;
    config.environment.idiom = Idiom::Desktop;
    config.environment.color_scheme = ColorScheme::Light;
    let mut app = Headless::start(config).map_err(|e| e.to_string())?;
    app.wait_for("id:theme-light")?;
    app.wait(Duration::from_millis(60))?;

    // Light scope on a light page uses the light token pair.
    let light_bg = app
        .screen()
        .view_style("id:theme-light")?
        .ok_or("missing light probe style")?
        .background_color
        .unwrap();
    assert_eq!(light_bg, 0xf0f8ffff);
    // Dark scope on a light page uses the dark token pair.
    let dark_bg = app
        .screen()
        .view_style("id:theme-dark")?
        .ok_or("missing dark probe style")?
        .background_color
        .unwrap();
    assert_eq!(dark_bg, 0x0a1628ff);
    // Nested mode=system restores page/system scheme (light) even under outer forced dark.
    let system_bg = app
        .screen()
        .view_style("id:theme-system")?
        .ok_or("missing system probe style")?
        .background_color
        .unwrap();
    assert_eq!(system_bg, 0xf0f8ffff);
    Ok(())
}

#[test]
fn theme_provider_js_native_mode_tokens_merge_and_radius_override() -> Result<(), String> {
    let source = r##"
import { mount, View, Text } from "nsh";
import { Card, Theme } from "astryx-nsh/native";

const tokens = {
  "--color-accent": ["#0077B6", "#48CAE4"],
  "--color-background-surface": ["#F0F8FF", "#0A1628"],
  "--color-background-card": ["#FFFFFF", "#10233B"],
  "--color-text-primary": ["#0A1317", "#FFFFFF"],
  "--radius-container": "16px",
};

mount(() => View({
  style: { padding: 16, gap: 12, width: 480 },
  children: [
    Theme({ mode: "light", tokens, children: Card({ testID: "card-light", children: Text({ children: "Light card" }) }) }),
    Theme({ mode: "dark", tokens, children: Card({ testID: "card-dark", children: Text({ children: "Dark card" }) }) }),
    Theme({ mode: "dark", tokens, children: Theme({ mode: "system", children: Card({ testID: "card-system", children: Text({ children: "System card" }) }) }) }),
  ],
}));
"##;
    let (mut app, styles) = start_js(source, false, (540., 520.))?;
    app.wait_for("id:card-light")?;
    app.wait_for("id:card-dark")?;
    app.wait_for("id:card-system")?;
    app.wait(Duration::from_millis(80))?;

    let light = style_of(&app, &styles, "id:card-light")?;
    let dark = style_of(&app, &styles, "id:card-dark")?;
    let system = style_of(&app, &styles, "id:card-system")?;
    assert_eq!(light.background_color.0, 0xffffffff);
    assert_eq!(dark.background_color.0, 0x10233bff);
    assert_eq!(
        system.background_color.0, 0xffffffff,
        "nested system scope must restore light on a light page"
    );
    let radius = light
        .corner_radius
        .top_left
        .or(light.corner_radius.top_right)
        .unwrap_or(light.border_radius);
    assert!(
        (radius.0 - 16.0).abs() < 0.5,
        "radius-container token override must apply, got {radius:?}"
    );

    Ok(())
}
