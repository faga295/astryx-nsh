#![cfg(not(target_arch = "wasm32"))]

use astryx_nsh::{
    PowerSearchConfig, PowerSearchDateRangeEndpoint, PowerSearchDateUnit, PowerSearchField,
    PowerSearchFilter, PowerSearchFilterValue, PowerSearchOperator, PowerSearchOperatorValue,
    SearchableItem, SelectorOptionData, StatusDotVariant, SyntaxThemePresetId, TextDirection,
    ToastCollisionBehavior, ToastDismissReason, ToastOptions, ToastPosition, ToastType, button,
    code_block, dracula, internationalization_provider, power_search, status_dot, syntax_theme,
    syntax_theme_preset, toast, toast_viewport, use_toast,
};
use nsh_core::{
    geometry::{px, size},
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
    config.viewport = size(px(900.0), px(700.0));
    Headless::start(config).map_err(|e| e.to_string())
}

fn u32_rgb_hex(color: u32) -> String {
    format!("#{:06x}", color >> 8)
}

#[component]
fn StatusDotDefaultScene() -> impl IntoElement {
    view()
        .p(px(16.0))
        .gap(px(8.0))
        .child(status_dot().label("Online").test_id("default-dot"))
        .child(
            status_dot()
                .variant(StatusDotVariant::Success)
                .label("Healthy")
                .test_id("success-dot"),
        )
}

#[test]
fn status_dot_defaults_variant_to_neutral_in_rust_and_js() -> Result<(), String> {
    let mut config = EngineConfig::new(windowed_root::<StatusDotDefaultScene>());
    config.environment.os = Os::MacOs;
    config.environment.idiom = Idiom::Desktop;
    let mut rust_app = Headless::start(config).map_err(|e| e.to_string())?;

    rust_app.wait_for("role:image[Online]")?;
    rust_app.wait_for("role:image[Healthy]")?;
    let default_bg = rust_app
        .screen()
        .view_style("default-dot")?
        .unwrap()
        .background_color
        .unwrap();
    let success_bg = rust_app
        .screen()
        .view_style("success-dot")?
        .unwrap()
        .background_color
        .unwrap();
    assert_eq!(u32_rgb_hex(default_bg), "#6a6a6a");
    assert_eq!(u32_rgb_hex(success_bg), "#2f7d33");

    let mut js_app = app(
        r#"
import { mount, View } from 'nsh';
import { StatusDot } from 'astryx-nsh/native';
mount(() => View({ children: [
  StatusDot({ testID: 'js-default-dot', label: 'Online' }),
] }));
"#,
    )?;
    js_app.wait_for("role:image[Online]")?;
    let js_bg = js_app
        .screen()
        .view_style("js-default-dot")?
        .unwrap()
        .background_color
        .unwrap();
    assert_eq!(u32_rgb_hex(js_bg), "#6a6a6a");
    Ok(())
}

#[component]
fn ToastDemoChild() -> impl IntoElement {
    let last_reason = signal(SharedString::from("none"));
    let active_dismiss = stored(None::<astryx_nsh::ToastDismissFn>);
    let show = use_toast();

    view()
        .p(px(16.0))
        .gap(px(8.0))
        .child(toast().body("Standalone saved").test_id("standalone-toast"))
        .child(button("Trigger info").on_click(move || {
            let dismiss = show.show(
                ToastOptions::new("Saved via use_toast").on_hide(move |reason| {
                    last_reason.set(match reason {
                        ToastDismissReason::Auto => "auto".into(),
                        ToastDismissReason::Manual => "manual".into(),
                    });
                }),
            );
            active_dismiss.replace(Some(dismiss));
        }))
        .child(button("Dismiss handle").on_click(move || {
            if let Some(dismiss) = active_dismiss.replace(None) {
                dismiss();
            }
        }))
        .child(button("Trigger error").on_click(move || {
            let _ = show.show(
                ToastOptions::new("Failed to save")
                    .kind(ToastType::Error)
                    .unique_id("save-op"),
            );
        }))
        .child(button("Trigger ignore").on_click(move || {
            let _ = show.show(
                ToastOptions::new("Ignored duplicate")
                    .unique_id("save-op")
                    .collision_behavior(ToastCollisionBehavior::Ignore),
            );
        }))
        .child(text(move || format!("Reason: {}", last_reason.get())))
}

#[component]
fn ToastDefaultAndUseToastScene() -> impl IntoElement {
    toast_viewport().child(toast_demo_child())
}

#[test]
fn toast_defaults_and_use_toast_show_dismiss_and_collision_flow() -> Result<(), String> {
    let mut config = EngineConfig::new(windowed_root::<ToastDefaultAndUseToastScene>());
    config.environment.os = Os::MacOs;
    config.environment.idiom = Idiom::Desktop;
    let mut rust_app = Headless::start(config).map_err(|e| e.to_string())?;

    rust_app.wait_for("Standalone saved")?;
    rust_app.wait_for("Reason: none")?;

    rust_app.press("Trigger info")?;
    rust_app.wait_for("Saved via use_toast")?;

    rust_app.press("Dismiss handle")?;
    rust_app.wait_for_gone("Saved via use_toast", Duration::from_secs(2))?;
    rust_app.wait_for("Reason: manual")?;

    rust_app.press("Trigger error")?;
    rust_app.wait_for("Failed to save")?;
    rust_app.press("Trigger ignore")?;
    assert!(rust_app.screen().matches("Failed to save")?);
    assert!(!rust_app.screen().matches("Ignored duplicate")?);

    let mut js_app = app(
        r#"
import { mount, Text, View, context, signal } from 'nsh';
import { Button, Toast, ToastViewport } from 'astryx-nsh/native';

const ToastContext = context(null);
let seq = 0;

function TestToastViewport(props) {
  const entries = signal([]);
  const addToast = (entry) => {
    let accepted = true;
    entries.update((prev) => {
      if (entry.options.uniqueID !== undefined) {
        const idx = prev.findIndex((e) => e.options.uniqueID === entry.options.uniqueID);
        if (idx !== -1) {
          if (entry.options.collisionBehavior === 'ignore') {
            accepted = false;
            return prev;
          }
          const next = [...prev];
          next[idx] = { ...prev[idx], id: entry.id, revision: prev[idx].revision + 1, options: entry.options };
          return next;
        }
      }
      return [...prev, entry];
    });
    return accepted;
  };
  const removeToast = (id, reason) => {
    let removed;
    entries.update((prev) => {
      const idx = prev.findIndex((e) => e.id === id);
      if (idx === -1) return prev;
      removed = prev[idx];
      return [...prev.slice(0, idx), ...prev.slice(idx + 1)];
    });
    removed?.options.onHide?.(reason);
  };
  const ctx = { addToast, removeToast };
  return ToastContext.Provider({
    value: ctx,
    get children() {
      return ToastViewport({
        get __entries() {
          return entries().map((entry) => ({
            id: entry.id,
            rowKey: entry.rowKey,
            revision: entry.revision,
            body: entry.options.body,
            type: entry.options.type ?? 'info',
            isAutoHide: entry.options.isAutoHide ?? (entry.options.type ?? 'info') !== 'error',
            autoHideDuration: entry.options.autoHideDuration ?? 5000,
          }));
        },
        onEntryDismiss: (event) => removeToast(event.id, event.reason),
        get children() {
          return props.children;
        },
      });
    },
  });
}

function useToast() {
  const ctx = ToastContext();
  return (options) => {
    const id = `t-${++seq}`;
    const ok = ctx.addToast({ id, rowKey: id, revision: 0, options });
    return ok ? () => ctx.removeToast(id, 'manual') : () => {};
  };
}

function Inner() {
  const showToast = useToast();
  const dismissed = signal('none');
  const reason = signal('none');
  let activeDismiss = null;
  return View({ children: [
    Toast({
      testID: 'js-default-toast',
      body: 'Saved',
      onDismiss: (r) => dismissed.set(r),
    }),
    Button({
      label: 'JS Show',
      onClick: () => {
        activeDismiss = showToast({
          body: 'JS imperative toast',
          onHide: (r) => reason.set(r),
        });
      },
    }),
    Button({
      label: 'JS Dismiss',
      onClick: () => {
        if (activeDismiss) {
          activeDismiss();
          activeDismiss = null;
        }
      },
    }),
    Text({ get children() { return `Dismissed=${dismissed()} Hook=${reason()}`; } }),
  ] });
}

mount(() => TestToastViewport({ get children() { return Inner(); } }));
"#,
    )?;
    js_app.wait_for("Saved")?;
    js_app.press("role:button[Dismiss notification]")?;
    js_app.wait_for("Dismissed=manual Hook=none")?;
    js_app.press("JS Show")?;
    js_app.wait_for("JS imperative toast")?;
    js_app.press("JS Dismiss")?;
    js_app.wait_for_gone("JS imperative toast", Duration::from_secs(2))?;
    js_app.wait_for("Dismissed=manual Hook=manual")?;
    Ok(())
}

#[component]
fn SyntaxThemePresetScene() -> impl IntoElement {
    let mode = signal(0u8);
    view()
        .p(px(16.0))
        .gap(px(12.0))
        .child(button("Switch to object").on_click(move || mode.set(1)))
        .child(
            syntax_theme()
                .theme(move || match mode.get() {
                    0 => astryx_nsh::SyntaxThemeSource::from("github-light"),
                    _ => astryx_nsh::SyntaxThemeSource::from(dracula()),
                })
                .child(
                    code_block("const status = 'ok';")
                        .language("tsx")
                        .test_id("preset-code"),
                ),
        )
}

#[test]
fn syntax_theme_accepts_string_preset_ids_and_definitions_in_rust_and_js() -> Result<(), String> {
    let all_ids = [
        ("one-dark-pro", "#282c34"),
        ("dracula", "#282a36"),
        ("monokai", "#272822"),
        ("nord", "#2e3440"),
        ("tokyo-night", "#1a1b26"),
        ("catppuccin-mocha", "#1e1e2e"),
        ("github-dark", "#0d1117"),
        ("github-light", "#ffffff"),
        ("solarized-light", "#fdf6e3"),
        ("one-light", "#fafafa"),
        ("catppuccin-latte", "#eff1f5"),
        ("tokyo-night-light", "#d5d6db"),
    ];
    for (id, expected_bg) in all_ids {
        let def = syntax_theme_preset(id).unwrap_or_else(|| panic!("missing preset {id}"));
        assert_eq!(def.name.as_ref(), id);
        assert_eq!(
            def.tokens.get("background").map(String::as_str),
            Some(expected_bg)
        );
    }
    assert!(syntax_theme_preset("does-not-exist").is_none());
    assert_eq!(
        SyntaxThemePresetId::GithubLight.definition().name.as_ref(),
        "github-light"
    );

    let mut config = EngineConfig::new(windowed_root::<SyntaxThemePresetScene>());
    config.environment.os = Os::MacOs;
    config.environment.idiom = Idiom::Desktop;
    let mut rust_app = Headless::start(config).map_err(|e| e.to_string())?;
    rust_app.wait_for("const status = 'ok';")?;
    let light_bg = rust_app
        .screen()
        .view_style("preset-code")?
        .unwrap()
        .background_color
        .unwrap();
    assert_eq!(u32_rgb_hex(light_bg), "#ffffff");

    rust_app.press("Switch to object")?;
    let deadline = std::time::Instant::now() + Duration::from_secs(2);
    loop {
        let bg = rust_app
            .screen()
            .view_style("preset-code")?
            .unwrap()
            .background_color
            .unwrap();
        if u32_rgb_hex(bg) == "#282a36" {
            break;
        }
        assert!(
            std::time::Instant::now() < deadline,
            "expected Dracula background #282a36, got {}",
            u32_rgb_hex(bg)
        );
        std::thread::sleep(Duration::from_millis(20));
    }

    let mut js_app = app(
        r#"
import { mount, View, signal } from 'nsh';
import { Button, CodeBlock, SyntaxTheme } from 'astryx-nsh/native';
mount(() => {
  const custom = {
    name: 'custom-night',
    tokens: {
      keyword: '#ff79c6',
      string: '#f1fa8c',
      comment: '#6272a4',
      number: '#bd93f9',
      function: '#50fa7b',
      type: '#8be9fd',
      variable: '#f8f8f2',
      operator: '#ff79c6',
      constant: '#bd93f9',
      tag: '#ff79c6',
      attribute: '#50fa7b',
      property: '#66d9ef',
      punctuation: '#f8f8f2',
      background: '#112233',
    },
  };
  const current = signal('github-light');
  return View({ children: [
    Button({ label: 'Use object', onClick: () => current.set(custom) }),
    Button({ label: 'Use dracula', onClick: () => current.set('dracula') }),
    SyntaxTheme({
      get theme() { return current(); },
      children: CodeBlock({
        testID: 'js-preset-code',
        code: 'const x = 1;',
        language: 'ts',
      }),
    }),
  ] });
});
"#,
    )?;
    js_app.wait_for("const x = 1;")?;
    let js_bg = js_app
        .screen()
        .view_style("js-preset-code")?
        .unwrap()
        .background_color
        .unwrap();
    assert_eq!(u32_rgb_hex(js_bg), "#ffffff");

    js_app.press("Use object")?;
    let deadline = std::time::Instant::now() + Duration::from_secs(2);
    loop {
        let bg = js_app
            .screen()
            .view_style("js-preset-code")?
            .unwrap()
            .background_color
            .unwrap();
        if u32_rgb_hex(bg) == "#112233" {
            break;
        }
        assert!(
            std::time::Instant::now() < deadline,
            "expected custom object theme background #112233, got {}",
            u32_rgb_hex(bg)
        );
        std::thread::sleep(Duration::from_millis(20));
    }

    js_app.press("Use dracula")?;
    let deadline = std::time::Instant::now() + Duration::from_secs(2);
    loop {
        let bg = js_app
            .screen()
            .view_style("js-preset-code")?
            .unwrap()
            .background_color
            .unwrap();
        if u32_rgb_hex(bg) == "#282a36" {
            break;
        }
        assert!(
            std::time::Instant::now() < deadline,
            "expected dracula preset background #282a36, got {}",
            u32_rgb_hex(bg)
        );
        std::thread::sleep(Duration::from_millis(20));
    }
    Ok(())
}

#[component]
fn PowerSearchSeededScene() -> impl IntoElement {
    let config = PowerSearchConfig {
        name: "Tasks".into(),
        content_search_field_key: None,
        fields: vec![
            PowerSearchField {
                key: "status".into(),
                label: "Status".into(),
                default_operator: Some("is".into()),
                operators: vec![PowerSearchOperator {
                    key: "is".into(),
                    label: Some("is".into()),
                    value: PowerSearchOperatorValue {
                        r#type: "enum".into(),
                        values: Some(vec![SelectorOptionData {
                            value: "open".into(),
                            label: Some("Open".into()),
                            ..Default::default()
                        }]),
                        ..Default::default()
                    },
                    ..Default::default()
                }],
                ..Default::default()
            },
            PowerSearchField {
                key: "title".into(),
                label: "Title".into(),
                default_operator: Some("contains".into()),
                operators: vec![PowerSearchOperator {
                    key: "contains".into(),
                    label: Some("contains".into()),
                    value: PowerSearchOperatorValue {
                        r#type: "string".into(),
                        ..Default::default()
                    },
                    ..Default::default()
                }],
                ..Default::default()
            },
            PowerSearchField {
                key: "points".into(),
                label: "Points".into(),
                default_operator: Some("equals".into()),
                operators: vec![PowerSearchOperator {
                    key: "equals".into(),
                    label: Some("=".into()),
                    value: PowerSearchOperatorValue {
                        r#type: "integer".into(),
                        ..Default::default()
                    },
                    ..Default::default()
                }],
                ..Default::default()
            },
        ],
    };

    let filters = vec![
        PowerSearchFilter {
            field: "status".into(),
            operator: "is".into(),
            value: PowerSearchFilterValue::enum_value("open"),
            is_read_only: None,
        },
        PowerSearchFilter {
            field: "title".into(),
            operator: "contains".into(),
            value: PowerSearchFilterValue::string("parity"),
            is_read_only: None,
        },
        PowerSearchFilter {
            field: "points".into(),
            operator: "equals".into(),
            value: PowerSearchFilterValue::integer(8),
            is_read_only: None,
        },
    ];

    view()
        .p(px(16.0))
        .child(power_search().config(config).filters(filters))
}

#[test]
fn power_search_filter_value_typed_constructors_work_without_serde_json() -> Result<(), String> {
    let empty = PowerSearchFilterValue::empty();
    assert_eq!(empty.kind(), Some("empty"));

    let text = PowerSearchFilterValue::string("hello");
    assert_eq!(text.kind(), Some("string"));
    assert_eq!(text.as_str(), Some("hello"));

    let enum_v = PowerSearchFilterValue::enum_value("open");
    assert_eq!(enum_v.kind(), Some("enum"));
    assert_eq!(enum_v.as_str(), Some("open"));

    let enum_list = PowerSearchFilterValue::enum_list(["open", "triaged"]);
    assert_eq!(enum_list.kind(), Some("enum_list"));
    assert_eq!(enum_list.as_str_list(), Some(vec!["open", "triaged"]));

    let str_list = PowerSearchFilterValue::string_list(["api", "parity"]);
    assert_eq!(str_list.kind(), Some("string_list"));
    assert_eq!(str_list.as_str_list(), Some(vec!["api", "parity"]));

    let int_v = PowerSearchFilterValue::integer(42);
    assert_eq!(int_v.kind(), Some("integer"));
    assert_eq!(int_v.as_i64(), Some(42));

    let float_v = PowerSearchFilterValue::float(3.5);
    assert_eq!(float_v.kind(), Some("float"));
    assert_eq!(float_v.as_f64(), Some(3.5));

    let bool_v = PowerSearchFilterValue::boolean(true);
    assert_eq!(bool_v.kind(), Some("boolean"));
    assert_eq!(bool_v.as_bool(), Some(true));

    let time_v = PowerSearchFilterValue::time("09:30");
    assert_eq!(time_v.kind(), Some("time"));
    assert_eq!(time_v.as_str(), Some("09:30"));

    let date_abs = PowerSearchFilterValue::date_absolute(1_700_000_000);
    assert_eq!(date_abs.kind(), Some("date_absolute"));
    assert_eq!(date_abs.unix_seconds(), Some(1_700_000_000));

    let date_rel = PowerSearchFilterValue::date_relative("7d_ago");
    assert_eq!(date_rel.kind(), Some("date_relative"));
    assert_eq!(date_rel.as_str(), Some("7d_ago"));

    let date_range = PowerSearchFilterValue::date_range(
        PowerSearchDateRangeEndpoint::Relative {
            back_value: 7.0,
            unit: PowerSearchDateUnit::Day,
        },
        PowerSearchDateRangeEndpoint::Now,
    );
    assert_eq!(date_range.kind(), Some("date_range"));

    let date_range_abs =
        PowerSearchFilterValue::date_range_absolute(1_700_000_000, 1_700_086_400);
    assert_eq!(date_range_abs.kind(), Some("date_range"));

    let entities = PowerSearchFilterValue::entity_list([SearchableItem {
        id: "u1".into(),
        label: "Ada".into(),
        ..Default::default()
    }]);
    assert_eq!(entities.kind(), Some("entity_list"));

    let custom = PowerSearchFilterValue::custom("token-1");
    assert_eq!(custom.kind(), Some("custom"));
    assert_eq!(custom.as_str(), Some("token-1"));

    let nested = PowerSearchFilterValue::nested([PowerSearchFilter {
        field: "title".into(),
        operator: "contains".into(),
        value: PowerSearchFilterValue::string("nested"),
        is_read_only: None,
    }]);
    assert_eq!(nested.kind(), Some("nested"));

    let mut config = EngineConfig::new(windowed_root::<PowerSearchSeededScene>());
    config.environment.os = Os::MacOs;
    config.environment.idiom = Idiom::Desktop;
    let mut rust_app = Headless::start(config).map_err(|e| e.to_string())?;
    rust_app.wait_for("Status: is Open")?;
    rust_app.wait_for("Title: contains parity")?;
    rust_app.wait_for("Points: = 8")?;
    Ok(())
}

#[component]
fn ToastViewportStabilityChild() -> impl IntoElement {
    let show = use_toast();
    let mounts = std::rc::Rc::new(std::cell::Cell::new(0u32));
    let mounts_a = mounts.clone();
    let mounts_text = mounts.clone();
    let probe = signal(0u32);
    view()
        .p(px(16.0))
        .gap(px(8.0))
        .child(button("Show A").on_click(move || {
            let mounts_body = mounts_a.clone();
            let _ = show.show(
                ToastOptions::new(astryx_nsh::NodeContent::new(move || {
                    let count = mounts_body.get() + 1;
                    mounts_body.set(count);
                    text(format!("Toast A mount={count}"))
                }))
                .auto_hide_duration(400)
                .unique_id("toast-a"),
            );
        }))
        .child(button("Ignore A").on_click(move || {
            let _ = show.show(
                ToastOptions::new("Duplicate A")
                    .unique_id("toast-a")
                    .collision_behavior(ToastCollisionBehavior::Ignore),
            );
        }))
        .child(button("Show B").on_click(move || {
            let _ = show.show(ToastOptions::new("Toast B").auto_hide_duration(2000));
        }))
        .child(button("Read Mounts").on_click(move || {
            probe.set(mounts_text.get());
        }))
        .child(text(move || format!("Mounts={}", probe.get())))
}

#[component]
fn ToastViewportStabilityScene() -> impl IntoElement {
    toast_viewport().child(toast_viewport_stability_child())
}

#[test]
fn toast_viewport_preserves_existing_toast_instances_and_timers_on_add_and_ignore()
-> Result<(), String> {
    let mut config = EngineConfig::new(windowed_root::<ToastViewportStabilityScene>());
    config.environment.os = Os::MacOs;
    config.environment.idiom = Idiom::Desktop;
    let mut app = Headless::start(config).map_err(|e| e.to_string())?;

    app.wait_for("Show A")?;
    app.press("Show A")?;
    app.wait_for("Toast A mount=1")?;
    std::thread::sleep(Duration::from_millis(120));
    app.press("Ignore A")?;
    std::thread::sleep(Duration::from_millis(120));
    app.press("Show B")?;
    app.wait_for("Toast B")?;

    app.press("Read Mounts")?;
    app.wait_for("Mounts=1")?;
    app.wait_for_gone("Toast A mount=1", Duration::from_millis(350))?;
    assert!(app.screen().matches("Toast B")?);
    Ok(())
}

#[component]
fn ToastViewportAlignmentChild() -> impl IntoElement {
    let show = use_toast();
    view()
        .p(px(16.0))
        .gap(px(8.0))
        .child(button("Show Short").on_click(move || {
            let _ = show.show(
                ToastOptions::new("Short")
                    .end_content("END_SHORT")
                    .is_auto_hide(false),
            );
        }))
        .child(button("Show Wide").on_click(move || {
            let _ = show.show(
                ToastOptions::new("A much longer toast notification message for trailing edge")
                    .end_content("END_WIDE")
                    .is_auto_hide(false),
            );
        }))
}

#[component]
fn ToastViewportAlignmentScene() -> impl IntoElement {
    toast_viewport()
        .position(Some(astryx_nsh::ToastPosition::BottomEnd))
        .child(toast_viewport_alignment_child())
}

#[test]
fn toast_viewport_bottom_end_aligns_trailing_edges_of_varied_width_toasts() -> Result<(), String> {
    let mut config = EngineConfig::new(windowed_root::<ToastViewportAlignmentScene>());
    config.environment.os = Os::MacOs;
    config.environment.idiom = Idiom::Desktop;
    config.viewport = size(px(900.0), px(700.0));
    let mut app = Headless::start(config).map_err(|e| e.to_string())?;

    app.wait_for("Show Short")?;
    app.press("Show Short")?;
    app.wait_for("END_SHORT")?;
    app.press("Show Wide")?;
    app.wait_for("END_WIDE")?;

    let short_end = app
        .screen()
        .layout("END_SHORT")?
        .expect("END_SHORT layout")
        .bounds;
    let wide_end = app
        .screen()
        .layout("END_WIDE")?
        .expect("END_WIDE layout")
        .bounds;
    let short_right = short_end.origin.x.0 + short_end.size.width.0;
    let wide_right = wide_end.origin.x.0 + wide_end.size.width.0;
    assert!(
        (short_right - wide_right).abs() <= 2.0,
        "expected BottomEnd stacked toasts to align trailing edges: END_SHORT right={short_right} vs END_WIDE right={wide_right}"
    );
    Ok(())
}

#[component]
fn ToastViewportMaxVisibleZeroChild() -> impl IntoElement {
    let show = use_toast();
    view().p(px(16.0)).child(button("Push").on_click(move || {
        let _ = show.show(ToastOptions::new("Hidden Toast").is_auto_hide(false));
    }))
}

#[component]
fn ToastViewportMaxVisibleZeroScene() -> impl IntoElement {
    toast_viewport()
        .max_visible(Some(0))
        .child(toast_viewport_max_visible_zero_child())
}

#[test]
fn toast_viewport_max_visible_zero_hides_all_toasts() -> Result<(), String> {
    let mut config = EngineConfig::new(windowed_root::<ToastViewportMaxVisibleZeroScene>());
    config.environment.os = Os::MacOs;
    config.environment.idiom = Idiom::Desktop;
    let mut app = Headless::start(config).map_err(|e| e.to_string())?;

    app.wait_for("Push")?;
    app.press("Push")?;
    std::thread::sleep(Duration::from_millis(80));
    assert!(
        !app.screen().matches("Hidden Toast")?,
        "max_visible=0 must render 0 toasts"
    );
    Ok(())
}

#[component]
fn ToastViewportSiblingLayoutScene() -> impl IntoElement {
    view()
        .flex_1()
        .gap(px(20.0))
        .child(view().flex_1().test_id("sibling-main").child(text("Main content")))
        .child(toast_viewport())
}

#[test]
fn sibling_toast_viewport_does_not_consume_parent_gap() -> Result<(), String> {
    let mut config = EngineConfig::new(windowed_root::<ToastViewportSiblingLayoutScene>());
    config.environment.os = Os::MacOs;
    config.environment.idiom = Idiom::Desktop;
    config.viewport = size(px(900.0), px(700.0));
    let mut app = Headless::start(config).map_err(|e| e.to_string())?;
    app.wait_for("Main content")?;

    let main_bounds = app
        .screen()
        .layout("id:sibling-main")?
        .expect("sibling-main layout")
        .bounds;
    assert_eq!(
        main_bounds.size.height.0, 700.0,
        "sibling ToastViewport must not consume parent gap"
    );
    Ok(())
}

#[component]
fn SyntaxThemeSignalCompatScene() -> impl IntoElement {
    let active = signal(dracula());
    syntax_theme()
        .theme(active)
        .child(code_block("let x = 1;").language("rs").test_id("sig-code"))
}

#[test]
fn syntax_theme_accepts_signal_of_definition_directly() -> Result<(), String> {
    let mut config = EngineConfig::new(windowed_root::<SyntaxThemeSignalCompatScene>());
    config.environment.os = Os::MacOs;
    config.environment.idiom = Idiom::Desktop;
    let mut app = Headless::start(config).map_err(|e| e.to_string())?;
    app.wait_for("let x = 1;")?;
    let bg = app
        .screen()
        .view_style("sig-code")?
        .unwrap()
        .background_color
        .unwrap();
    assert_eq!(u32_rgb_hex(bg), "#282a36");
    Ok(())
}

#[component]
fn PowerSearchBooleanScene() -> impl IntoElement {
    let config = PowerSearchConfig {
        name: "BooleanTasks".into(),
        content_search_field_key: None,
        fields: vec![PowerSearchField {
            key: "active".into(),
            label: "Active".into(),
            default_operator: Some("is".into()),
            operators: vec![PowerSearchOperator {
                key: "is".into(),
                label: Some("is".into()),
                value: PowerSearchOperatorValue {
                    r#type: "boolean".into(),
                    ..Default::default()
                },
                ..Default::default()
            }],
            ..Default::default()
        }],
    };
    let filters = vec![PowerSearchFilter {
        field: "active".into(),
        operator: "is".into(),
        value: PowerSearchFilterValue::boolean(false),
        is_read_only: None,
    }];
    view()
        .p(px(16.0))
        .child(power_search().config(config).filters(filters))
}

#[test]
fn power_search_boolean_filter_value_renders_and_edits() -> Result<(), String> {
    let mut config = EngineConfig::new(windowed_root::<PowerSearchBooleanScene>());
    config.environment.os = Os::MacOs;
    config.environment.idiom = Idiom::Desktop;
    let mut app = Headless::start(config).map_err(|e| e.to_string())?;

    app.wait_for("Active: is false")?;
    app.press("Active: is false")?;
    app.wait_for("role:button[Apply]")?;
    let apply_state = app
        .screen()
        .accessibility_state("role:button[Apply]")?;
    assert!(
        !apply_state.disabled,
        "Apply button must be enabled for valid boolean filter value"
    );
    Ok(())
}

#[component]
fn RustDynamicChildrenViewportScene() -> impl IntoElement {
    let ready = signal(false);
    view()
        .flex_1()
        .gap(px(20.0))
        .child(
            view()
                .test_id("dynamic-sibling-main")
                .flex_1()
                .child(button("Make Ready").on_click(move || ready.set(true))),
        )
        .child(toast_viewport().child(when(
            move || ready.get(),
            || text("Rust Dynamic Child Loaded"),
        )))
}

#[test]
fn rust_toast_viewport_renders_dynamic_children_that_start_empty() -> Result<(), String> {
    let mut config = EngineConfig::new(windowed_root::<RustDynamicChildrenViewportScene>());
    config.environment.os = Os::MacOs;
    config.environment.idiom = Idiom::Desktop;
    config.viewport = size(px(900.0), px(700.0));
    let mut app = Headless::start(config).map_err(|e| e.to_string())?;

    app.wait_for("Make Ready")?;
    let before = app
        .screen()
        .layout("id:dynamic-sibling-main")?
        .expect("dynamic-sibling-main")
        .bounds;
    assert_eq!(
        before.size.height.0, 700.0,
        "empty dynamic ToastViewport must not consume parent flex gap"
    );

    app.press("Make Ready")?;
    app.wait_for("Rust Dynamic Child Loaded")?;
    Ok(())
}

#[component]
fn RustRtlToastChild() -> impl IntoElement {
    let show = use_toast();
    view()
        .p(px(16.0))
        .gap(px(8.0))
        .child(button("Show Short").on_click(move || {
            let _ = show.show(
                ToastOptions::new("Short")
                    .end_content("END_SHORT")
                    .is_auto_hide(false),
            );
        }))
        .child(button("Show Wide").on_click(move || {
            let _ = show.show(
                ToastOptions::new("A much longer toast notification message for trailing edge")
                    .end_content("END_WIDE")
                    .is_auto_hide(false),
            );
        }))
}

#[component]
fn RustRtlToastScene() -> impl IntoElement {
    let locale = signal(SharedString::from("ar"));
    let dir = computed(move || {
        if locale.get() == "ar" {
            Some(TextDirection::Rtl)
        } else {
            Some(TextDirection::Ltr)
        }
    });
    internationalization_provider()
        .locale(locale)
        .dir(dir)
        .child(
            view()
                .child(button("Toggle Locale").on_click(move || {
                    locale.set(if locale.get_untracked() == "ar" {
                        SharedString::from("en")
                    } else {
                        SharedString::from("ar")
                    });
                }))
                .child(
                    toast_viewport()
                        .position(Some(ToastPosition::BottomEnd))
                        .child(rust_rtl_toast_child()),
                ),
        )
}

#[test]
fn rust_toast_viewport_under_internationalization_provider_rtl_positions_at_bottom_left()
-> Result<(), String> {
    let mut config = EngineConfig::new(windowed_root::<RustRtlToastScene>());
    config.environment.os = Os::MacOs;
    config.environment.idiom = Idiom::Desktop;
    config.viewport = size(px(900.0), px(700.0));
    let mut app = Headless::start(config).map_err(|e| e.to_string())?;

    app.wait_for("Show Short")?;
    app.press("Show Short")?;
    app.wait_for("END_SHORT")?;
    app.press("Show Wide")?;
    app.wait_for("END_WIDE")?;

    let short_bounds = app.screen().layout("Short")?.expect("Short").bounds;
    let wide_bounds = app
        .screen()
        .layout("A much longer toast notification message for trailing edge")?
        .expect("Wide")
        .bounds;
    assert!(
        short_bounds.origin.x.0 < 200.0,
        "expected RTL BottomEnd toast on left side (<200px), got x={}",
        short_bounds.origin.x.0
    );
    assert!(
        (short_bounds.origin.x.0 - wide_bounds.origin.x.0).abs() <= 2.0,
        "expected RTL BottomEnd toasts aligned on left edge, got short={} wide={}",
        short_bounds.origin.x.0,
        wide_bounds.origin.x.0
    );

    app.press("Toggle Locale")?;
    std::thread::sleep(Duration::from_millis(60));
    let ltr_short = app.screen().layout("END_SHORT")?.expect("END_SHORT").bounds;
    let ltr_wide = app.screen().layout("END_WIDE")?.expect("END_WIDE").bounds;
    assert!(
        ltr_short.origin.x.0 > 500.0,
        "expected LTR BottomEnd toast on right side (>500px), got x={}",
        ltr_short.origin.x.0
    );
    let short_right = ltr_short.origin.x.0 + ltr_short.size.width.0;
    let wide_right = ltr_wide.origin.x.0 + ltr_wide.size.width.0;
    assert!(
        (short_right - wide_right).abs() <= 2.0,
        "expected LTR BottomEnd toasts aligned on right edge, got short_right={} wide_right={}",
        short_right,
        wide_right
    );
    Ok(())
}
