//! Astryx Neutral colors. Root theme entries take precedence over the defaults.
use nsh_core::prelude::*;

fn named(name: &str, light: u32, dark: u32) -> AdaptiveColor {
    adaptive(name, AdaptiveColor::rgb(light, dark))
}

pub(crate) fn adaptive(name: &str, fallback: AdaptiveColor) -> AdaptiveColor {
    nsh_core::element::tokens().color(name).unwrap_or(fallback)
}

pub fn accent() -> AdaptiveColor {
    named("astryx-accent", 0x1b1b1b, 0xf1f1f1)
}
pub fn on_accent() -> AdaptiveColor {
    named("astryx-on-accent", 0xffffff, 0x111111)
}
pub fn foreground() -> AdaptiveColor {
    named("astryx-text", 0x000000, 0xffffff)
}
pub(crate) fn secondary_foreground() -> AdaptiveColor {
    named("astryx-text-secondary", 0x474747, 0x9e9e9e)
}
pub(crate) fn text_accent() -> AdaptiveColor {
    adaptive("astryx-text-accent", accent())
}
pub(crate) fn text_disabled() -> AdaptiveColor {
    named("astryx-text-disabled", 0x919191, 0x525252)
}
pub fn neutral() -> AdaptiveColor {
    nsh_core::element::tokens()
        .color("astryx-neutral")
        .unwrap_or(AdaptiveColor::new(
            rgb(0).opacity(15. / 255.),
            rgb(0xffffff).opacity(26. / 255.),
        ))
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
    named("astryx-border", 0xd4d4d4, 0x525252)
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

    let overlay = nsh_core::element::tokens()
        .color(key)
        .unwrap_or_else(|| AdaptiveColor::rgb(0, 0xffffff).opacity(opacity));
    AdaptiveColor::new(
        over(fill.light.into(), overlay.light.into()),
        over(fill.dark.into(), overlay.dark.into()),
    )
}
