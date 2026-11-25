//! Astryx Neutral colors. Root theme entries take precedence over the defaults.
use nsh_core::prelude::*;

fn named(name: &str, light: u32, dark: u32) -> AdaptiveColor {
    nsh_core::element::tokens()
        .color(name)
        .unwrap_or(AdaptiveColor::rgb(light, dark))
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
