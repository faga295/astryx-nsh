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
use std::{cell::Cell, rc::Rc};

/// Standard focus ring width (`--focus-outline-width`: `2px`).
pub(crate) const FOCUS_RING_WIDTH: f32 = 2.0;
/// Standard focus ring offset (`--focus-outline-offset`: `3px`).
pub(crate) const FOCUS_RING_OFFSET: f32 = 3.0;
/// Subtle scale-down factor on press when reduced motion is off.
pub(crate) const PRESS_SCALE_FACTOR: f32 = 0.98;
/// Pointer movement tolerance in logical points matching `nsh.js` press cancellation (`10px`).
pub(crate) const POINTER_DRAG_SLOP: f32 = 10.0;
/// Hit retention padding around element bounds matching `nsh-core` / `nsh.js` (`8px`).
pub(crate) const POINTER_PRESS_RETENTION: f32 = 8.0;
/// Default long-press threshold in milliseconds matching `nsh-core` / `nsh.js` (`500ms`).
pub(crate) const POINTER_LONG_PRESS_THRESHOLD_MS: f64 = 500.0;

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
/// NSH 0.9.0's `.disabled(true)` couples `accessibility.state.disabled` (`aria-disabled="true"`
/// on Web) with `ViewProps::focus_stop() == false` (and `nsh.js`'s `keysOff()`), which removes
/// the element from Tab order and blocks `.focus()`. Choosing between these two variants lets
/// each control opt into the exact contract it needs from one shared seam.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum DisabledTabStop {
    /// Stay focusable in Tab order (`tabIndex="0"`) with a working `:focus-visible` ring so
    /// keyboard users can reach `disabledMessage` tooltips and `on_focus`/`on_blur` still fire.
    ///
    /// Deliberately omits `.disabled(...)` and `.project_disabled(...)`: in `nsh-core 0.9.0`,
    /// `state::DISABLED` suppresses all interaction variants including `:focus-visible`.
    /// Uses `.focusable(true)` + `.project_data("disabled", ...)` and relies on
    /// `.style_when(disabled, ...)` for dimmed visuals plus [`guarded_press`] /
    /// [`guarded_key_down`] and [`disabled_accessibility_description`] for inert disabled
    /// semantics.
    Focusable,
    /// Use NSH's native `.disabled(...)`, emitting `aria-disabled="true"` on Web and
    /// blocking activation natively while removing the control from Tab order.
    SkipTabOrder,
}

/// Applies the shared disabled interaction contract to an interactive `View`.
pub(crate) fn apply_disabled_contract(
    view: View,
    disabled: impl Fn() -> bool + Copy + 'static,
    tab_stop: DisabledTabStop,
) -> View {
    let view = interactive_cursor(view, move || !disabled());
    match tab_stop {
        DisabledTabStop::Focusable => view.focusable(true).project_data("disabled", disabled),
        DisabledTabStop::SkipTabOrder => view.disabled(disabled),
    }
}

/// Composes an accessibility description for a focusable-disabled control, ensuring
/// disabled status and any `disabled_message` reason remain announced to assistive
/// technology (and recognizable to `scripts/parity-check`) even when
/// `DisabledTabStop::Focusable` cannot emit `aria-disabled="true"`.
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
        let already_mentions_state = reason.as_deref().is_some_and(|r| {
            let lower = r.to_ascii_lowercase();
            lower.contains("disabled") || r.contains("禁用")
        });
        if !already_mentions_state {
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

/// Key capture rule blocking native browser defaults (`Space` page scroll / `Enter`) on a
/// disabled focusable control that does not register `.on_press(...)`.
pub(crate) fn disabled_activation_key_capture() -> KeyCapture {
    KeyCapture::keys(
        ["space", "shift+space", "enter", "shift+enter"]
            .map(|key| Keystroke::parse_with(key, false).expect("valid activation key")),
    )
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

/// Attaches `.capture_keys(...)` + `.on_key_down(...)` that captures and suppresses `Enter`
/// and `Space` when `disabled()` is true (preventing Web page scroll on Space even when no
/// `.on_press(...)` listener is mounted) while letting non-activation keys (`Escape`, `Tab`,
/// arrow keys) pass through, mirroring upstream `disabledInteraction.ts`.
pub(crate) fn guarded_key_down(
    view: View,
    disabled: impl Fn() -> bool + Copy + 'static,
    on_key: impl Fn(&KeyEvent) + 'static,
) -> View {
    view.capture_keys(move || {
        if disabled() {
            disabled_activation_key_capture()
        } else {
            KeyCapture::None
        }
    })
    .on_key_down(move |event: &KeyEvent| {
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

/// Whether a pointer press-down/press-up pair stayed within the tap drag threshold.
pub(crate) fn within_press_slop(start: Point<Points>, end: Point<Points>) -> bool {
    let dx = end.x.0 - start.x.0;
    let dy = end.y.0 - start.y.0;
    dx.hypot(dy) <= POINTER_DRAG_SLOP
}

/// Whether a local release point stays within element bounds plus `POINTER_PRESS_RETENTION` (`8px`).
pub(crate) fn within_retention_bounds(size: Size<Points>, local: Point<Points>) -> bool {
    let r = POINTER_PRESS_RETENTION;
    local.x.0 >= -r
        && local.y.0 >= -r
        && local.x.0 <= size.width.0 + r
        && local.y.0 <= size.height.0 + r
}

#[derive(Clone, Copy, Debug)]
struct ArmedPointerPress {
    /// Page coordinates where `on_press_down` began.
    start_page: Point<Points>,
    /// Element page origin computed from `press.page_position - press.position`.
    origin_page: Point<Points>,
    /// Whether this press began with a real `TouchPhase::Start` (as opposed to a synthetic
    /// `element.click()` or quick-scroll-tap that delivers `PressDown` + `PressUp` alone).
    saw_touch: bool,
    /// `TouchPhase::Start` timestamp (ms) when `saw_touch` is true.
    start_ts: Option<f64>,
    /// Set to `true` only when `TouchPhase::End` arrives before `on_press_up`. Cancelled
    /// presses (pan/scroll takeover, text selection drag, slop cancel) fire `on_press_up`
    /// while the pointer is still down (`touch_ended == false`).
    touch_ended: bool,
    /// Last page coordinates observed from `TouchPhase::Move` / `TouchPhase::End`.
    last_page: Point<Points>,
    /// `TouchPhase::End` timestamp (ms) used to reject long-press holds (`>= 500ms`).
    end_ts: Option<f64>,
}

/// Attaches non-focusable pointer activation to a non-button container or label whose
/// `AccessibilityRole` is `None` (for example `FieldLabel`, `ChatComposer` body wrapper,
/// or a backdrop surface).
///
/// Why this avoids `.on_press(...)`:
/// On NSH Web (`nsh.js`), registering `onPress` or `onLongPress` sets `el._button = true`,
/// which causes `updateAria` to emit `role="button"` whenever `role` is `None`, even if
/// `.focusable(false)` is set. Listening only to `on_press_down` + `on_press_up` +
/// `on_touch` + `on_layout` still participates in NSH's `has_tap` / `pickPress` hit routing
/// (so nested buttons win taps and mouse, touch, and synthetic clicks all work) while keeping
/// both `el._pressable` and `el._button` false: no `role="button"` and no Tab stop.
///
/// Cancellation parity with native `.on_press(...)`:
/// - Rejects mid-drag cancellations (ancestor `Pan` / `Scroll` takeover, text selection drag,
///   slop cancel) because `on_press_up` arrives before `TouchPhase::End`.
/// - Rejects releases outside element bounds + `8px` `PRESS_RETENTION`.
/// - Rejects holds `>= 500ms` so descendant `.on_long_press(...)` triggers (e.g. `ContextMenu`)
///   never fire an outer tap on release.
pub(crate) fn non_button_pointer_activate(
    view: View,
    disabled: impl Fn() -> bool + Copy + 'static,
    on_activate: impl Fn(&PressEvent) + 'static,
) -> View {
    let layout_size: Rc<Cell<Option<Size<Points>>>> = Rc::new(Cell::new(None));
    let pending_touch_ts: Rc<Cell<Option<f64>>> = Rc::new(Cell::new(None));
    let armed: Rc<Cell<Option<ArmedPointerPress>>> = Rc::new(Cell::new(None));

    let layout_size_on_layout = layout_size.clone();
    let pending_ts_down = pending_touch_ts.clone();
    let pending_ts_touch = pending_touch_ts.clone();
    let armed_down = armed.clone();
    let armed_touch = armed.clone();

    view.focusable(false)
        .on_layout(move |bounds: &Bounds<Points>| {
            layout_size_on_layout.set(Some(bounds.size));
        })
        .on_press_down(move |press: &PressEvent| {
            let start_ts = pending_ts_down.take();
            if disabled() {
                armed_down.set(None);
                return;
            }
            let origin_page = Point::new(
                px(press.page_position.x.0 - press.position.x.0),
                px(press.page_position.y.0 - press.position.y.0),
            );
            armed_down.set(Some(ArmedPointerPress {
                start_page: press.page_position,
                origin_page,
                saw_touch: start_ts.is_some(),
                start_ts,
                touch_ended: false,
                last_page: press.page_position,
                end_ts: None,
            }));
        })
        .on_touch(move |touch: &nsh_core::TouchEvent| match touch.phase {
            nsh_core::TouchPhase::Start => {
                pending_ts_touch.set(Some(touch.timestamp));
            }
            nsh_core::TouchPhase::Cancel => {
                pending_ts_touch.set(None);
                armed_touch.set(None);
            }
            nsh_core::TouchPhase::Move => {
                let Some(mut state) = armed_touch.get() else {
                    return;
                };
                if let Some(point) = touch.points.first() {
                    state.last_page = point.page;
                    if !within_press_slop(state.start_page, point.page) {
                        armed_touch.set(None);
                    } else {
                        armed_touch.set(Some(state));
                    }
                }
            }
            nsh_core::TouchPhase::End => {
                pending_ts_touch.set(None);
                let Some(mut state) = armed_touch.get() else {
                    return;
                };
                state.touch_ended = true;
                state.end_ts = Some(touch.timestamp);
                if let Some(point) = touch.points.first() {
                    state.last_page = point.page;
                }
                armed_touch.set(Some(state));
            }
        })
        .on_press_up(move |press: &PressEvent| {
            let Some(state) = armed.take() else {
                return;
            };
            if disabled() {
                return;
            }
            let has_press_coords = !(press.clicks == 0 && press.page_position == Point::default());
            if state.saw_touch {
                // Any mid-drag cancellation (pan/scroll/selection drag) fires PressUp before TouchPhase::End.
                if !state.touch_ended {
                    return;
                }
                if let (Some(start_ts), Some(end_ts)) = (state.start_ts, state.end_ts)
                    && end_ts >= start_ts
                    && (end_ts - start_ts) >= POINTER_LONG_PRESS_THRESHOLD_MS
                {
                    return;
                }
                let end_page = if has_press_coords {
                    press.page_position
                } else {
                    state.last_page
                };
                if !within_press_slop(state.start_page, end_page) {
                    return;
                }
                if let Some(size) = layout_size.get() {
                    let local = if has_press_coords {
                        press.position
                    } else {
                        Point::new(
                            px(end_page.x.0 - state.origin_page.x.0),
                            px(end_page.y.0 - state.origin_page.y.0),
                        )
                    };
                    if !within_retention_bounds(size, local) {
                        return;
                    }
                }
            } else if has_press_coords {
                if !within_press_slop(state.start_page, press.page_position) {
                    return;
                }
                if let Some(size) = layout_size.get()
                    && !within_retention_bounds(size, press.position)
                {
                    return;
                }
            }
            on_activate(press);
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
    use nsh_testing::{Headless, windowed_root};
    use std::{
        collections::HashMap,
        sync::{Arc, Mutex},
    };

    #[test]
    fn activation_key_drag_slop_and_retention_boundaries() {
        assert!(is_activation_key("Enter"));
        assert!(is_activation_key(" "));
        assert!(!is_activation_key("Escape"));
        assert!(!is_activation_key("Tab"));
        assert!(!is_activation_key("ArrowDown"));

        let origin = Point::new(px(100.0), px(100.0));
        assert!(within_press_slop(origin, Point::new(px(106.0), px(108.0))));
        assert!(!within_press_slop(origin, Point::new(px(110.1), px(100.0))));
        assert!(!within_press_slop(origin, Point::new(px(108.0), px(108.0))));

        let size = Size {
            width: px(20.0),
            height: px(10.0),
        };
        assert!(within_retention_bounds(
            size,
            Point::new(px(-8.0), px(18.0))
        ));
        assert!(!within_retention_bounds(
            size,
            Point::new(px(10.0), px(18.5))
        ));
        assert!(!within_retention_bounds(
            size,
            Point::new(px(-8.5), px(5.0))
        ));
    }

    #[test]
    fn disabled_description_respects_i18n_provider_and_deduplicates_state() -> Result<(), String> {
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
            let en_dedup = disabled_accessibility_description(
                true,
                Some("Disabled while syncing".into()),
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
                .child(text(move || format!("dedup={en_dedup}")))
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
        app.wait_for("dedup=Disabled while syncing")?;
        app.wait_for("enabled=Hint")?;

        let zh_desc = app
            .screen()
            .accessibility(Some("id:zh-btn"))?
            .and_then(|a| a.description);
        assert_eq!(zh_desc.as_deref(), Some("必填. 已禁用. 需要管理员权限"));

        let zh_plain = app
            .screen()
            .accessibility(Some("id:zh-plain"))?
            .and_then(|a| a.description);
        assert_eq!(zh_plain.as_deref(), Some("已禁用"));
        Ok(())
    }

    #[test]
    fn focusable_disabled_preserves_focus_visible_ring_tab_order_and_key_capture()
    -> Result<(), String> {
        #[component]
        fn FocusableDisabledScene() -> impl IntoElement {
            let focused_name = signal("none");
            let activations = signal(0_i32);
            let other_keys = signal(0_i32);

            let first = interactive_chrome(
                apply_disabled_contract(
                    view()
                        .test_id("btn-first")
                        .role(AccessibilityRole::Button)
                        .label("First")
                        .w(px(120.0))
                        .h(px(32.0))
                        .on_focus(move || focused_name.set("first")),
                    || false,
                    DisabledTabStop::Focusable,
                ),
                || true,
                theme::neutral,
                InteractiveChromeOptions::default(),
            );
            let first = guarded_press(first, || false, move |_| activations.update(|n| *n += 1));

            let disabled_focusable = interactive_chrome(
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
                || false,
                theme::neutral,
                InteractiveChromeOptions::default(),
            );
            let disabled_focusable = guarded_press(
                disabled_focusable,
                || true,
                move |_| {
                    activations.update(|n| *n += 1);
                },
            );
            let disabled_focusable = guarded_key_down(
                disabled_focusable,
                || true,
                move |ev| {
                    if ev.key == "Escape" {
                        other_keys.update(|n| *n += 1);
                    }
                },
            );

            let native_disabled = apply_disabled_contract(
                view()
                    .role(AccessibilityRole::Button)
                    .label("Native Disabled")
                    .w(px(120.0))
                    .h(px(32.0))
                    .on_focus(move || focused_name.set("native")),
                || true,
                DisabledTabStop::SkipTabOrder,
            );
            let native_disabled = guarded_press(
                native_disabled,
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
                .child(native_disabled)
                .child(last)
                .child(text(move || {
                    format!(
                        "focus={} act={} esc={}",
                        focused_name.get(),
                        activations.get(),
                        other_keys.get()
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
        app.wait_for("role:button[First]")?;
        let first_id = app.screen().id("id:btn-first")?;
        let locked_id = app.screen().id("id:btn-locked")?;

        // Tab 1 -> First (enabled) gets the 2pt/3pt :focus-visible outline
        app.press_key("tab")?;
        app.wait_for("focus=first act=0 esc=0")?;
        let first_outline = styles.lock().unwrap().get(&first_id).map(|s| s.outline);
        assert_eq!(first_outline.unwrap().width, px(FOCUS_RING_WIDTH));
        assert_eq!(first_outline.unwrap().offset, px(FOCUS_RING_OFFSET));

        // Tab 2 -> Locked Action (Focusable disabled stays reachable AND keeps its :focus-visible ring!)
        app.press_key("tab")?;
        app.wait_for("focus=locked act=0 esc=0")?;
        let locked_outline = styles.lock().unwrap().get(&locked_id).map(|s| s.outline);
        assert_eq!(
            locked_outline.unwrap().width,
            px(FOCUS_RING_WIDTH),
            "DisabledTabStop::Focusable must preserve :focus-visible outline"
        );
        assert_eq!(locked_outline.unwrap().offset, px(FOCUS_RING_OFFSET));

        // Enter, Space, and pointer press are suppressed on Locked Action
        app.press_key("enter")?;
        app.press_key("space")?;
        app.press("role:button[Locked Action]")?;
        assert!(app.screen().shows("focus=locked act=0 esc=0"));

        // Non-activation keys (Escape) still pass through guarded_key_down
        app.press_key("escape")?;
        app.wait_for("focus=locked act=0 esc=1")?;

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

        // Tab 3 skips Native Disabled and lands directly on Last
        app.press_key("tab")?;
        app.wait_for("focus=last act=0 esc=1")?;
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

        // Non-button wrapper keeps AccessibilityRole::None (no accidental button role!)
        let wrapper_a11y = app
            .screen()
            .accessibility(Some("id:wrapper-surface"))?
            .expect("wrapper a11y");
        assert_ne!(wrapper_a11y.role, Some(AccessibilityRole::Button));
        assert!(matches!(
            wrapper_a11y.role,
            None | Some(AccessibilityRole::None)
        ));

        // Clicking empty wrapper text (real pointer down+up) activates wrapper without firing inner button
        app.drag(
            "Wrapper Area",
            Point::new(px(0.0), px(0.0)),
            nsh_testing::DragOptions::default(),
        )?;
        app.wait_for("focus=inner opt=1 dis_opt=0 wrap=1 inner=0")?;

        // Dragging past the 10px slop cancels activation on the non-button wrapper
        app.drag(
            "Wrapper Area",
            Point::new(px(30.0), px(0.0)),
            nsh_testing::DragOptions::default(),
        )?;
        assert!(
            app.screen()
                .shows("focus=inner opt=1 dis_opt=0 wrap=1 inner=0")
        );

        // Disabled non-button wrapper ignores pointer tap
        app.drag(
            "Locked Wrapper",
            Point::new(px(0.0), px(0.0)),
            nsh_testing::DragOptions::default(),
        )?;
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
    fn non_button_pointer_activate_cancels_on_pan_long_press_selection_and_bounds()
    -> Result<(), String> {
        #[component]
        fn CancelledPressScene() -> impl IntoElement {
            let wrap_hits = signal(0_i32);
            let long_hits = signal(0_i32);
            let tiny_nb_hits = signal(0_i32);
            let tiny_nat_hits = signal(0_i32);
            let pan_nb_hits = signal(0_i32);
            let pan_nat_hits = signal(0_i32);
            let pan_starts = signal(0_i32);
            let sel_nb_hits = signal(0_i32);

            let wrap = non_button_pointer_activate(
                view().test_id("nb-wrap").w(px(100.0)).h(px(40.0)).child(
                    view()
                        .test_id("nb-long")
                        .w(px(40.0))
                        .h(px(40.0))
                        .on_long_press(move || long_hits.update(|n| *n += 1)),
                ),
                || false,
                move |_| wrap_hits.update(|n| *n += 1),
            );
            let tiny_nb = non_button_pointer_activate(
                view().test_id("tiny-nb").w(px(2.0)).h(px(2.0)),
                || false,
                move |_| tiny_nb_hits.update(|n| *n += 1),
            );
            let tiny_nat = view()
                .test_id("tiny-nat")
                .w(px(2.0))
                .h(px(2.0))
                .on_press(move || tiny_nat_hits.update(|n| *n += 1));
            let pan_nb = view()
                .w(px(120.0))
                .h(px(40.0))
                .pan_activation(PanActivation::default().active_offset_x(px(4.0)))
                .on_pan_start(move |_: &PanEvent| pan_starts.update(|n| *n += 1))
                .child(non_button_pointer_activate(
                    view().test_id("nb-in-pan").w(px(100.0)).h(px(40.0)),
                    || false,
                    move |_| pan_nb_hits.update(|n| *n += 1),
                ));
            let pan_nat = view()
                .w(px(120.0))
                .h(px(40.0))
                .pan_activation(PanActivation::default().active_offset_x(px(4.0)))
                .on_pan_start(move |_: &PanEvent| pan_starts.update(|n| *n += 1))
                .child(
                    view()
                        .test_id("nat-in-pan")
                        .w(px(100.0))
                        .h(px(40.0))
                        .on_press(move || pan_nat_hits.update(|n| *n += 1)),
                );
            let sel_nat_hits = signal(0_i32);
            let sel_nat = view().selectable(true).w(px(260.0)).h(px(40.0)).child(
                view()
                    .w(px(240.0))
                    .h(px(32.0))
                    .on_press(move || sel_nat_hits.update(|n| *n += 1))
                    .child(text("Selectable native row text")),
            );
            let sel_nb = view().selectable(true).w(px(260.0)).h(px(40.0)).child(
                non_button_pointer_activate(
                    view()
                        .test_id("nb-sel")
                        .w(px(240.0))
                        .h(px(32.0))
                        .child(text("Selectable helper row text")),
                    || false,
                    move |_| sel_nb_hits.update(|n| *n += 1),
                ),
            );

            view()
                .w(px(300.0))
                .h(px(420.0))
                .p(px(20.0))
                .gap(px(10.0))
                .child(wrap)
                .child(tiny_nb)
                .child(tiny_nat)
                .child(pan_nb)
                .child(pan_nat)
                .child(sel_nat)
                .child(sel_nb)
                .child(text(move || {
                    format!(
                        "wrap={} long={} tiny_nb={} tiny_nat={} pan_nb={} pan_nat={} pan={} sel=({},{})",
                        wrap_hits.get(),
                        long_hits.get(),
                        tiny_nb_hits.get(),
                        tiny_nat_hits.get(),
                        pan_nb_hits.get(),
                        pan_nat_hits.get(),
                        pan_starts.get(),
                        sel_nat_hits.get(),
                        sel_nb_hits.get(),
                    )
                }))
        }

        let mut cfg = EngineConfig::new(windowed_root::<CancelledPressScene>());
        cfg.environment.os = Os::Linux;
        cfg.environment.idiom = Idiom::Desktop;
        let mut app = Headless::start(cfg).map_err(|e| e.to_string())?;
        app.wait_for("wrap=0 long=0 tiny_nb=0 tiny_nat=0 pan_nb=0 pan_nat=0 pan=0 sel=(0,0)")?;

        // 1) Release outside bounds + 8px PRESS_RETENTION while within 10px slop
        app.drag(
            "id:tiny-nb",
            Point::new(px(9.5), px(0.0)),
            nsh_testing::DragOptions::default(),
        )?;
        app.drag(
            "id:tiny-nat",
            Point::new(px(9.5), px(0.0)),
            nsh_testing::DragOptions::default(),
        )?;

        // 2) Long-press on inner child then lift
        let mut hold_opts = nsh_testing::DragOptions::default();
        hold_opts.hold = Some(std::time::Duration::from_millis(600));
        app.drag("id:nb-long", Point::new(px(0.0), px(0.0)), hold_opts)?;

        // 3) Pan takeover cancelling press (multi-frame drag starts pan and cancels press before TouchPhase::End)
        app.drag(
            "id:nb-in-pan",
            Point::new(px(12.0), px(0.0)),
            nsh_testing::DragOptions::default(),
        )?;
        app.drag(
            "id:nat-in-pan",
            Point::new(px(12.0), px(0.0)),
            nsh_testing::DragOptions::default(),
        )?;

        // 4) Text selection drag inside selectable non-button wrapper
        app.drag(
            "Selectable native row text",
            Point::new(px(40.0), px(0.0)),
            nsh_testing::DragOptions::default(),
        )?;
        app.drag(
            "Selectable helper row text",
            Point::new(px(40.0), px(0.0)),
            nsh_testing::DragOptions::default(),
        )?;

        app.wait_for("wrap=0 long=1 tiny_nb=0 tiny_nat=0 pan_nb=0 pan_nat=0 pan=2 sel=(0,0)")?;
        Ok(())
    }
}
