//! Shared interactive styling, disabled tab-stop contract, and pointer activation
//! primitives for Astryx Neutral Rust controls.
//!
//! Mirrors upstream `@astryxdesign/core` utilities:
//! - `utils/interactionOverlay.stylex.ts` + `utils/focusOutline.stylex.ts`
//! - `utils/disabledInteraction.ts`
//! - NSH Web non-button / non-focusable pointer activation invariants

// Shared foundation primitives adopted incrementally by downstream component PRs.
#![allow(dead_code)]

use crate::theme;
use nsh_core::{element::StyleRefinement, keymap::Keystroke, prelude::*};

/// Standard focus ring width (`--focus-outline-width`: `2px`).
pub(crate) const FOCUS_RING_WIDTH: f32 = 2.0;
/// Standard focus ring offset (`--focus-outline-offset`: `3px`).
pub(crate) const FOCUS_RING_OFFSET: f32 = 3.0;
/// Subtle scale-down factor on press when reduced motion is off.
pub(crate) const PRESS_SCALE_FACTOR: f32 = 0.98;

/// Semantic tone for a keyboard `:focus-visible` ring.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub(crate) enum FocusRingTone {
    /// Standard theme accent focus ring (`theme::focus()`).
    #[default]
    Accent,
    /// Destructive / error focus ring (`theme::danger()`).
    Danger,
}

/// Configuration for [`interactive_chrome`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct InteractiveChromeOptions {
    /// Apply hover (`theme::button_hover`) and pressed (`theme::button_pressed`) overlays.
    pub overlay: bool,
    /// Apply a subtle `0.98` scale on press while enabled and `!reduce_motion()`.
    pub press_scale: bool,
    /// Keyboard `:focus-visible` outline color tone.
    pub focus_ring: FocusRingTone,
}

impl Default for InteractiveChromeOptions {
    fn default() -> Self {
        Self {
            overlay: true,
            press_scale: false,
            focus_ring: FocusRingTone::Accent,
        }
    }
}

/// Applies `Cursor::Pointer` while `enabled()` is true and `Cursor::Default` otherwise.
pub(crate) fn interactive_cursor<E: Styled>(
    element: E,
    enabled: impl Fn() -> bool + Copy + 'static,
) -> E {
    element.cursor(move || {
        if enabled() {
            Cursor::Pointer
        } else {
            Cursor::Default
        }
    })
}

/// Applies the Neutral `:focus-visible` outline (`2px` width, `3px` offset).
pub(crate) fn focus_ring_style(style: StyleRefinement, tone: FocusRingTone) -> StyleRefinement {
    style
        .outline(px(FOCUS_RING_WIDTH))
        .outline_offset(px(FOCUS_RING_OFFSET))
        .outline_color(move || match tone {
            FocusRingTone::Accent => theme::focus(),
            FocusRingTone::Danger => theme::danger(),
        })
}

/// Transparent resting fill used by ghost buttons, disclosure triggers, and interactive rows.
pub(crate) fn transparent_fill() -> AdaptiveColor {
    AdaptiveColor::rgb(0, 0).opacity(0.0)
}

/// Composes Neutral interactive chrome onto a `View`:
/// - `cursor: pointer` while enabled (`cursor: default` while disabled)
/// - hover and pressed overlay backgrounds derived from `fill()` (when `options.overlay`)
/// - optional press scale (`0.98`) gated by `!reduce_motion()` (when `options.press_scale`)
/// - standard `:focus-visible` outline (`2px` at `3px` offset)
pub(crate) fn interactive_chrome(
    view: View,
    enabled: impl Fn() -> bool + Copy + 'static,
    fill: impl Fn() -> AdaptiveColor + Copy + 'static,
    options: InteractiveChromeOptions,
) -> View {
    let view = interactive_cursor(view, enabled)
        .focus_visible(move |s| focus_ring_style(s, options.focus_ring));
    let view = if options.overlay {
        view.hover(move |s| {
            s.bg(move || {
                if enabled() {
                    theme::button_hover(fill())
                } else {
                    fill()
                }
            })
        })
    } else {
        view
    };
    if options.overlay || options.press_scale {
        view.active(move |mut s| {
            if options.overlay {
                s = s.bg(move || {
                    if enabled() {
                        theme::button_pressed(fill())
                    } else {
                        fill()
                    }
                });
            }
            if options.press_scale {
                s = s.scale(move || {
                    if enabled() && !reduce_motion() {
                        PRESS_SCALE_FACTOR
                    } else {
                        1.0
                    }
                });
            }
            s
        })
    } else {
        view
    }
}

/// Shorthand for [`interactive_chrome`] over a transparent resting surface.
pub(crate) fn transparent_interactive_chrome(
    view: View,
    enabled: impl Fn() -> bool + Copy + 'static,
) -> View {
    interactive_chrome(
        view,
        enabled,
        transparent_fill,
        InteractiveChromeOptions::default(),
    )
}

/// How a disabled interactive control behaves in keyboard Tab traversal.
///
/// NSH 0.11.1's `.disabled(true)` couples `accessibility.state.disabled` (`aria-disabled="true"`
/// on Web) with `ViewProps::focus_stop() == false` (and `nsh.js`'s `keysOff()`), which removes
/// the element from Tab order and blocks `.focus()`. Choosing between these two variants lets
/// each control opt into the exact contract it needs from one shared seam.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum DisabledTabStop {
    /// Stay focusable in Tab order (`tabIndex="0"`) with a working `:focus-visible` ring so
    /// keyboard users can reach `disabledMessage` tooltips and `on_focus`/`on_blur` still fire.
    ///
    /// Deliberately omits `.disabled(...)` and `.project_disabled(...)`: in `nsh-core 0.11.1`,
    /// `state::DISABLED` suppresses all interaction variants including `:focus-visible`.
    /// Single-owner closure in [`apply_disabled_contract_with_keys`] provides:
    /// - `.focusable(true)` and Rust-side `.project_data("disabled", ...)` (`data-disabled:` styles)
    /// - `.capture_keys(...)` capturing `Space`/`Enter` when disabled (preventing Web page scroll)
    ///   while preserving the caller's enabled `KeyCapture`
    /// - a no-op `.on_press(...)` interceptor so clicks on a disabled child never bubble through
    ///   `pick_press` to enclosing clickable ancestors (such as `ClickableCard` or `Popover` triggers)
    ///
    /// Pair with `.style_when(disabled, ...)` for dimmed visuals, [`guarded_press`] /
    /// [`guarded_key_down`] for guarded callbacks, and [`disabled_accessibility_description`] for
    /// accessible disabled status.
    Focusable,
    /// Use NSH's native `.disabled(...)`, emitting `aria-disabled="true"` on Web and
    /// blocking activation natively while removing the control from Tab order.
    SkipTabOrder,
}

/// Key capture rule blocking native browser defaults (`Space` page scroll / `Enter`) on a
/// disabled focusable control.
pub(crate) fn disabled_activation_key_capture() -> KeyCapture {
    KeyCapture::keys(
        ["space", "shift+space", "enter", "shift+enter"]
            .map(|key| Keystroke::parse_with(key, false).expect("valid activation key")),
    )
}

/// Single-owner disabled contract for interactive controls that also specify an enabled
/// [`KeyCapture`] rule (for example `CheckboxInput` capturing Space/Enter or `Slider`
/// capturing arrow keys).
///
/// In `nsh-core 0.11.1`, `Prop::KeyCapture` is a single slot; passing `enabled_keys` here
/// guarantees disabled activation capture never clobbers the control's enabled key capture.
pub(crate) fn apply_disabled_contract_with_keys(
    view: View,
    disabled: impl Fn() -> bool + Copy + 'static,
    tab_stop: DisabledTabStop,
    enabled_keys: impl Fn() -> KeyCapture + Copy + 'static,
) -> View {
    let view = interactive_cursor(view, move || !disabled());
    match tab_stop {
        DisabledTabStop::Focusable => view
            .focusable(true)
            .project_data("disabled", disabled)
            .capture_keys(move || {
                if disabled() {
                    disabled_activation_key_capture()
                } else {
                    enabled_keys()
                }
            })
            // Absorb pointer presses on the disabled focusable control itself so clicks
            // never fall through `pick_press` to an enclosing ClickableCard or Popover trigger.
            // Multiple `on_press` listeners chain in `nsh-core`, so a caller's `guarded_press`
            // added afterward still runs normally when enabled.
            .on_press(move |_: &PressEvent| {}),
        DisabledTabStop::SkipTabOrder => view.disabled(disabled).capture_keys(move || {
            if disabled() {
                KeyCapture::None
            } else {
                enabled_keys()
            }
        }),
    }
}

/// Applies the shared disabled interaction contract to an interactive `View` that needs
/// no custom [`KeyCapture`] while enabled.
///
/// Controls that call `.capture_keys(...)` in the enabled state should call
/// [`apply_disabled_contract_with_keys`] instead so one owner manages `Prop::KeyCapture`.
pub(crate) fn apply_disabled_contract(
    view: View,
    disabled: impl Fn() -> bool + Copy + 'static,
    tab_stop: DisabledTabStop,
) -> View {
    match tab_stop {
        DisabledTabStop::Focusable => {
            apply_disabled_contract_with_keys(view, disabled, tab_stop, || KeyCapture::None)
        }
        DisabledTabStop::SkipTabOrder => {
            interactive_cursor(view, move || !disabled()).disabled(disabled)
        }
    }
}

/// Whether a reason string already begins with an explicit standalone disabled state prefix
/// (`"Disabled"`, `"Disabled."`, `"Disabled:"`, `"已禁用"`, `"已禁用："`, etc.).
fn starts_with_disabled_state_prefix(text: &str) -> bool {
    let trimmed = text.trim();
    if let Some(rest) = trimmed.strip_prefix("已禁用") {
        return rest.is_empty() || rest.starts_with(['.', ':', '：', '。']);
    }
    if trimmed
        .get(..8)
        .is_some_and(|head| head.eq_ignore_ascii_case("disabled"))
    {
        let rest = &trimmed[8..];
        return rest.is_empty() || rest.starts_with(['.', ':', ';']);
    }
    false
}

/// Composes an accessibility description for a focusable-disabled control, ensuring an
/// unambiguous standalone disabled state segment (`"Disabled"` or `"已禁用"`) plus any
/// `disabled_message` reason remain announced to assistive technology even when
/// `DisabledTabStop::Focusable` cannot emit `aria-disabled="true"` in NSH 0.11.1.
///
/// Reads locale from [`crate::components::i18n::current_locale`] so `<InternationalizationProvider>`
/// overrides take precedence over the host locale.
pub(crate) fn disabled_accessibility_description(
    disabled: bool,
    disabled_message: Option<SharedString>,
    existing: Option<SharedString>,
) -> Option<SharedString> {
    let mut parts: Vec<String> = Vec::new();
    if let Some(base) = existing.filter(|s| !s.trim().is_empty()) {
        parts.push(base.trim().to_owned());
    }
    if disabled {
        let locale = super::i18n::current_locale();
        let is_zh = locale
            .split(['-', '_'])
            .next()
            .is_some_and(|lang| lang.eq_ignore_ascii_case("zh"));
        let state_label = if is_zh { "已禁用" } else { "Disabled" };
        let reason = disabled_message.filter(|s| !s.trim().is_empty());
        let has_prefix = reason
            .as_deref()
            .is_some_and(starts_with_disabled_state_prefix);
        if !has_prefix {
            parts.push(state_label.to_owned());
        }
        if let Some(reason) = reason {
            parts.push(reason.trim().to_owned());
        }
    }
    if parts.is_empty() {
        None
    } else {
        Some(parts.join(". ").into())
    }
}

/// Whether `key` is a standard button/toggle keyboard activation key (`Enter` or `Space`).
pub(crate) fn is_activation_key(key: &str) -> bool {
    key == "Enter" || key == " "
}

/// Attaches `.on_press(...)` that suppresses `on_activate` whenever `disabled()` is true.
pub(crate) fn guarded_press(
    view: View,
    disabled: impl Fn() -> bool + Copy + 'static,
    on_activate: impl Fn(&PressEvent) + 'static,
) -> View {
    view.on_press(move |press: &PressEvent| {
        if !disabled() {
            on_activate(press);
        }
    })
}

/// Attaches `.on_key_down(...)` that suppresses `Enter` and `Space` when `disabled()` is true
/// while letting non-activation keys (`Escape`, `Tab`, arrow keys) pass through, mirroring
/// upstream `disabledInteraction.ts`.
///
/// Pure event filter: never touches `Prop::KeyCapture`, which is owned by
/// [`apply_disabled_contract`] / [`apply_disabled_contract_with_keys`].
pub(crate) fn guarded_key_down(
    view: View,
    disabled: impl Fn() -> bool + Copy + 'static,
    on_key: impl Fn(&KeyEvent) + 'static,
) -> View {
    view.on_key_down(move |event: &KeyEvent| {
        if disabled() && is_activation_key(event.key.as_ref()) {
            return;
        }
        on_key(event);
    })
}

/// Attaches non-focusable pointer activation to an element that already declares an
/// explicit non-button ARIA role (such as `AccessibilityRole::Option` in combobox
/// listboxes: `CommandPalette`, `MultiSelector`, `Typeahead`).
///
/// Guarantees:
/// - `.focusable(false)` keeps the option out of Tab order (`tabIndex` omitted on Web).
/// - `cursor: pointer` while enabled, `cursor: default` while disabled.
/// - `.on_press(...)` is suppressed when `disabled()` is true; because the element has
///   an explicit ARIA role, NSH Web preserves that role rather than emitting `role="button"`.
pub(crate) fn non_focusable_option_press(
    view: View,
    disabled: impl Fn() -> bool + Copy + 'static,
    on_activate: impl Fn(&PressEvent) + 'static,
) -> View {
    interactive_cursor(view, move || !disabled())
        .focusable(false)
        .on_press(move |press: &PressEvent| {
            if !disabled() {
                on_activate(press);
            }
        })
}

/// Attaches non-focusable pointer activation to a non-button container or label (for example
/// `FieldLabel`, `ChatComposer` body wrapper, or a backdrop surface) without turning it into
/// an accidental `role="button"` or Tab stop on NSH Web.
///
/// Single-owner design:
/// On NSH Web (`nsh.js`), `.on_press(...)` only assigns `role="button"` when `role` is
/// `AccessibilityRole::None`. Setting `AccessibilityRole::Group` (a valid WAI-ARIA
/// non-interactive container role with `AccessibilityRole::is_control() == false`) +
/// `.focusable(false)` + native `.on_press(...)` keeps NSH's built-in `input::Press` / `nsh.js`
/// press recognizer as the sole authoritative owner — preserving full parity for slow clicks,
/// custom child `long_press_delay`, touch `scroll()` `SCROLL_PRESS_DELAY` / `PRESS_RETENTION`,
/// pan takeover, text selection drags, and nested interactive buttons, while emitting
/// `role="group"` (never `role="button"`) and no `tabIndex`.
pub(crate) fn non_button_pointer_activate(
    view: View,
    disabled: impl Fn() -> bool + Copy + 'static,
    on_activate: impl Fn(&PressEvent) + 'static,
) -> View {
    view.role(AccessibilityRole::Group)
        .focusable(false)
        .on_press(move |press: &PressEvent| {
            if !disabled() {
                on_activate(press);
            }
        })
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;
    use crate::components::i18n::internationalization_provider;
    use nsh_core::{
        MountItem, NodeId, ViewStyle,
        platform::{Idiom, Os},
    };
    use nsh_engine::EngineConfig;
    use nsh_testing::{DragOptions, Headless, windowed_root};
    use std::{
        collections::HashMap,
        sync::{Arc, Mutex},
        time::Duration,
    };

    #[test]
    fn activation_key_and_disabled_prefix_rules() {
        assert!(is_activation_key("Enter"));
        assert!(is_activation_key(" "));
        assert!(!is_activation_key("Escape"));
        assert!(!is_activation_key("Tab"));
        assert!(!is_activation_key("ArrowDown"));

        assert!(starts_with_disabled_state_prefix("Disabled"));
        assert!(starts_with_disabled_state_prefix("Disabled. Locked"));
        assert!(starts_with_disabled_state_prefix("Disabled: Locked"));
        assert!(starts_with_disabled_state_prefix("已禁用"));
        assert!(starts_with_disabled_state_prefix("已禁用：管理员锁定"));
        // Sentences merely mentioning disabled/禁用 in the middle must still receive the
        // unambiguous standalone state prefix.
        assert!(!starts_with_disabled_state_prefix("Disabled while syncing"));
        assert!(!starts_with_disabled_state_prefix(
            "Action is disabled by policy"
        ));
        assert!(!starts_with_disabled_state_prefix("管理员禁用了此操作"));
    }

    #[test]
    fn disabled_description_respects_i18n_provider_and_emits_unambiguous_prefix()
    -> Result<(), String> {
        #[component]
        fn ZhDisabledButtons() -> impl IntoElement {
            view()
                .child(
                    view()
                        .test_id("zh-btn")
                        .role(AccessibilityRole::Button)
                        .label("提交")
                        .w(px(120.0))
                        .h(px(32.0))
                        .optional_accessibility_description(|| {
                            disabled_accessibility_description(
                                true,
                                Some("需要管理员权限".into()),
                                Some("必填".into()),
                            )
                        }),
                )
                .child(
                    view()
                        .test_id("zh-inline")
                        .role(AccessibilityRole::Button)
                        .label("导出")
                        .w(px(120.0))
                        .h(px(32.0))
                        .optional_accessibility_description(|| {
                            disabled_accessibility_description(
                                true,
                                Some("管理员禁用了此操作".into()),
                                None,
                            )
                        }),
                )
                .child(
                    view()
                        .test_id("zh-plain")
                        .role(AccessibilityRole::Button)
                        .label("锁定")
                        .w(px(120.0))
                        .h(px(32.0))
                        .optional_accessibility_description(|| {
                            disabled_accessibility_description(true, None, None)
                        }),
                )
        }

        #[component]
        fn DescScene() -> impl IntoElement {
            let en_plain = disabled_accessibility_description(true, None, None).unwrap_or_default();
            let en_reason = disabled_accessibility_description(
                true,
                Some("Managed by admin".into()),
                Some("Required".into()),
            )
            .unwrap_or_default();
            let en_inline = disabled_accessibility_description(
                true,
                Some("Action is disabled by policy".into()),
                None,
            )
            .unwrap_or_default();
            let en_prefixed = disabled_accessibility_description(
                true,
                Some("Disabled. Already formatted".into()),
                None,
            )
            .unwrap_or_default();
            let enabled_hint = disabled_accessibility_description(
                false,
                Some("Ignored".into()),
                Some("Hint".into()),
            )
            .unwrap_or_default();

            view()
                .child(text(move || format!("plain={en_plain}")))
                .child(text(move || format!("reason={en_reason}")))
                .child(text(move || format!("inline={en_inline}")))
                .child(text(move || format!("prefixed={en_prefixed}")))
                .child(text(move || format!("enabled={enabled_hint}")))
                .child(
                    internationalization_provider()
                        .locale("zh-CN")
                        .child(zh_disabled_buttons()),
                )
        }

        let mut config = EngineConfig::new(windowed_root::<DescScene>());
        config.environment.os = Os::Linux;
        config.environment.idiom = Idiom::Desktop;
        let mut app = Headless::start(config).map_err(|e| e.to_string())?;
        app.wait_for("plain=Disabled")?;
        app.wait_for("reason=Required. Disabled. Managed by admin")?;
        app.wait_for("inline=Disabled. Action is disabled by policy")?;
        app.wait_for("prefixed=Disabled. Already formatted")?;
        app.wait_for("enabled=Hint")?;

        let zh_desc = app
            .screen()
            .accessibility(Some("id:zh-btn"))?
            .and_then(|a| a.description);
        assert_eq!(zh_desc.as_deref(), Some("必填. 已禁用. 需要管理员权限"));

        let zh_inline = app
            .screen()
            .accessibility(Some("id:zh-inline"))?
            .and_then(|a| a.description);
        assert_eq!(zh_inline.as_deref(), Some("已禁用. 管理员禁用了此操作"));

        let zh_plain = app
            .screen()
            .accessibility(Some("id:zh-plain"))?
            .and_then(|a| a.description);
        assert_eq!(zh_plain.as_deref(), Some("已禁用"));
        Ok(())
    }

    #[test]
    fn focusable_disabled_preserves_focus_ring_enabled_keys_and_blocks_bubble() -> Result<(), String>
    {
        #[component]
        fn FocusableDisabledScene() -> impl IntoElement {
            let focused_name = signal("none");
            let activations = signal(0_i32);
            let other_keys = signal(0_i32);
            let enabled_space_captured = signal(false);
            let disabled_no_handler_space_captured = signal(false);
            let outer_card_clicks = signal(0_i32);

            let custom_keys = || {
                KeyCapture::keys(
                    ["space", "down"].map(|k| Keystroke::parse_with(k, false).expect("valid key")),
                )
            };

            // Enabled control with custom keys via single-owner contract + guarded_key_down
            let first = interactive_chrome(
                guarded_key_down(
                    apply_disabled_contract_with_keys(
                        view()
                            .test_id("btn-first")
                            .role(AccessibilityRole::Checkbox)
                            .label("First")
                            .w(px(120.0))
                            .h(px(32.0))
                            .on_focus(move || focused_name.set("first")),
                        || false,
                        DisabledTabStop::Focusable,
                        custom_keys,
                    ),
                    || false,
                    move |ev: &KeyEvent| {
                        if ev.key == " " {
                            enabled_space_captured.set(ev.default_prevented);
                        }
                    },
                ),
                || true,
                theme::neutral,
                InteractiveChromeOptions::default(),
            );
            let first = guarded_press(first, || false, move |_| activations.update(|n| *n += 1));

            // Focusable disabled control with guarded press/key handlers
            let disabled_focusable = interactive_chrome(
                guarded_key_down(
                    guarded_press(
                        apply_disabled_contract(
                            view()
                                .test_id("btn-locked")
                                .role(AccessibilityRole::Button)
                                .label("Locked Action")
                                .optional_accessibility_description(|| {
                                    disabled_accessibility_description(
                                        true,
                                        Some("Requires admin".into()),
                                        None,
                                    )
                                })
                                .w(px(120.0))
                                .h(px(32.0))
                                .style_when(|| true, |s| s.opacity(0.5))
                                .on_focus(move || focused_name.set("locked")),
                            || true,
                            DisabledTabStop::Focusable,
                        ),
                        || true,
                        move |_| activations.update(|n| *n += 1),
                    ),
                    || true,
                    move |ev| {
                        if ev.key == "Escape" {
                            other_keys.update(|n| *n += 1);
                        }
                    },
                ),
                || false,
                theme::neutral,
                InteractiveChromeOptions::default(),
            );

            // Focusable disabled control WITHOUT guarded_press / guarded_key_down inside a
            // clickable card: apply_disabled_contract alone must capture Space AND block click bubbling.
            let disabled_bare_child = apply_disabled_contract(
                view()
                    .test_id("btn-bare-locked")
                    .role(AccessibilityRole::Button)
                    .label("Bare Locked Child")
                    .w(px(140.0))
                    .h(px(28.0))
                    .on_focus(move || focused_name.set("bare-locked")),
                || true,
                DisabledTabStop::Focusable,
            );
            let outer_card = view()
                .w(px(200.0))
                .h(px(44.0))
                .focusable(false)
                .on_press(move || outer_card_clicks.update(|n| *n += 1))
                .on_key_down(move |ev: &KeyEvent| {
                    if ev.key == " " {
                        disabled_no_handler_space_captured.set(ev.default_prevented);
                    }
                })
                .child(disabled_bare_child);

            let native_disabled = guarded_press(
                apply_disabled_contract(
                    view()
                        .role(AccessibilityRole::Button)
                        .label("Native Disabled")
                        .w(px(120.0))
                        .h(px(32.0))
                        .on_focus(move || focused_name.set("native")),
                    || true,
                    DisabledTabStop::SkipTabOrder,
                ),
                || true,
                move |_| activations.update(|n| *n += 1),
            );

            let last = apply_disabled_contract(
                view()
                    .role(AccessibilityRole::Button)
                    .label("Last")
                    .w(px(120.0))
                    .h(px(32.0))
                    .on_focus(move || focused_name.set("last")),
                || false,
                DisabledTabStop::Focusable,
            );

            view()
                .w(px(300.0))
                .gap(px(8.0))
                .child(first)
                .child(disabled_focusable)
                .child(outer_card)
                .child(native_disabled)
                .child(last)
                .child(text(move || {
                    format!(
                        "focus={} act={} esc={} en_cap={} bare_cap={} card={}",
                        focused_name.get(),
                        activations.get(),
                        other_keys.get(),
                        enabled_space_captured.get(),
                        disabled_no_handler_space_captured.get(),
                        outer_card_clicks.get(),
                    )
                }))
        }

        let mut config = EngineConfig::new(windowed_root::<FocusableDisabledScene>());
        config.environment.os = Os::Linux;
        config.environment.idiom = Idiom::Desktop;
        let mut app = Headless::start(config).map_err(|e| e.to_string())?;
        let styles: Arc<Mutex<HashMap<NodeId, ViewStyle>>> = Arc::new(Mutex::new(HashMap::new()));
        let captured = styles.clone();
        app.observe(move |_, batch| {
            let mut map = captured.lock().unwrap();
            for item in &batch.items {
                if let MountItem::ViewStyle { id, style } = item {
                    map.insert(*id, (**style).clone());
                }
            }
        });
        app.wait_for("role:checkbox[First]")?;
        let first_id = app.screen().id("id:btn-first")?;
        let locked_id = app.screen().id("id:btn-locked")?;

        // Tab 1 -> First (enabled): preserves 2pt/3pt :focus-visible outline AND enabled KeyCapture
        app.press_key("tab")?;
        app.press_key("space")?;
        app.wait_for("focus=first act=0 esc=0 en_cap=true bare_cap=false card=0")?;
        let first_outline = styles.lock().unwrap().get(&first_id).map(|s| s.outline);
        assert_eq!(first_outline.unwrap().width, px(FOCUS_RING_WIDTH));
        assert_eq!(first_outline.unwrap().offset, px(FOCUS_RING_OFFSET));

        // Tab 2 -> Locked Action: stays reachable AND keeps :focus-visible ring
        app.press_key("tab")?;
        app.wait_for("focus=locked act=0 esc=0 en_cap=true bare_cap=false card=0")?;
        let locked_outline = styles.lock().unwrap().get(&locked_id).map(|s| s.outline);
        assert_eq!(locked_outline.unwrap().width, px(FOCUS_RING_WIDTH));
        assert_eq!(locked_outline.unwrap().offset, px(FOCUS_RING_OFFSET));

        // Enter, Space, and pointer press are suppressed on Locked Action
        app.press_key("enter")?;
        app.press_key("space")?;
        app.press("role:button[Locked Action]")?;
        assert!(
            app.screen()
                .shows("focus=locked act=0 esc=0 en_cap=true bare_cap=false card=0")
        );

        // Non-activation key (Escape) still passes through guarded_key_down
        app.press_key("escape")?;
        app.wait_for("focus=locked act=0 esc=1 en_cap=true bare_cap=false card=0")?;

        // Tab 3 -> Bare Locked Child (no guarded_press / guarded_key_down):
        // Space is captured AND clicking it does NOT bubble to outer_card!
        app.press_key("tab")?;
        app.press_key("space")?;
        app.press("role:button[Bare Locked Child]")?;
        app.wait_for("focus=bare-locked act=0 esc=1 en_cap=true bare_cap=true card=0")?;

        // Description carries disabled reason
        let locked_a11y = app
            .screen()
            .accessibility(Some("role:button[Locked Action]"))?
            .expect("locked button a11y");
        assert!(
            locked_a11y
                .description
                .as_deref()
                .unwrap_or_default()
                .contains("Requires admin")
        );

        // Native disabled reports accessibility disabled and is skipped by Tab
        let native_a11y = app
            .screen()
            .accessibility(Some("role:button[Native Disabled]"))?
            .expect("native disabled a11y");
        assert!(native_a11y.disabled);

        // Tab 4 skips Native Disabled and lands directly on Last
        app.press_key("tab")?;
        app.wait_for("focus=last act=0 esc=1 en_cap=true bare_cap=true card=0")?;
        Ok(())
    }

    #[test]
    fn non_focusable_option_and_non_button_pointer_stay_out_of_tab_order() -> Result<(), String> {
        #[component]
        fn PointerHelpersScene() -> impl IntoElement {
            let focused_name = signal("none");
            let option_hits = signal(0_i32);
            let disabled_option_hits = signal(0_i32);
            let wrapper_hits = signal(0_i32);
            let inner_button_hits = signal(0_i32);

            let opt_enabled = non_focusable_option_press(
                view()
                    .role(AccessibilityRole::Option)
                    .label("Option A")
                    .w(px(160.0))
                    .h(px(32.0))
                    .on_focus(move || focused_name.set("option")),
                || false,
                move |_| option_hits.update(|n| *n += 1),
            );

            let opt_disabled = non_focusable_option_press(
                view()
                    .role(AccessibilityRole::Option)
                    .label("Option Disabled")
                    .w(px(160.0))
                    .h(px(32.0)),
                || true,
                move |_| disabled_option_hits.update(|n| *n += 1),
            );

            let wrapper = non_button_pointer_activate(
                view()
                    .test_id("wrapper-surface")
                    .w(px(240.0))
                    .h(px(80.0))
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .on_focus(move || focused_name.set("wrapper"))
                    .child(text("Wrapper Area").w(px(100.0)).h(px(40.0)))
                    .child(interactive_chrome(
                        view()
                            .role(AccessibilityRole::Button)
                            .label("Inner Action")
                            .w(px(100.0))
                            .h(px(32.0))
                            .on_focus(move || focused_name.set("inner"))
                            .on_press(move || inner_button_hits.update(|n| *n += 1)),
                        || true,
                        theme::neutral,
                        InteractiveChromeOptions {
                            press_scale: true,
                            ..Default::default()
                        },
                    )),
                || false,
                move |_| wrapper_hits.update(|n| *n += 1),
            );

            let disabled_wrapper = non_button_pointer_activate(
                view()
                    .test_id("disabled-wrapper")
                    .w(px(160.0))
                    .h(px(32.0))
                    .child(text("Locked Wrapper")),
                || true,
                move |_| wrapper_hits.update(|n| *n += 1),
            );

            let ghost_danger = interactive_chrome(
                transparent_interactive_chrome(
                    view()
                        .role(AccessibilityRole::Button)
                        .label("Danger Ghost")
                        .w(px(120.0))
                        .h(px(32.0)),
                    || true,
                ),
                || true,
                transparent_fill,
                InteractiveChromeOptions {
                    overlay: true,
                    press_scale: false,
                    focus_ring: FocusRingTone::Danger,
                },
            );

            view()
                .w(px(300.0))
                .gap(px(8.0))
                .child(opt_enabled)
                .child(opt_disabled)
                .child(wrapper)
                .child(disabled_wrapper)
                .child(ghost_danger)
                .child(text(move || {
                    format!(
                        "focus={} opt={} dis_opt={} wrap={} inner={}",
                        focused_name.get(),
                        option_hits.get(),
                        disabled_option_hits.get(),
                        wrapper_hits.get(),
                        inner_button_hits.get()
                    )
                }))
        }

        let mut config = EngineConfig::new(windowed_root::<PointerHelpersScene>());
        config.environment.os = Os::Linux;
        config.environment.idiom = Idiom::Desktop;
        let mut app = Headless::start(config).map_err(|e| e.to_string())?;
        app.wait_for("role:option[Option A]")?;

        // First Tab must skip BOTH non-focusable options AND the non-button wrapper,
        // landing directly on the real Inner Action button.
        app.press_key("tab")?;
        app.wait_for("focus=inner opt=0 dis_opt=0 wrap=0 inner=0")?;

        // Option A preserves role=option and activates on pointer press
        let opt_a11y = app
            .screen()
            .accessibility(Some("role:option[Option A]"))?
            .expect("option a11y");
        assert_eq!(opt_a11y.role, Some(AccessibilityRole::Option));
        app.press("role:option[Option A]")?;
        app.wait_for("focus=inner opt=1 dis_opt=0 wrap=0 inner=0")?;

        // Disabled option ignores press
        app.press("role:option[Option Disabled]")?;
        assert!(
            app.screen()
                .shows("focus=inner opt=1 dis_opt=0 wrap=0 inner=0")
        );

        // Non-button wrapper uses AccessibilityRole::Group (never role="button"!)
        let wrapper_a11y = app
            .screen()
            .accessibility(Some("id:wrapper-surface"))?
            .expect("wrapper a11y");
        assert_eq!(wrapper_a11y.role, Some(AccessibilityRole::Group));
        assert!(!AccessibilityRole::Group.is_control());

        // Clicking empty wrapper text activates wrapper without firing inner button
        app.press("Wrapper Area")?;
        app.wait_for("focus=inner opt=1 dis_opt=0 wrap=1 inner=0")?;

        // Dragging past the 10px slop cancels activation on the non-button wrapper
        app.drag(
            "Wrapper Area",
            Point::new(px(30.0), px(0.0)),
            DragOptions::default(),
        )?;
        assert!(
            app.screen()
                .shows("focus=inner opt=1 dis_opt=0 wrap=1 inner=0")
        );

        // Disabled non-button wrapper ignores pointer tap
        app.press("Locked Wrapper")?;
        assert!(
            app.screen()
                .shows("focus=inner opt=1 dis_opt=0 wrap=1 inner=0")
        );

        // Clicking nested Inner Action button activates ONLY inner button, not wrapper
        app.press("role:button[Inner Action]")?;
        app.wait_for("focus=inner opt=1 dis_opt=0 wrap=1 inner=1")?;
        Ok(())
    }

    #[test]
    fn non_button_pointer_activate_matches_native_press_across_all_gesture_edges()
    -> Result<(), String> {
        #[component]
        fn GestureParityScene() -> impl IntoElement {
            let plain_nat = signal(0_i32);
            let plain_nb = signal(0_i32);
            let custom_nat_outer = signal(0_i32);
            let custom_nat_long = signal(0_i32);
            let custom_nb_outer = signal(0_i32);
            let custom_nb_long = signal(0_i32);
            let tiny_nat = signal(0_i32);
            let tiny_nb = signal(0_i32);
            let pan_nat = signal(0_i32);
            let pan_nb = signal(0_i32);
            let pan_starts = signal(0_i32);
            let sel_nat = signal(0_i32);
            let sel_nb = signal(0_i32);

            view()
                .w(px(300.0))
                .h(px(460.0))
                .p(px(16.0))
                .gap(px(8.0))
                // 1) Plain surface with NO on_long_press: 600ms slow click must still fire!
                .child(
                    view()
                        .test_id("plain-nat")
                        .w(px(120.0))
                        .h(px(28.0))
                        .on_press(move || plain_nat.update(|n| *n += 1)),
                )
                .child(non_button_pointer_activate(
                    view().test_id("plain-nb").w(px(120.0)).h(px(28.0)),
                    || false,
                    move |_| plain_nb.update(|n| *n += 1),
                ))
                // 2) Child with custom .long_press_delay(250.0) held 300ms: outer must NOT fire!
                .child(
                    view()
                        .w(px(120.0))
                        .h(px(28.0))
                        .on_press(move || custom_nat_outer.update(|n| *n += 1))
                        .child(
                            view()
                                .test_id("nat-short-long")
                                .w(px(48.0))
                                .h(px(28.0))
                                .long_press_delay(250.0)
                                .on_long_press(move || custom_nat_long.update(|n| *n += 1)),
                        ),
                )
                .child(non_button_pointer_activate(
                    view().w(px(120.0)).h(px(28.0)).child(
                        view()
                            .test_id("nb-short-long")
                            .w(px(48.0))
                            .h(px(28.0))
                            .long_press_delay(250.0)
                            .on_long_press(move || custom_nb_long.update(|n| *n += 1)),
                    ),
                    || false,
                    move |_| custom_nb_outer.update(|n| *n += 1),
                ))
                // 3) Out-of-bounds release > 8px PRESS_RETENTION while <= 10px slop
                .child(
                    view()
                        .test_id("tiny-nat")
                        .w(px(2.0))
                        .h(px(2.0))
                        .on_press(move || tiny_nat.update(|n| *n += 1)),
                )
                .child(non_button_pointer_activate(
                    view().test_id("tiny-nb").w(px(2.0)).h(px(2.0)),
                    || false,
                    move |_| tiny_nb.update(|n| *n += 1),
                ))
                // 4) 7px pan takeover while <= 10px slop (no on_touch delay!)
                .child(
                    view()
                        .w(px(120.0))
                        .h(px(28.0))
                        .pan_activation(PanActivation::default().active_offset_x(px(4.0)))
                        .on_pan_start(move |_: &PanEvent| pan_starts.update(|n| *n += 1))
                        .child(
                            view()
                                .test_id("nat-in-pan")
                                .w(px(100.0))
                                .h(px(28.0))
                                .on_press(move || pan_nat.update(|n| *n += 1)),
                        ),
                )
                .child(
                    view()
                        .w(px(120.0))
                        .h(px(28.0))
                        .pan_activation(PanActivation::default().active_offset_x(px(4.0)))
                        .on_pan_start(move |_: &PanEvent| pan_starts.update(|n| *n += 1))
                        .child(non_button_pointer_activate(
                            view().test_id("nb-in-pan").w(px(100.0)).h(px(28.0)),
                            || false,
                            move |_| pan_nb.update(|n| *n += 1),
                        )),
                )
                // 5) Text selection drag inside selectable wrapper
                .child(
                    view().selectable(true).w(px(260.0)).h(px(32.0)).child(
                        view()
                            .w(px(240.0))
                            .h(px(28.0))
                            .on_press(move || sel_nat.update(|n| *n += 1))
                            .child(text("Selectable native row text")),
                    ),
                )
                .child(
                    view().selectable(true).w(px(260.0)).h(px(32.0)).child(
                        non_button_pointer_activate(
                            view()
                                .w(px(240.0))
                                .h(px(28.0))
                                .child(text("Selectable helper row text")),
                            || false,
                            move |_| sel_nb.update(|n| *n += 1),
                        ),
                    ),
                )
                .child(text(move || {
                    format!(
                        "slow=({},{}) short=({},{},{},{}) tiny=({},{}) pan=({},{},{}) sel=({},{})",
                        plain_nat.get(),
                        plain_nb.get(),
                        custom_nat_long.get(),
                        custom_nat_outer.get(),
                        custom_nb_long.get(),
                        custom_nb_outer.get(),
                        tiny_nat.get(),
                        tiny_nb.get(),
                        pan_nat.get(),
                        pan_nb.get(),
                        pan_starts.get(),
                        sel_nat.get(),
                        sel_nb.get(),
                    )
                }))
        }

        let mut cfg = EngineConfig::new(windowed_root::<GestureParityScene>());
        cfg.environment.os = Os::Linux;
        cfg.environment.idiom = Idiom::Desktop;
        let mut app = Headless::start(cfg).map_err(|e| e.to_string())?;
        app.wait_for("slow=(0,0) short=(0,0,0,0) tiny=(0,0) pan=(0,0,0) sel=(0,0)")?;

        let mut hold_600 = DragOptions::default();
        hold_600.hold = Some(Duration::from_millis(600));
        app.drag("id:plain-nat", Point::default(), hold_600)?;
        let mut hold_600_nb = DragOptions::default();
        hold_600_nb.hold = Some(Duration::from_millis(600));
        app.drag("id:plain-nb", Point::default(), hold_600_nb)?;

        let mut hold_300 = DragOptions::default();
        hold_300.hold = Some(Duration::from_millis(300));
        app.drag("id:nat-short-long", Point::default(), hold_300)?;
        let mut hold_300_nb = DragOptions::default();
        hold_300_nb.hold = Some(Duration::from_millis(300));
        app.drag("id:nb-short-long", Point::default(), hold_300_nb)?;

        app.drag(
            "id:tiny-nat",
            Point::new(px(9.5), px(0.0)),
            DragOptions::default(),
        )?;
        app.drag(
            "id:tiny-nb",
            Point::new(px(9.5), px(0.0)),
            DragOptions::default(),
        )?;

        app.drag(
            "id:nat-in-pan",
            Point::new(px(7.0), px(0.0)),
            DragOptions::default(),
        )?;
        app.drag(
            "id:nb-in-pan",
            Point::new(px(7.0), px(0.0)),
            DragOptions::default(),
        )?;

        app.drag(
            "Selectable native row text",
            Point::new(px(40.0), px(0.0)),
            DragOptions::default(),
        )?;
        app.drag(
            "Selectable helper row text",
            Point::new(px(40.0), px(0.0)),
            DragOptions::default(),
        )?;

        app.wait_for("slow=(1,1) short=(1,0,1,0) tiny=(0,0) pan=(0,0,2) sel=(0,0)")?;

        // 6) Touch inside scroll(): quick (<130ms) 9.5px out-of-bounds release must NOT fire!
        #[component]
        fn TouchScrollScene() -> impl IntoElement {
            let tiny_nat = signal(0_i32);
            let tiny_nb = signal(0_i32);
            scroll().w(px(260.0)).h(px(200.0)).child(
                view()
                    .p(px(20.0))
                    .gap(px(20.0))
                    .child(
                        view()
                            .test_id("scroll-tiny-nat")
                            .w(px(2.0))
                            .h(px(2.0))
                            .on_press(move || tiny_nat.update(|n| *n += 1)),
                    )
                    .child(non_button_pointer_activate(
                        view().test_id("scroll-tiny-nb").w(px(2.0)).h(px(2.0)),
                        || false,
                        move |_| tiny_nb.update(|n| *n += 1),
                    ))
                    .child(text(move || {
                        format!("touch_scroll=({},{})", tiny_nat.get(), tiny_nb.get())
                    })),
            )
        }
        let mut touch_cfg = EngineConfig::new(windowed_root::<TouchScrollScene>());
        touch_cfg.environment.os = Os::Ios;
        touch_cfg.environment.idiom = Idiom::Phone;
        let mut touch_app = Headless::start(touch_cfg).map_err(|e| e.to_string())?;
        touch_app.wait_for("touch_scroll=(0,0)")?;
        touch_app.drag(
            "id:scroll-tiny-nat",
            Point::new(px(9.5), px(0.0)),
            DragOptions::default(),
        )?;
        touch_app.drag(
            "id:scroll-tiny-nb",
            Point::new(px(9.5), px(0.0)),
            DragOptions::default(),
        )?;
        assert!(touch_app.screen().shows("touch_scroll=(0,0)"));
        Ok(())
    }
}
