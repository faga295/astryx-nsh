//! Astryx Neutral colors. Root theme entries take precedence over the defaults.
use crate::components::theme_provider::ThemeTokenOverrides;
use nsh_core::prelude::*;
use std::sync::Arc;

/// Scoped theme context provided by the `Theme` provider. Nested providers
/// merge token overrides over their parent, while a forced color mode applies
/// until an inner `mode="system"` scope restores the ambient scheme.
#[derive(Clone, Copy)]
pub(crate) struct ThemeScope {
    pub forced_dark: Memo<Option<bool>>,
    pub tokens: Memo<Arc<ThemeTokenOverrides>>,
}

fn token_color(name: &str) -> Option<AdaptiveColor> {
    if let Some(scope) = use_context::<ThemeScope>()
        && let Some(color) = scope.tokens.get().get_color(name)
    {
        return Some(color);
    }
    nsh_core::element::tokens().color(name)
}

fn apply_forced_scheme(color: AdaptiveColor) -> AdaptiveColor {
    if media_side().is_some() {
        return color;
    }
    if let Some(scope) = use_context::<ThemeScope>()
        && let Some(dark) = scope.forced_dark.get()
    {
        let chosen = if dark { color.dark } else { color.light };
        return AdaptiveColor::new(chosen, chosen);
    }
    color
}

fn color_or(name: &str, fallback: AdaptiveColor) -> AdaptiveColor {
    apply_forced_scheme(token_color(name).unwrap_or(fallback))
}

fn named(name: &str, light: u32, dark: u32) -> AdaptiveColor {
    adaptive(name, AdaptiveColor::rgb(light, dark))
}

pub(crate) fn adaptive(name: &str, fallback: AdaptiveColor) -> AdaptiveColor {
    apply_forced_scheme(token_color(name).unwrap_or(fallback))
}

/// Whether the effective appearance is dark, honoring a scoped `Theme` mode.
pub fn is_dark() -> bool {
    use crate::components::media_theme::ResolvedMediaSide;
    match media_side() {
        Some(ResolvedMediaSide::Dark) => true,
        Some(ResolvedMediaSide::Light) => false,
        None => {
            if let Some(scope) = use_context::<ThemeScope>()
                && let Some(dark) = scope.forced_dark.get()
            {
                return dark;
            }
            nsh_core::element::dark()
        }
    }
}

fn media_side() -> Option<crate::components::media_theme::ResolvedMediaSide> {
    crate::components::media_theme::current_media_side()
}

pub fn accent() -> AdaptiveColor {
    use crate::components::media_theme::ResolvedMediaSide;
    match media_side() {
        Some(ResolvedMediaSide::Dark) => AdaptiveColor::rgb(0xffffff, 0xffffff),
        Some(ResolvedMediaSide::Light) => AdaptiveColor::rgb(0x111111, 0x111111),
        None => named("astryx-accent", 0x1b1b1b, 0xf1f1f1),
    }
}
/// Neutral translucent accent fill (`--color-accent-muted`: `#0000000e` light / `#ffffff0c` dark).
pub(crate) fn accent_muted() -> AdaptiveColor {
    use crate::components::media_theme::ResolvedMediaSide;
    let base = color_or(
        "astryx-accent-muted",
        AdaptiveColor::new(
            rgb(0).opacity(14. / 255.),
            rgb(0xffffff).opacity(12. / 255.),
        ),
    );
    match media_side() {
        Some(ResolvedMediaSide::Dark) => AdaptiveColor::new(base.dark, base.dark),
        Some(ResolvedMediaSide::Light) => AdaptiveColor::new(base.light, base.light),
        None => base,
    }
}
pub fn on_accent() -> AdaptiveColor {
    use crate::components::media_theme::ResolvedMediaSide;
    match media_side() {
        Some(ResolvedMediaSide::Dark) => AdaptiveColor::rgb(0x111111, 0x111111),
        Some(ResolvedMediaSide::Light) => AdaptiveColor::rgb(0xffffff, 0xffffff),
        None => named("astryx-on-accent", 0xffffff, 0x111111),
    }
}
#[derive(Clone, Copy)]
pub(crate) struct ForegroundOverride(pub Option<Memo<Option<AdaptiveColor>>>);

/// Marker context indicating that surfaces in this subtree explicitly set DOM
/// `.text_color(...)`, so primary text and ghost/secondary controls inherit CSS
/// `color` from their actual visual DOM surface (including across NSH 0.11.1
/// JS render holders whose reactive `Owner` stays on the outer component host).
#[derive(Clone, Copy)]
struct InheritSurfaceForeground;

pub(crate) fn enable_surface_foreground_inheritance() {
    provide_context(InheritSurfaceForeground);
}

pub(crate) fn inherits_surface_foreground() -> bool {
    use_context::<InheritSurfaceForeground>().is_some()
}

/// Marker context read by `Icon` (and reactive inline trigger wrappers)
/// indicating that an enclosing Astryx container explicitly sets DOM
/// `.text_color(...)`, so an uncolored `<Icon />` should omit its dark-mode
/// fallback `.text_color(theme::foreground())` and inherit DOM `color`.
/// Unlike `InheritSurfaceForeground`, this marker never alters `<Code>`,
/// `<Text>`, `<Button>`, `<MediaTheme>`, `<Card>`, or `<Section>`.
#[derive(Clone, Copy)]
struct IconForegroundInherited(Option<Memo<bool>>);

pub(crate) fn enable_icon_foreground_inheritance() {
    provide_context(IconForegroundInherited(Some(computed(|| true))));
}

pub(crate) fn provide_icon_foreground_inheritance(enabled: Memo<bool>) {
    provide_context(IconForegroundInherited(Some(enabled)));
}

pub(crate) fn restore_icon_foreground_inheritance(outer: Option<Memo<bool>>) {
    provide_context(IconForegroundInherited(outer));
}

pub(crate) fn icon_foreground_inheritance() -> Option<Memo<bool>> {
    use_context::<IconForegroundInherited>().and_then(|flag| flag.0)
}

pub(crate) fn reset_foreground_override() {
    provide_context(ForegroundOverride(None));
}

pub(crate) fn provide_foreground_override(fg: Memo<AdaptiveColor>) {
    enable_surface_foreground_inheritance();
    let wrapped = computed(move || Some(fg.get()));
    provide_context(ForegroundOverride(Some(wrapped)));
}

/// If an ancestor inverted surface provided a `ForegroundOverride`, re-provide
/// a reactive override that preserves it only while `is_transparent()` is true
/// and yields `None` whenever the surface is opaque so descendants fall back to
/// their own `ambient_foreground()` (preserving any nested `MediaTheme`).
pub(crate) fn bind_surface_foreground_boundary(is_transparent: impl Fn() -> bool + Copy + 'static) {
    if let Some(outer_fg) = use_context::<ForegroundOverride>().and_then(|ov| ov.0) {
        let surface_fg = computed(move || {
            if is_transparent() {
                outer_fg.try_get().flatten()
            } else {
                None
            }
        });
        provide_context(ForegroundOverride(Some(surface_fg)));
    }
}

#[derive(Clone, Debug, PartialEq, Props)]
pub(crate) struct InverseSurfaceForegroundProps {
    pub content: Prop<Option<crate::NodeContent>>,
}

/// Evaluates `content` inside a fresh `Owner` providing `surface()` as
/// `ForegroundOverride`, so both Rust-built subtrees and JS-projected slots on
/// an inverse surface (such as Tooltip or InfoTip) render with high contrast.
#[component]
pub(crate) fn InverseSurfaceForeground(
    props: InverseSurfaceForegroundProps,
) -> impl IntoElement {
    provide_foreground_override(computed(on_inverse_surface));
    match props.content.get_untracked() {
        Some(crate::NodeContent::Native(render)) => render(),
        _ => view().into_element(),
    }
}

pub(crate) fn inverse_surface_scope<E: IntoElement>(
    render: impl Fn() -> E + 'static,
) -> AnyElement {
    inverse_surface_foreground()
        .content(Some(crate::NodeContent::new(render)))
        .into_element()
}

/// Inverted pill/tooltip/toast background (`--color-background-inverted`:
/// `#1b1b1b` light / `#ffffff` dark), independent of ancestor `ForegroundOverride`
/// or `MediaTheme`.
pub(crate) fn inverse_surface() -> AdaptiveColor {
    named("astryx-background-inverted", 0x1b1b1b, 0xffffff)
}

/// Foreground color on `inverse_surface()` (`--color-on-dark` `#ffffff` in light mode,
/// `--color-on-light` `#111111` in dark mode).
pub(crate) fn on_inverse_surface() -> AdaptiveColor {
    named("astryx-on-inverted", 0xffffff, 0x111111)
}

/// Ambient foreground color on a standard `surface()`, respecting `MediaTheme`
/// while ignoring any ancestor `ForegroundOverride` from an inverted surface.
pub(crate) fn ambient_foreground() -> AdaptiveColor {
    use crate::components::media_theme::ResolvedMediaSide;
    match media_side() {
        Some(ResolvedMediaSide::Dark) => AdaptiveColor::rgb(0xffffff, 0xffffff),
        Some(ResolvedMediaSide::Light) => AdaptiveColor::rgb(0x111111, 0x111111),
        None => named("astryx-text", 0x000000, 0xffffff),
    }
}

/// Page-ambient foreground color on a floating portal `surface()`, ignoring both
/// ancestor `ForegroundOverride` and `MediaThemeScope`.
pub(crate) fn portal_foreground() -> AdaptiveColor {
    named("astryx-text", 0x000000, 0xffffff)
}

/// Page-ambient translucent border color (`--color-border`: `#00000014` light / `#ffffff1a` dark)
/// on a floating portal, ignoring any ancestor `MediaThemeScope`.
pub(crate) fn portal_border() -> AdaptiveColor {
    color_or(
        "astryx-border",
        AdaptiveColor::new(
            rgb(0).opacity(20. / 255.),
            rgb(0xffffff).opacity(26. / 255.),
        ),
    )
}

pub fn foreground() -> AdaptiveColor {
    if let Some(ForegroundOverride(Some(override_color))) = use_context::<ForegroundOverride>()
        && let Some(Some(color)) = override_color.try_get()
    {
        return color;
    }
    ambient_foreground()
}
pub(crate) fn secondary_foreground() -> AdaptiveColor {
    use crate::components::media_theme::ResolvedMediaSide;
    let base = named("astryx-text-secondary", 0x474747, 0x9e9e9e);
    match media_side() {
        Some(ResolvedMediaSide::Dark) => AdaptiveColor::new(base.dark, base.dark),
        Some(ResolvedMediaSide::Light) => AdaptiveColor::new(base.light, base.light),
        None => base,
    }
}
/// Neutral dark stop-80 (`#c6c6c6`) secondary text override for selected rows,
/// segmented controls, dropzones, and numbered citations (`neutralTheme.ts:371-393,460-463`).
pub(crate) fn secondary_foreground_elevated() -> AdaptiveColor {
    use crate::components::media_theme::ResolvedMediaSide;
    let base = named("astryx-text-secondary-elevated", 0x474747, 0xc6c6c6);
    match media_side() {
        Some(ResolvedMediaSide::Dark) => AdaptiveColor::new(base.dark, base.dark),
        Some(ResolvedMediaSide::Light) => AdaptiveColor::new(base.light, base.light),
        None => base,
    }
}
/// Neutral dark stop-75 (`#b9b9b9`) secondary text override for colored Card
/// variants (`neutralTheme.ts:504-535`).
pub(crate) fn secondary_foreground_tinted() -> AdaptiveColor {
    use crate::components::media_theme::ResolvedMediaSide;
    let base = named("astryx-text-secondary-tinted", 0x474747, 0xb9b9b9);
    match media_side() {
        Some(ResolvedMediaSide::Dark) => AdaptiveColor::new(base.dark, base.dark),
        Some(ResolvedMediaSide::Light) => AdaptiveColor::new(base.light, base.light),
        None => base,
    }
}
pub(crate) fn icon_secondary() -> AdaptiveColor {
    use crate::components::media_theme::ResolvedMediaSide;
    let base = named("astryx-icon-secondary", 0x6a6a6a, 0x9e9e9e);
    match media_side() {
        Some(ResolvedMediaSide::Dark) => AdaptiveColor::new(base.dark, base.dark),
        Some(ResolvedMediaSide::Light) => AdaptiveColor::new(base.light, base.light),
        None => base,
    }
}
pub(crate) fn toggle_pressed() -> AdaptiveColor {
    use crate::components::media_theme::ResolvedMediaSide;
    let base = token_color("astryx-overlay-pressed").unwrap_or_else(|| {
        AdaptiveColor::new(rgb(0).opacity(26. / 255.), rgb(0xffffff).opacity(26. / 255.))
    });
    match media_side() {
        Some(ResolvedMediaSide::Dark) => AdaptiveColor::new(base.dark, base.dark),
        Some(ResolvedMediaSide::Light) => AdaptiveColor::new(base.light, base.light),
        None => apply_forced_scheme(base),
    }
}
pub(crate) fn button_group_secondary_divider() -> AdaptiveColor {
    border()
}
pub(crate) fn text_accent() -> AdaptiveColor {
    adaptive("astryx-text-accent", accent())
}
pub(crate) fn text_disabled() -> AdaptiveColor {
    named("astryx-text-disabled", 0x919191, 0x525252)
}
pub fn neutral() -> AdaptiveColor {
    use crate::components::media_theme::ResolvedMediaSide;
    let base = token_color("astryx-neutral").unwrap_or(AdaptiveColor::new(
        rgb(0).opacity(15. / 255.),
        rgb(0xffffff).opacity(26. / 255.),
    ));
    match media_side() {
        Some(ResolvedMediaSide::Dark) => AdaptiveColor::new(base.dark, base.dark),
        Some(ResolvedMediaSide::Light) => AdaptiveColor::new(base.light, base.light),
        None => apply_forced_scheme(base),
    }
}
pub fn danger() -> AdaptiveColor {
    named("astryx-error", 0xc9303a, 0xff705d)
}
pub fn surface() -> AdaptiveColor {
    named("astryx-surface", 0xffffff, 0x262626)
}
/// Popover & floating menu background (`--color-background-popover`: `#ffffff` light / `#1b1b1b` dark).
pub(crate) fn background_popover() -> AdaptiveColor {
    named("astryx-background-popover", 0xffffff, 0x1b1b1b)
}
/// Muted surface background (`--color-background-muted`: `#f1f1f1` light / `#1b1b1b` dark).
pub(crate) fn background_muted() -> AdaptiveColor {
    named("astryx-background-muted", 0xf1f1f1, 0x1b1b1b)
}
/// Modal/drawer/sheet scrim color (`--color-overlay`: `#00000080` light / `#000000cc` dark).
pub(crate) fn overlay_scrim() -> AdaptiveColor {
    color_or(
        "astryx-overlay",
        AdaptiveColor::new(rgb(0).opacity(128. / 255.), rgb(0).opacity(204. / 255.)),
    )
}
pub fn focus() -> AdaptiveColor {
    token_color("astryx-focus")
        .map(apply_forced_scheme)
        .unwrap_or_else(accent)
}
/// Neutral translucent divider/surface border (`--color-border`: `#00000014` light / `#ffffff1a` dark).
pub fn border() -> AdaptiveColor {
    use crate::components::media_theme::ResolvedMediaSide;
    let base = color_or(
        "astryx-border",
        AdaptiveColor::new(
            rgb(0).opacity(20. / 255.),
            rgb(0xffffff).opacity(26. / 255.),
        ),
    );
    match media_side() {
        Some(ResolvedMediaSide::Dark) => AdaptiveColor::new(base.dark, base.dark),
        Some(ResolvedMediaSide::Light) => AdaptiveColor::new(base.light, base.light),
        None => base,
    }
}
/// Neutral emphasized opaque border (`--color-border-emphasized`: `#d4d4d4` light / `#525252` dark).
pub(crate) fn border_emphasized() -> AdaptiveColor {
    use crate::components::media_theme::ResolvedMediaSide;
    let base = named("astryx-border-emphasized", 0xd4d4d4, 0x525252);
    match media_side() {
        Some(ResolvedMediaSide::Dark) => AdaptiveColor::new(base.dark, base.dark),
        Some(ResolvedMediaSide::Light) => AdaptiveColor::new(base.light, base.light),
        None => base,
    }
}
/// Neutral control border for unchecked checkboxes/radios and field shells
/// (`--color-border-control`: `#d4d4d4` light / `#525252` dark).
/// When `astryx-border` (`--color-border`) is overridden without an explicit
/// `astryx-border-control` override, inherits that `astryx-border` value.
pub(crate) fn border_control() -> AdaptiveColor {
    use crate::components::media_theme::ResolvedMediaSide;
    let base = apply_forced_scheme(
        token_color("astryx-border-control")
            .or_else(|| token_color("astryx-border"))
            .unwrap_or_else(|| AdaptiveColor::rgb(0xd4d4d4, 0x525252)),
    );
    match media_side() {
        Some(ResolvedMediaSide::Dark) => AdaptiveColor::new(base.dark, base.dark),
        Some(ResolvedMediaSide::Light) => AdaptiveColor::new(base.light, base.light),
        None => base,
    }
}
/// Neutral slider rail / track color (`--color-track`: `#c6c6c6` light / `#5e5e5e` dark).
pub(crate) fn track() -> AdaptiveColor {
    use crate::components::media_theme::ResolvedMediaSide;
    let base = named("astryx-track", 0xc6c6c6, 0x5e5e5e);
    match media_side() {
        Some(ResolvedMediaSide::Dark) => AdaptiveColor::new(base.dark, base.dark),
        Some(ResolvedMediaSide::Light) => AdaptiveColor::new(base.light, base.light),
        None => base,
    }
}

pub fn on_danger() -> AdaptiveColor {
    named("astryx-on-error", 0xffffff, 0x111111)
}

pub(crate) fn danger_muted() -> AdaptiveColor {
    color_or(
        "astryx-error-muted",
        AdaptiveColor::new(rgb(0xffc4be), nsh_core::color::rgba(0xff98903d)),
    )
}

pub(crate) fn on_danger_muted() -> AdaptiveColor {
    named("astryx-on-error-muted", 0x76000c, 0xffaea7)
}

pub fn info() -> AdaptiveColor {
    named("astryx-info", 0x0074e2, 0x6d9cfe)
}

pub fn on_info() -> AdaptiveColor {
    adaptive("astryx-on-info", on_accent())
}

pub(crate) fn info_muted() -> AdaptiveColor {
    color_or(
        "astryx-info-muted",
        AdaptiveColor::new(rgb(0xb9d7ff), nsh_core::color::rgba(0x88bcff3d)),
    )
}

pub(crate) fn on_info_muted() -> AdaptiveColor {
    named("astryx-on-info-muted", 0x003978, 0xa1caff)
}

pub fn success() -> AdaptiveColor {
    named("astryx-success", 0x198100, 0x64af4c)
}

pub fn on_success() -> AdaptiveColor {
    adaptive("astryx-on-success", on_accent())
}

pub(crate) fn success_muted() -> AdaptiveColor {
    color_or(
        "astryx-success-muted",
        AdaptiveColor::new(rgb(0xbce0bb), nsh_core::color::rgba(0x90ca903d)),
    )
}

pub(crate) fn on_success_muted() -> AdaptiveColor {
    named("astryx-on-success-muted", 0x00490b, 0x90ca90)
}

pub fn warning() -> AdaptiveColor {
    named("astryx-warning", 0xffce2f, 0xffce2f)
}

pub fn on_warning() -> AdaptiveColor {
    named("astryx-on-warning", 0x111111, 0x111111)
}

pub(crate) fn warning_muted() -> AdaptiveColor {
    color_or(
        "astryx-warning-muted",
        AdaptiveColor::new(rgb(0xfae19e), nsh_core::color::rgba(0xe2b6233d)),
    )
}

pub(crate) fn on_warning_muted() -> AdaptiveColor {
    named("astryx-on-warning-muted", 0x4b3900, 0xeec448)
}

pub(crate) fn input_status_colors(
    status: crate::InputStatusType,
) -> (AdaptiveColor, AdaptiveColor) {
    match status {
        crate::InputStatusType::Error => (danger_muted(), on_danger_muted()),
        crate::InputStatusType::Warning => (warning_muted(), on_warning_muted()),
        crate::InputStatusType::Success => (success_muted(), on_success_muted()),
    }
}

pub(crate) fn button_hover(fill: AdaptiveColor) -> AdaptiveColor {
    button_overlay(fill, "astryx-overlay-hover", 13.0 / 255.0)
}

pub(crate) fn button_pressed(fill: AdaptiveColor) -> AdaptiveColor {
    button_overlay(fill, "astryx-overlay-pressed", 26.0 / 255.0)
}

pub(crate) fn button_overlay(fill: AdaptiveColor, key: &str, opacity: f32) -> AdaptiveColor {
    use nsh_core::color::Rgba;

    fn over(fill: Rgba, overlay: Rgba) -> Rgba {
        let visible_fill = fill.a * (1.0 - overlay.a);
        let alpha = overlay.a + visible_fill;
        if alpha == 0.0 {
            return fill;
        }
        Rgba {
            r: (overlay.r * overlay.a + fill.r * visible_fill) / alpha,
            g: (overlay.g * overlay.a + fill.g * visible_fill) / alpha,
            b: (overlay.b * overlay.a + fill.b * visible_fill) / alpha,
            a: alpha,
        }
    }

    fn is_light_foreground(color: Rgba) -> bool {
        0.2126 * color.r + 0.7152 * color.g + 0.0722 * color.b > 0.5
    }

    use crate::components::media_theme::ResolvedMediaSide;
    let base_overlay = token_color(key)
        .map(apply_forced_scheme)
        .unwrap_or_else(|| apply_forced_scheme(AdaptiveColor::rgb(0, 0xffffff).opacity(opacity)));
    let overlay = if let Some(fg) = use_context::<ForegroundOverride>()
        .and_then(|ov| ov.0)
        .and_then(|ov| ov.try_get())
        .flatten()
    {
        AdaptiveColor::new(
            if is_light_foreground(fg.light.into()) {
                base_overlay.dark
            } else {
                base_overlay.light
            },
            if is_light_foreground(fg.dark.into()) {
                base_overlay.dark
            } else {
                base_overlay.light
            },
        )
    } else {
        match media_side() {
            Some(ResolvedMediaSide::Dark) => {
                AdaptiveColor::new(base_overlay.dark, base_overlay.dark)
            }
            Some(ResolvedMediaSide::Light) => {
                AdaptiveColor::new(base_overlay.light, base_overlay.light)
            }
            None => base_overlay,
        }
    };
    AdaptiveColor::new(
        over(fill.light.into(), overlay.light.into()),
        over(fill.dark.into(), overlay.dark.into()),
    )
}

// =============================================================================
// Neutral Radius Tokens (upstream packages/themes/neutral/src/neutralTheme.ts)
// =============================================================================

/// Sharp corner radius (`--radius-none`: `0px`).
pub const RADIUS_NONE: f32 = 0.0;
/// Inner control/item corner radius (`--radius-inner`: `0.375rem` = `6px`).
pub const RADIUS_INNER: f32 = 6.0;
/// Standard interactive element corner radius (`--radius-element`: `0.625rem` = `10px`).
pub const RADIUS_ELEMENT: f32 = 10.0;
/// Card and floating container corner radius (`--radius-container`: `0.75rem` = `12px`).
pub const RADIUS_CONTAINER: f32 = 12.0;
/// Page and sheet corner radius (`--radius-page`: `1.75rem` = `28px`).
pub const RADIUS_PAGE: f32 = 28.0;
/// Chat surface corner radius (`--radius-chat`: `28px`).
pub const RADIUS_CHAT: f32 = 28.0;
/// Chart legend and tooltip data key corner radius (`--radius-data-key`: `2px`, fixed).
pub const RADIUS_DATA_KEY: f32 = 2.0;
/// Pill / circular corner radius (`--radius-full`: `9999px`).
pub const RADIUS_FULL: f32 = 9999.0;

fn radius_token(name: &str, fallback: f32) -> Points {
    let scoped = use_context::<ThemeScope>().and_then(|scope| scope.tokens.get().get_number(name));
    px(scoped
        .or_else(|| nsh_core::element::tokens().number(name))
        .unwrap_or(fallback))
}

pub fn radius_none() -> Points {
    radius_token("astryx-radius-none", RADIUS_NONE)
}

pub fn radius_inner() -> Points {
    radius_token("astryx-radius-inner", RADIUS_INNER)
}

pub fn radius_element() -> Points {
    radius_token("astryx-radius-element", RADIUS_ELEMENT)
}

pub fn radius_container() -> Points {
    radius_token("astryx-radius-container", RADIUS_CONTAINER)
}

pub fn radius_page() -> Points {
    radius_token("astryx-radius-page", RADIUS_PAGE)
}

pub fn radius_chat() -> Points {
    radius_token("astryx-radius-chat", RADIUS_CHAT)
}

pub fn radius_data_key() -> Points {
    radius_token("astryx-radius-data-key", RADIUS_DATA_KEY)
}

pub fn radius_full() -> Points {
    radius_token("astryx-radius-full", RADIUS_FULL)
}

// =============================================================================
// Neutral Motion Tokens & Transition Helpers
// =============================================================================
// Values match upstream Neutral theme (`motion: { fast: 125, medium: 300,
// slow: 700, ratio: 0.75 }`), `tokens.stylex.ts`, and `layerAnimations.stylex.ts`.

/// Micro-interaction minimum duration (`--duration-fast-min`: `95ms`).
pub const DURATION_FAST_MIN: f32 = 95.0;
/// Micro-interaction standard duration (`--duration-fast`: `125ms`).
pub const DURATION_FAST: f32 = 125.0;
/// Micro-interaction maximum / popover entrance duration (`--duration-fast-max`: `165ms`).
pub const DURATION_FAST_MAX: f32 = 165.0;
/// Panel / disclosure minimum duration (`--duration-medium-min`: `225ms`).
pub const DURATION_MEDIUM_MIN: f32 = 225.0;
/// Panel / dialog standard duration (`--duration-medium`: `300ms`).
pub const DURATION_MEDIUM: f32 = 300.0;
/// Panel / dialog maximum duration (`--duration-medium-max`: `400ms`).
pub const DURATION_MEDIUM_MAX: f32 = 400.0;
/// Continuous / slow motion minimum duration (`--duration-slow-min`: `525ms`).
pub const DURATION_SLOW_MIN: f32 = 525.0;
/// Continuous / slow motion standard duration (`--duration-slow`: `700ms`).
pub const DURATION_SLOW: f32 = 700.0;
/// Continuous / slow motion maximum duration (`--duration-slow-max`: `935ms`).
pub const DURATION_SLOW_MAX: f32 = 935.0;
/// Standard dismissal duration (`--duration-exit`: `var(--duration-fast)` = `125ms`).
pub const DURATION_EXIT: f32 = DURATION_FAST;
/// Cross-fade duration under reduced motion (`200ms`).
pub const DURATION_REDUCED_FADE: f32 = 200.0;

/// Decelerating standard curve (`--ease-standard`: `cubic-bezier(0.24, 1, 0.4, 1)`).
pub const EASE_STANDARD: [f32; 4] = [0.24, 1.0, 0.4, 1.0];
/// Layer / element entrance curve (`--ease-entrance`).
pub const EASE_ENTRANCE: [f32; 4] = EASE_STANDARD;
/// Layout / indicator move curve (`--ease-move`).
pub const EASE_MOVE: [f32; 4] = EASE_STANDARD;
/// Accelerating dismissal curve (`--ease-exit`: `cubic-bezier(0.3, 0, 0.6, 0.6)`).
pub const EASE_EXIT: [f32; 4] = [0.3, 0.0, 0.6, 0.6];
/// Reduced-motion cross-fade curve (`cubic-bezier(0.42, 0, 0.58, 1)`).
pub const EASE_REDUCED_FADE: [f32; 4] = [0.42, 0.0, 0.58, 1.0];

/// Directional travel distance for layer entrances (`--spacing-2`: `8px`).
pub const LAYER_ENTER_STEP: f32 = 8.0;
/// Starting scale for layer entrances (`layerAnimations.stylex.ts`: `0.95`).
pub const LAYER_ENTER_SCALE: f32 = 0.95;

/// Reusable transition timing and cubic-bezier easing specification.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MotionSpec {
    pub duration_ms: f32,
    pub curve: [f32; 4],
}

impl MotionSpec {
    pub const FAST: Self = Self {
        duration_ms: DURATION_FAST,
        curve: EASE_STANDARD,
    };
    pub const FAST_MAX: Self = Self {
        duration_ms: DURATION_FAST_MAX,
        curve: EASE_ENTRANCE,
    };
    pub const MEDIUM: Self = Self {
        duration_ms: DURATION_MEDIUM,
        curve: EASE_STANDARD,
    };
    pub const EXIT: Self = Self {
        duration_ms: DURATION_EXIT,
        curve: EASE_EXIT,
    };
    pub const REDUCED_FADE: Self = Self {
        duration_ms: DURATION_REDUCED_FADE,
        curve: EASE_REDUCED_FADE,
    };

    pub const fn new(duration_ms: f32, curve: [f32; 4]) -> Self {
        Self { duration_ms, curve }
    }
}

/// Anchored floating layer placement used for directional enter/exit motion.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LayerMotionPlacement {
    Above,
    Below,
    Start,
    End,
}

/// Returns `0.0` when `reduce_motion()` is active; otherwise `duration_ms`.
pub fn motion_duration(duration_ms: f32) -> f32 {
    if reduce_motion() { 0.0 } else { duration_ms }
}

/// Applies a transform transition gated by `!reduce_motion()`.
pub fn transition_transform(
    style: nsh_core::element::StyleRefinement,
    spec: MotionSpec,
) -> nsh_core::element::StyleRefinement {
    if reduce_motion() {
        return style.transition_none();
    }
    let [x1, y1, x2, y2] = spec.curve;
    style
        .transition_transform()
        .duration(spec.duration_ms)
        .ease_bezier(x1, y1, x2, y2)
}

/// Applies a color transition gated by `!reduce_motion()`.
pub fn transition_colors(
    style: nsh_core::element::StyleRefinement,
    spec: MotionSpec,
) -> nsh_core::element::StyleRefinement {
    if reduce_motion() {
        return style.transition_none();
    }
    let [x1, y1, x2, y2] = spec.curve;
    style
        .transition_colors()
        .duration(spec.duration_ms)
        .ease_bezier(x1, y1, x2, y2)
}

/// Applies an opacity transition gated by `!reduce_motion()`.
pub fn transition_opacity(
    style: nsh_core::element::StyleRefinement,
    spec: MotionSpec,
) -> nsh_core::element::StyleRefinement {
    if reduce_motion() {
        return style.transition_none();
    }
    let [x1, y1, x2, y2] = spec.curve;
    style
        .transition_opacity()
        .duration(spec.duration_ms)
        .ease_bezier(x1, y1, x2, y2)
}

/// Applies a composite surface transition (colors, opacity, shadow, transform, filter)
/// gated by `!reduce_motion()`.
pub fn transition_surface(
    style: nsh_core::element::StyleRefinement,
    spec: MotionSpec,
) -> nsh_core::element::StyleRefinement {
    if reduce_motion() {
        return style.transition_none();
    }
    let [x1, y1, x2, y2] = spec.curve;
    style
        .transition()
        .duration(spec.duration_ms)
        .ease_bezier(x1, y1, x2, y2)
}

/// Rotates a disclosure chevron (`0deg` collapsed, `180deg` expanded) with Neutral
/// fast transform motion when `!reduce_motion()`.
pub fn chevron_rotation(
    style: nsh_core::element::StyleRefinement,
    expanded: bool,
) -> nsh_core::element::StyleRefinement {
    transition_transform(style, MotionSpec::FAST).rotate(deg(if expanded { 180.0 } else { 0.0 }))
}

/// Initial `(dx, dy)` offset in pixels for a layer entering from `placement`,
/// mirroring horizontal travel when `rtl` is true (matching `layerAnimations.stylex.ts`).
pub const fn layer_enter_offset(placement: LayerMotionPlacement, rtl: bool) -> (f32, f32) {
    match placement {
        LayerMotionPlacement::Below => (0.0, -LAYER_ENTER_STEP),
        LayerMotionPlacement::Above => (0.0, LAYER_ENTER_STEP),
        LayerMotionPlacement::End => (
            if rtl {
                LAYER_ENTER_STEP
            } else {
                -LAYER_ENTER_STEP
            },
            0.0,
        ),
        LayerMotionPlacement::Start => (
            if rtl {
                -LAYER_ENTER_STEP
            } else {
                LAYER_ENTER_STEP
            },
            0.0,
        ),
    }
}

/// Applies opacity + directional translate + scale enter/exit styling for floating
/// surfaces (popovers, menus, tooltips, dialogs). Drops travel and scale when
/// `reduce_motion()` is active: enters use a 200ms opacity cross-fade on every
/// pointer, while exits are instant on desktop pointers and cross-fade on coarse
/// pointers (matching upstream `layerAnimations.stylex.ts`).
pub fn layer_enter_style(
    style: nsh_core::element::StyleRefinement,
    open: bool,
    placement: LayerMotionPlacement,
    rtl: bool,
) -> nsh_core::element::StyleRefinement {
    if reduce_motion() {
        let base = if !open && is_desktop() {
            style.transition_none()
        } else {
            let [x1, y1, x2, y2] = MotionSpec::REDUCED_FADE.curve;
            style
                .transition_opacity()
                .duration(MotionSpec::REDUCED_FADE.duration_ms)
                .ease_bezier(x1, y1, x2, y2)
        };
        return base
            .opacity(if open { 1.0 } else { 0.0 })
            .translate_x(px(0.0))
            .translate_y(px(0.0))
            .scale(1.0);
    }
    let spec = if open {
        MotionSpec::FAST_MAX
    } else {
        MotionSpec::EXIT
    };
    let (dx, dy) = if open {
        (0.0, 0.0)
    } else {
        layer_enter_offset(placement, rtl)
    };
    transition_surface(style, spec)
        .opacity(if open { 1.0 } else { 0.0 })
        .translate_x(px(dx))
        .translate_y(px(dy))
        .scale(if open { 1.0 } else { LAYER_ENTER_SCALE })
}

/// Applies an opacity-only enter/exit transition gated by `!reduce_motion()`.
pub fn fade_enter_style(
    style: nsh_core::element::StyleRefinement,
    open: bool,
) -> nsh_core::element::StyleRefinement {
    let spec = if open {
        MotionSpec::FAST
    } else {
        MotionSpec::EXIT
    };
    transition_opacity(style, spec).opacity(if open { 1.0 } else { 0.0 })
}

/// Schedules an enter-state transition after the browser has painted the initial
/// un-entered frame.
///
/// On `wasm32` (Web), `after_render` and `after_answer` run inside the same
/// render batch before DOM paint, which coalesces initial and final styles and
/// skips CSS transitions. Awaiting two `next_frame()` ticks guarantees the
/// browser paints the starting frame first. On non-`wasm32` targets (including
/// headless Rust tests without a display link), falls back to `after_answer`.
pub(crate) fn schedule_enter_frame(on_enter: impl FnOnce() + 'static) -> Option<Spawned<()>> {
    #[cfg(target_arch = "wasm32")]
    {
        let owner = Owner::current();
        Some(spawn(async move {
            nsh_core::element::next_frame().await;
            nsh_core::element::next_frame().await;
            if owner.is_live() {
                owner.run(on_enter);
            }
        }))
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        after_answer(on_enter);
        None
    }
}

/// Reactive mount/enter/exit presence state for floating surfaces, drawers,
/// dialogs, sheets, popovers, menus, and tooltips.
///
/// - `rendered` stays `true` while open AND during the exit transition window
///   so CSS exit transitions play before unmount.
/// - `entered` starts `false` on mount and flips to `true` after first browser
///   paint (including under desktop `reduce_motion()` so the 200ms enter
///   cross-fade still plays), guaranteeing CSS enter transitions actually fire in
///   Chromium/WebKit/Gecko.
#[derive(Clone, Copy)]
pub(crate) struct LayerPresence {
    pub rendered: Signal<bool>,
    pub entered: Signal<bool>,
}

impl LayerPresence {
    /// Tracks `is_open` with a real first-paint enter transition and delayed
    /// unmount (`exit_ms`) on Web (`wasm32`). Set `hold_exit_on_native = true`
    /// for components (like `Drawer` / `BottomSheet`) whose native Rust tests
    /// also expect timed unmount.
    pub(crate) fn new(
        is_open: impl Fn() -> bool + Copy + 'static,
        exit_ms: f32,
        hold_exit_on_native: bool,
    ) -> Self {
        let initial_open = untracked(is_open);
        let rendered = signal(initial_open);
        let entered = signal(false);
        let enter_task = stored(None::<Spawned<()>>);
        let exit_timer = stored(None::<Spawned<()>>);

        effect(move || {
            let open = is_open();
            if let Some(t) = enter_task.replace(None) {
                t.cancel();
            }
            if let Some(t) = exit_timer.replace(None) {
                t.cancel();
            }
            if open {
                let was_rendered = rendered.get_untracked();
                rendered.set(true);
                if !was_rendered {
                    entered.set(false);
                }
                enter_task.replace(schedule_enter_frame(move || {
                    if untracked(is_open) {
                        entered.try_set(true);
                    }
                }));
            } else {
                entered.set(false);
                if rendered.get_untracked() {
                    let hold_ms = if reduce_motion() {
                        if is_desktop() {
                            0.0
                        } else {
                            DURATION_REDUCED_FADE
                        }
                    } else {
                        exit_ms
                    };
                    let should_hold = if cfg!(target_arch = "wasm32") {
                        hold_ms > 0.0
                    } else {
                        hold_exit_on_native && hold_ms > 0.0
                    };
                    if !should_hold {
                        rendered.set(false);
                    } else {
                        exit_timer.replace(Some(nsh_core::element::set_timeout(
                            std::time::Duration::from_millis(hold_ms as u64),
                            move || {
                                if !untracked(is_open) {
                                    rendered.try_set(false);
                                }
                            },
                        )));
                    }
                }
            }
        });

        Self { rendered, entered }
    }
}
