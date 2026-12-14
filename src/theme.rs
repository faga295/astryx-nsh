//! Astryx Neutral colors. Root theme entries take precedence over the defaults.
use nsh_core::prelude::*;

fn named(name: &str, light: u32, dark: u32) -> AdaptiveColor {
    adaptive(name, AdaptiveColor::rgb(light, dark))
}

pub(crate) fn adaptive(name: &str, fallback: AdaptiveColor) -> AdaptiveColor {
    nsh_core::element::tokens().color(name).unwrap_or(fallback)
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
/// `color` from their actual visual DOM surface (including across NSH 0.9.0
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
    provide_foreground_override(computed(surface));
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

/// Inverted pill/tooltip background that always contrasts with `surface()`,
/// independent of any ancestor `ForegroundOverride` or `MediaTheme`.
pub(crate) fn inverse_surface() -> AdaptiveColor {
    named("astryx-text", 0x000000, 0xffffff)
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

/// Page-ambient border color on a floating portal `surface()`, ignoring any
/// ancestor `MediaThemeScope`.
pub(crate) fn portal_border() -> AdaptiveColor {
    named("astryx-border", 0xd4d4d4, 0x525252)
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
    let base = nsh_core::element::tokens()
        .color("astryx-overlay-pressed")
        .unwrap_or_else(|| {
            AdaptiveColor::new(rgb(0).opacity(0.1), rgb(0xffffff).opacity(26. / 255.))
        });
    match media_side() {
        Some(ResolvedMediaSide::Dark) => AdaptiveColor::new(base.dark, base.dark),
        Some(ResolvedMediaSide::Light) => AdaptiveColor::new(base.light, base.light),
        None => base,
    }
}
pub(crate) fn button_group_secondary_divider() -> AdaptiveColor {
    use crate::components::media_theme::ResolvedMediaSide;
    let base = AdaptiveColor::new(rgb(0).opacity(0.08), rgb(0xffffff).opacity(26. / 255.));
    match media_side() {
        Some(ResolvedMediaSide::Dark) => AdaptiveColor::new(base.dark, base.dark),
        Some(ResolvedMediaSide::Light) => AdaptiveColor::new(base.light, base.light),
        None => base,
    }
}
pub(crate) fn text_accent() -> AdaptiveColor {
    adaptive("astryx-text-accent", accent())
}
pub(crate) fn text_disabled() -> AdaptiveColor {
    named("astryx-text-disabled", 0x919191, 0x525252)
}
pub fn neutral() -> AdaptiveColor {
    use crate::components::media_theme::ResolvedMediaSide;
    let base = nsh_core::element::tokens()
        .color("astryx-neutral")
        .unwrap_or(AdaptiveColor::new(
            rgb(0).opacity(15. / 255.),
            rgb(0xffffff).opacity(26. / 255.),
        ));
    match media_side() {
        Some(ResolvedMediaSide::Dark) => AdaptiveColor::new(base.dark, base.dark),
        Some(ResolvedMediaSide::Light) => AdaptiveColor::new(base.light, base.light),
        None => base,
    }
}
pub fn danger() -> AdaptiveColor {
    named("astryx-error", 0xc9303a, 0xff705d)
}
pub fn surface() -> AdaptiveColor {
    named("astryx-surface", 0xffffff, 0x262626)
}
pub fn focus() -> AdaptiveColor {
    nsh_core::element::tokens()
        .color("astryx-focus")
        .unwrap_or_else(accent)
}
pub fn border() -> AdaptiveColor {
    use crate::components::media_theme::ResolvedMediaSide;
    let base = named("astryx-border", 0xd4d4d4, 0x525252);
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
    nsh_core::element::tokens()
        .color("astryx-error-muted")
        .unwrap_or_else(|| AdaptiveColor::new(rgb(0xffc4be), nsh_core::color::rgba(0xff98903d)))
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
    nsh_core::element::tokens()
        .color("astryx-info-muted")
        .unwrap_or_else(|| AdaptiveColor::new(rgb(0xb9d7ff), nsh_core::color::rgba(0x88bcff3d)))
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
    nsh_core::element::tokens()
        .color("astryx-success-muted")
        .unwrap_or_else(|| AdaptiveColor::new(rgb(0xbce0bb), nsh_core::color::rgba(0x90ca903d)))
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
    nsh_core::element::tokens()
        .color("astryx-warning-muted")
        .unwrap_or_else(|| AdaptiveColor::new(rgb(0xfae19e), nsh_core::color::rgba(0xe2b6233d)))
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
    let base_overlay = nsh_core::element::tokens()
        .color(key)
        .unwrap_or_else(|| AdaptiveColor::rgb(0, 0xffffff).opacity(opacity));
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
