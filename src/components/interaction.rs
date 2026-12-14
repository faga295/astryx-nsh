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
use nsh_core::{element::StyleRefinement, prelude::*};
use std::{cell::Cell, rc::Rc};

/// Standard focus ring width (`--focus-outline-width`: `2px`).
pub(crate) const FOCUS_RING_WIDTH: f32 = 2.0;
/// Standard focus ring offset (`--focus-outline-offset`: `3px`).
pub(crate) const FOCUS_RING_OFFSET: f32 = 3.0;
/// Subtle scale-down factor on press when reduced motion is off.
pub(crate) const PRESS_SCALE_FACTOR: f32 = 0.98;
/// Pointer movement tolerance in logical points matching `nsh.js` press cancellation (`10px`).
pub(crate) const POINTER_DRAG_SLOP: f32 = 10.0;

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
    /// Stay focusable in Tab order (`tabIndex="0"`) so keyboard users can reach
    /// `disabledMessage` tooltips and `on_focus`/`on_blur` still fire. Uses
    /// `project_disabled` + `project_data("disabled", ...)` + `focusable(true)` and
    /// relies on [`guarded_press`] / [`guarded_key_down`] to keep activation inert.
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
        DisabledTabStop::Focusable => view
            .focusable(true)
            .project_disabled(disabled)
            .project_data("disabled", disabled),
        DisabledTabStop::SkipTabOrder => view.disabled(disabled),
    }
}

/// Composes an accessibility description for a focusable-disabled control, ensuring
/// disabled status and any `disabled_message` reason remain announced to assistive
/// technology even when `DisabledTabStop::Focusable` cannot emit `aria-disabled="true"`.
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
        let state_label = if nsh_core::element::locale().language() == "zh" {
            "已禁用"
        } else {
            "Disabled"
        };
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
/// while letting non-activation keys (such as `Escape`, `Tab`, or arrow keys) pass through,
/// mirroring upstream `disabledInteraction.ts`.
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

/// Whether a pointer press-down/press-up pair stayed within the tap drag threshold.
pub(crate) fn within_press_slop(start: Point<Points>, end: Point<Points>) -> bool {
    let dx = end.x.0 - start.x.0;
    let dy = end.y.0 - start.y.0;
    dx.hypot(dy) <= POINTER_DRAG_SLOP
}

/// Whether a release `PressEvent` matches a tap started at `start`.
///
/// Synthetic activations (`element.click()` on Web, or headless `finger_lifted`) report
/// `clicks == 0` with `Point::default()` coordinates; real pointer releases report
/// coordinates checked against [`POINTER_DRAG_SLOP`].
pub(crate) fn is_pointer_tap_release(start: Point<Points>, end: &PressEvent) -> bool {
    if end.clicks == 0 && end.page_position == Point::default() {
        return true;
    }
    within_press_slop(start, end.page_position)
}

/// Attaches non-focusable pointer activation to a non-button container or label whose
/// `AccessibilityRole` is `None` (for example `FieldLabel`, `ChatComposer` body wrapper,
/// or a backdrop surface).
///
/// Why this avoids `.on_press(...)`:
/// On NSH Web (`nsh.js`), registering `onPress` or `onLongPress` sets `el._button = true`,
/// which causes `updateAria` to emit `role="button"` whenever `role` is `None`, even if
/// `.focusable(false)` is set. Listening only to `on_press_down` + `on_press_up` (plus
/// `on_touch` to disarm drags past `10px` or cancelled gestures) still participates in
/// NSH's `has_tap` / `pickPress` hit routing (so nested buttons win taps and mouse,
/// touch, and script clicks all work) while keeping both `el._pressable` and `el._button`
/// false: no `role="button"` and no Tab stop.
pub(crate) fn non_button_pointer_activate(
    view: View,
    disabled: impl Fn() -> bool + Copy + 'static,
    on_activate: impl Fn(&PressEvent) + 'static,
) -> View {
    let armed: Rc<Cell<Option<Point<Points>>>> = Rc::new(Cell::new(None));
    let armed_down = armed.clone();
    let armed_touch = armed.clone();
    view.focusable(false)
        .on_press_down(move |press: &PressEvent| {
            if disabled() {
                armed_down.set(None);
            } else {
                armed_down.set(Some(press.page_position));
            }
        })
        .on_touch(move |touch: &nsh_core::TouchEvent| {
            let Some(start) = armed_touch.get() else {
                return;
            };
            match touch.phase {
                nsh_core::TouchPhase::Cancel => armed_touch.set(None),
                nsh_core::TouchPhase::Move => {
                    if let Some(point) = touch.points.first()
                        && !within_press_slop(start, point.page)
                    {
                        armed_touch.set(None);
                    }
                }
                _ => {}
            }
        })
        .on_press_up(move |press: &PressEvent| {
            let Some(start) = armed.take() else {
                return;
            };
            if !disabled() && is_pointer_tap_release(start, press) {
                on_activate(press);
            }
        })
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;
    use nsh_core::platform::{Idiom, Os};
    use nsh_engine::EngineConfig;
    use nsh_testing::{Headless, windowed_root};

    #[test]
    fn activation_key_and_drag_slop_boundaries() {
        assert!(is_activation_key("Enter"));
        assert!(is_activation_key(" "));
        assert!(!is_activation_key("Escape"));
        assert!(!is_activation_key("Tab"));
        assert!(!is_activation_key("ArrowDown"));

        let origin = Point::new(px(100.0), px(100.0));
        assert!(within_press_slop(origin, Point::new(px(106.0), px(108.0))));
        assert!(!within_press_slop(origin, Point::new(px(110.1), px(100.0))));
        assert!(!within_press_slop(origin, Point::new(px(108.0), px(108.0))));
    }

    #[test]
    fn disabled_description_composes_reason_without_duplicating_state() {
        assert_eq!(disabled_accessibility_description(false, None, None), None);
        assert_eq!(
            disabled_accessibility_description(false, Some("Ignored".into()), Some("Hint".into())),
            Some("Hint".into())
        );

        #[component]
        fn DescScene() -> impl IntoElement {
            let plain = disabled_accessibility_description(true, None, None).unwrap_or_default();
            let with_reason = disabled_accessibility_description(
                true,
                Some("Managed by admin".into()),
                Some("Required".into()),
            )
            .unwrap_or_default();
            let already_disabled = disabled_accessibility_description(
                true,
                Some("Disabled while syncing".into()),
                None,
            )
            .unwrap_or_default();
            view()
                .child(text(move || format!("plain={plain}")))
                .child(text(move || format!("reason={with_reason}")))
                .child(text(move || format!("dedup={already_disabled}")))
        }

        let mut config = EngineConfig::new(windowed_root::<DescScene>());
        config.environment.os = Os::Linux;
        config.environment.idiom = Idiom::Desktop;
        let mut app = Headless::start(config).expect("headless start");
        app.wait_for("plain=Disabled").expect("plain disabled");
        app.wait_for("reason=Required. Disabled. Managed by admin")
            .expect("reason composed");
        app.wait_for("dedup=Disabled while syncing")
            .expect("dedup disabled prefix");
    }

    #[test]
    fn focusable_disabled_stays_in_tab_order_and_suppresses_activation() -> Result<(), String> {
        #[component]
        fn FocusableDisabledScene() -> impl IntoElement {
            let focused_name = signal("none");
            let activations = signal(0_i32);
            let other_keys = signal(0_i32);

            let first = apply_disabled_contract(
                view()
                    .role(AccessibilityRole::Button)
                    .label("First")
                    .w(px(120.0))
                    .h(px(32.0))
                    .on_focus(move || focused_name.set("first")),
                || false,
                DisabledTabStop::Focusable,
            );
            let first = guarded_press(first, || false, move |_| activations.update(|n| *n += 1));

            let disabled_focusable = apply_disabled_contract(
                view()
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
                    .disabled_style(|s| s.opacity(0.5))
                    .on_focus(move || focused_name.set("locked")),
                || true,
                DisabledTabStop::Focusable,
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
        app.wait_for("role:button[First]")?;

        // Tab 1 -> First
        app.press_key("tab")?;
        app.wait_for("focus=first act=0 esc=0")?;

        // Tab 2 -> Locked Action (Focusable disabled stays reachable!)
        app.press_key("tab")?;
        app.wait_for("focus=locked act=0 esc=0")?;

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

            let disabled_wrapper = non_button_pointer_activate(
                view()
                    .test_id("disabled-wrapper")
                    .w(px(160.0))
                    .h(px(32.0))
                    .child(text("Locked Wrapper")),
                || true,
                move |_| wrapper_hits.update(|n| *n += 1),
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
}
