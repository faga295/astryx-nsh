use crate::theme;
use nsh_core::{color::Rgba, prelude::*};
use std::collections::BTreeMap;

/// A resolved Astryx syntax theme, as returned by defineSyntaxTheme.
#[derive(Clone, Debug, Default, PartialEq, JsObject)]
pub struct SyntaxThemeDefinition {
    pub name: SharedString,
    pub tokens: BTreeMap<String, String>,
    /// Original strings or light/dark pairs from the upstream theme factory.
    #[prop(rename = "__inputTokens", skip_none)]
    pub input_tokens: Option<nsh_core::JsonValue>,
}
pub(crate) fn color(theme: Option<&SyntaxThemeDefinition>, key: &str) -> AdaptiveColor {
    if let Some(value) = theme.and_then(|theme| theme.tokens.get(key)) {
        if value == "var(--color-syntax-punctuation)" && key != "punctuation" {
            return color(theme, "punctuation");
        }
        if let Some(pair) = value
            .strip_prefix("light-dark(")
            .and_then(|s| s.strip_suffix(')'))
        {
            // RGB functions also contain commas; split between the two top-level colors.
            let mut depth = 0;
            for (index, c) in pair.char_indices() {
                match c {
                    '(' => depth += 1,
                    ')' => depth -= 1,
                    ',' if depth == 0 => {
                        if let (Ok(light), Ok(dark)) = (
                            pair[..index].trim().parse::<Rgba>(),
                            pair[index + 1..].trim().parse::<Rgba>(),
                        ) {
                            return AdaptiveColor::new(light, dark);
                        }
                        break;
                    }
                    _ => {}
                }
            }
        } else if let Ok(color) = value.parse::<Rgba>() {
            return AdaptiveColor::new(color, color);
        }
    }
    // neutralTheme.ts defines a syntax palette separate from semantic text colors.
    theme::adaptive(&format!("astryx-syntax-{key}"), fallback_syntax_color(key))
}

pub(crate) fn fallback_syntax_color(key: &str) -> AdaptiveColor {
    match key {
        "keyword" | "type" => AdaptiveColor::rgb(0x6b187c, 0xefa8ff),
        "string" => AdaptiveColor::rgb(0x0b5615, 0xa4d6a3),
        "comment" | "operator" | "punctuation" | "added-marker" | "removed-marker" => {
            AdaptiveColor::rgb(0x525252, 0xb9b9b9)
        }
        "number" | "constant" => AdaptiveColor::rgb(0x733100, 0xffb37e),
        "function" => AdaptiveColor::rgb(0x00458c, 0xa1caff),
        "attribute" => AdaptiveColor::rgb(0x584400, 0xeec448),
        "property" => AdaptiveColor::rgb(0x005348, 0x90d7c8),
        "tag" => AdaptiveColor::rgb(0x8a0011, 0xffaea7),
        "background" => AdaptiveColor::rgb(0xffffff, 0x111111),
        "diff-header" => AdaptiveColor::rgb(0, 0).opacity(0.),
        "added" => AdaptiveColor::new(
            nsh_core::color::rgb(0xbce0bb),
            nsh_core::color::rgba(0x90ca903d),
        )
        .opacity(0.25),
        "removed" => AdaptiveColor::new(
            nsh_core::color::rgb(0xffc4be),
            nsh_core::color::rgba(0xff98903d),
        )
        .opacity(0.25),
        _ => AdaptiveColor::rgb(0x111111, 0xe2e2e2),
    }
}
