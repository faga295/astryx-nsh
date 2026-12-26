# Architecture Invariants

Cross-boundary contracts between Rust controls (`src/`), TSX wrappers (`src/**/*.tsx`), and the Native Shell runtime (`nsh-core`, `nsh-platform-web`).

## 1. Slot Host Projection and Key Stability

Source: `src/components/node_content.rs`

- Forwarded `NodeContent` props retain their originating component's `NodeId` via `NodeContent::forward`, `NodeContent::forward_opt`, or `NodeContent::with_host`. Passing the inner child's `host` silently drops projected TSX slots.
- Whenever multiple forwarded slots share one originating `host`, attach a distinct `with_key_prefix` so `render_key` stays unique per placement.
- Dynamic or grouped list option slots use injective semantic keys (for example length-prefixed `(is_trailing, group, item.id, occurrence)`), keeping mounted slot state stable across reorders and duplicate item IDs across groups.

## 2. Transparent Layout Pass-Through

Source: `src/components/node_content.rs`

- Projected script slots render through `ScriptSlot` (`lay_out_through`), allowing parent flex, scroll, and `AspectRatio` height constraints to reach the projected child directly.
- Fix height collapse or sizing mismatches at the slot wrapper or container constraint primitive (`flex_auto()`, `min_h(px(0.))`, `lay_out_through`) rather than adding child-type heuristics in outer containers.

## 3. Icon Foreground Inheritance, Surface Foreground, and Portal Media Reset

Sources: `src/theme.rs`, `src/components/icon.rs`, `src/components/theme.tsx`, `src/components/layer.rs`, `src/components/media_theme.rs`, `src/components/media-scope.tsx`, `src/components/table/context.rs`

- `InheritSurfaceForeground` is exclusively for surfaces that override primary surface text color (`<Code>`, `<Text>`, `<Button>`, `<MediaTheme>`, `<Card>`, `<Section>` read it).
- Containers that set DOM `.text_color(...)` for descendant `<Icon />` elements provide the dedicated `IconForegroundInherited` context (`enable_icon_foreground_inheritance` / `provide_icon_foreground_inheritance` / `restore_icon_foreground_inheritance`).
- Portal and overlay roots reset `IconForegroundInherited` and `MediaThemeScope`, and style floating `theme::surface()` containers with `theme::portal_foreground()` and `theme::portal_border()` so ancestor surface or scrim themes never leak into overlays.
- Because `nsh-core 0.11.1` resolves `NodeContent::Script` render holders to their outer component's `Owner` (`render_holder_owner`), Rust-trigger + portal controls (`DropdownMenu`, `Selector`) reset `MediaThemeScope` at component root and re-apply the captured scope to the trigger via `restore_media_theme_scope`; mixed JS-slot trigger + portal controls (`Overlay`, `Popover`, `HoverCard`, `ContextMenu`) isolate their portal slot in TSX via `src/components/media-scope.tsx` without remounting on reactive mode changes.
- Every built-in SVG icon added to Rust `IconName` (`src/components/icon.rs`) must also be registered in `iconNames` in `src/components/theme.tsx`.

## 4. TSX / Rust Single Ownership and Web Proxy Forwarding

Sources: `src/components/toast.tsx`, `src/components/toast.rs`, `tests/package_surface.rs`

- Keep layout, RTL alignment (`I18nContext` direction with `layout_rtl()` fallback), and overlay anchoring under a single Rust owner. TSX wrappers manage JS-side ergonomics (queues, prop defaults, callbacks) and pass structured state to the native control.
- Forward host props in TSX using JSX spread (`{...props}`) with trailing overrides, and test optional prop presence with `"children" in props`. `nsh-platform-web` wraps component props in a `merge` Proxy where `Object.getOwnPropertyDescriptors(props)` and `Object.prototype.hasOwnProperty.call(props, ...)` drop properties.
- After modifying public exports or prop shapes, run `./scripts/check` and regenerate/typecheck declarations with `bun docs/site/build-api-declarations.mjs` when updating docs site API types.

## 5. Interactive Chrome, Disabled Tab Stops, and Non-Button Pointer Activation

Sources: `src/theme.rs`, `src/components/interaction.rs`, `scripts/parity-check`, `scripts/parity-baseline.json`

- **Neutral radius and motion tokens**: Use `theme::radius_inner` (`6px`), `theme::radius_element` (`10px`), `theme::radius_container` (`12px`), `theme::radius_page` (`28px`), and `theme::DURATION_*` / `theme::EASE_*` / `theme::chevron_rotation` / `theme::layer_enter_style` (all gated by `!reduce_motion()`) instead of ad-hoc radii or transition timings.
- **Interactive cursor and chrome**: Enabled interactive controls (`button`, `tab`, `checkbox`, `switch`, `radio`, `option`, `menuitem`, `link`, `slider`) must expose `cursor: pointer` (`cursor: default` when disabled) and share `interaction::interactive_chrome` / `interaction::interactive_cursor` / `interaction::focus_ring_style` (`2px` outline at `3px` offset).
- **Disabled tab-stop contract (`nsh-core 0.11.1`)**: `.disabled(true)` couples `accessibility.state.disabled` (`aria-disabled="true"` on Web) with `ViewProps::focus_stop() == false` (and `nsh.js` `keysOff()` strips `tabIndex`), removing the control from Tab order even with `.focusable(true)`. In addition, `nsh-core 0.11.1` suppresses `:focus-visible` whenever `state::DISABLED` (including `.project_disabled(true)`) is set. Controls that must remain keyboard-focusable with a visible focus ring (so `disabledMessage` tooltips and `on_focus`/`on_blur` stay reachable) opt into `interaction::apply_disabled_contract` or `interaction::apply_disabled_contract_with_keys` (`DisabledTabStop::Focusable`), which is the single owner of `focusable(true)`, Rust-side `project_data("disabled", ...)` (not emitted to Web DOM), `Prop::KeyCapture` (capturing `Space`/`Enter` when disabled while preserving enabled key capture), and click-bubble absorption via `.on_press(...)`; pair it with `.style_when(disabled, ...)`, `guarded_press` / `guarded_key_down` (pure event filters), and `disabled_accessibility_description` (which emits a standalone `"Disabled"` / `"已禁用"` segment). Controls that intentionally drop out of Tab order with native `aria-disabled="true"` use `DisabledTabStop::SkipTabOrder`.
- **Non-button and non-focusable pointer activation (`.on_press()` side effects on NSH Web)**: On `nsh-platform-web 0.11.1`, attaching `.on_press(...)` sets `el._pressable = true` (making the element `tabIndex="0"` unless `.focusable(false)` is set) and sets `el._button = true` (emitting `role="button"` ONLY when `role` is `AccessibilityRole::None`, even if `.focusable(false)` is set; `.on_long_press(...)` also sets `el._button = true`):
  - For non-focusable items with an explicit non-button ARIA role (such as `[role="option"]` inside combobox listboxes: `CommandPalette`, `MultiSelector`, `Typeahead`), use `interaction::non_focusable_option_press` (`.focusable(false)` + guarded `.on_press(...)`).
  - For non-button containers or labels (such as `FieldLabel`, `ChatComposer` body wrapper, or backdrops), use `interaction::non_button_pointer_activate`, which sets `AccessibilityRole::Group` (a valid WAI-ARIA non-interactive structural role with `is_control() == false`) + `.focusable(false)` + native guarded `.on_press(...)` — keeping NSH's built-in `input::Press` / `nsh.js` recognizer as the single authoritative press owner while preventing both `role="button"` and accidental Tab stops.
