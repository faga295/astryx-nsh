//! Scoped theme provider: color-scheme mode and token overrides for a subtree.
use crate::theme::{self, ThemeScope};
use nsh_core::{
    element::{JsHost, JsIn, JsOwned, JsValue, PropError, TsTypes},
    prelude::*,
};
use std::sync::Arc;

/// The color scheme a scoped [`Theme`] applies to its descendants.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ThemeMode {
    /// Apply the light palette for this subtree.
    Light,
    /// Apply the dark palette for this subtree.
    Dark,
    /// Follow the ambient page/system color scheme.
    #[default]
    System,
}

/// A token override map passed to [`Theme`]: color values are a single CSS
/// color or a `[light, dark]` pair; numbers may be given as strings or numbers.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ThemeTokenOverrides {
    pub(crate) colors: Vec<(String, AdaptiveColor)>,
    pub(crate) numbers: Vec<(String, f32)>,
    pub(crate) fonts: Vec<(String, String)>,
}

impl ThemeTokenOverrides {
    pub fn new() -> Self {
        Self::default()
    }

    /// Override a color token with separate light and dark values.
    pub fn color(mut self, name: &str, light: &str, dark: &str) -> Self {
        let key = normalize_token_key(name);
        let light = parse_color(light).unwrap_or_else(|| AdaptiveColor::TRANSPARENT.light);
        let dark = parse_color(dark).unwrap_or(light);
        self.set_color_raw(key, AdaptiveColor::new(light, dark));
        self
    }

    /// Override a color token with an adaptive color value.
    pub fn color_value(mut self, name: &str, color: AdaptiveColor) -> Self {
        self.set_color_raw(normalize_token_key(name), color);
        self
    }

    /// Override a numeric token (for example a radius or spacing value).
    pub fn number(mut self, name: &str, value: f32) -> Self {
        self.set_number_raw(normalize_token_key(name), value);
        self
    }

    /// Override a font family token.
    pub fn font(mut self, name: &str, family: &str) -> Self {
        self.set_font_raw(normalize_token_key(name), family.to_owned());
        self
    }

    fn set_color_raw(&mut self, key: String, color: AdaptiveColor) {
        if let Some((_, existing)) = self.colors.iter_mut().find(|(k, _)| *k == key) {
            *existing = color;
        } else {
            self.colors.push((key, color));
        }
    }

    fn set_number_raw(&mut self, key: String, value: f32) {
        if let Some((_, existing)) = self.numbers.iter_mut().find(|(k, _)| *k == key) {
            *existing = value;
        } else {
            self.numbers.push((key, value));
        }
    }

    fn set_font_raw(&mut self, key: String, family: String) {
        if let Some((_, existing)) = self.fonts.iter_mut().find(|(k, _)| *k == key) {
            *existing = family;
        } else {
            self.fonts.push((key, family));
        }
    }

    pub(crate) fn get_color(&self, name: &str) -> Option<AdaptiveColor> {
        self.colors
            .iter()
            .find(|(key, _)| key == name)
            .map(|(_, color)| *color)
    }

    pub(crate) fn get_number(&self, name: &str) -> Option<f32> {
        self.numbers
            .iter()
            .find(|(key, _)| key == name)
            .map(|(_, value)| *value)
    }

    /// Merge `other` over `self`: values `other` defines replace ours; others
    /// remain inherited.
    pub(crate) fn merge_over(&self, other: &Self) -> Self {
        let mut result = self.clone();
        for (key, color) in &other.colors {
            result.set_color_raw(key.clone(), *color);
        }
        for (key, number) in &other.numbers {
            result.set_number_raw(key.clone(), *number);
        }
        for (key, font) in &other.fonts {
            result.set_font_raw(key.clone(), font.clone());
        }
        result
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.colors.is_empty() && self.numbers.is_empty() && self.fonts.is_empty()
    }
}

/// Convenience constructor for Rust callers: a list of `(token, light, dark)`
/// color overrides.
pub fn theme_tokens<I, S>(entries: I) -> ThemeTokenOverrides
where
    I: IntoIterator<Item = (S, S, S)>,
    S: AsRef<str>,
{
    let mut tokens = ThemeTokenOverrides::new();
    for (name, light, dark) in entries {
        let (name, light, dark) = (name.as_ref(), light.as_ref(), dark.as_ref());
        if parse_color(light).is_none()
            && parse_color(dark).is_none()
            && let Some(value) = parse_number(light).or_else(|| parse_number(dark))
        {
            tokens = tokens.number(name, value);
        } else {
            tokens = tokens.color(name, light, dark);
        }
    }
    tokens
}

fn parse_color(value: &str) -> Option<nsh_core::color::Hsla> {
    nsh_core::Color::parse(value.trim()).map(nsh_core::color::Hsla::from)
}

fn parse_number(value: &str) -> Option<f32> {
    let trimmed = value.trim();
    if let Some(v) = trimmed.strip_suffix("ms") {
        v.trim().parse::<f32>().ok()
    } else if let Some(v) = trimmed
        .strip_suffix('s')
        .filter(|rest| !rest.ends_with('m'))
    {
        v.trim().parse::<f32>().ok().map(|n| n * 1000.0)
    } else if let Some(v) = trimmed
        .strip_suffix("px")
        .or_else(|| trimmed.strip_suffix("pt"))
    {
        v.trim().parse::<f32>().ok()
    } else if let Some(v) = trimmed.strip_suffix("rem") {
        v.trim().parse::<f32>().ok().map(|n| n * 16.0)
    } else {
        trimmed.parse::<f32>().ok()
    }
}

/// Normalize upstream theme token names (`--color-accent`, `--radius-container`)
/// and astryx token names (`astryx-accent`, `--astryx-accent`) to the token names
/// the Rust theme reads.
pub(crate) fn normalize_token_key(name: &str) -> String {
    let raw = name.strip_prefix("--").unwrap_or(name);
    match raw {
        "color-accent" => "astryx-accent".into(),
        "color-accent-muted" => "astryx-accent-muted".into(),
        "color-on-accent" => "astryx-on-accent".into(),
        "color-background-surface" => "astryx-surface".into(),
        "color-background-body" => "astryx-background-body".into(),
        "color-background-card" => "astryx-background-card".into(),
        "color-background-popover" => "astryx-background-popover".into(),
        "color-background-muted" => "astryx-background-muted".into(),
        "color-background-inverted" => "astryx-background-inverted".into(),
        "color-text-primary" | "color-foreground" => "astryx-text".into(),
        "color-text-secondary" => "astryx-text-secondary".into(),
        "color-text-accent" => "astryx-text-accent".into(),
        "color-text-disabled" => "astryx-text-disabled".into(),
        "color-border" => "astryx-border".into(),
        "color-border-emphasized" => "astryx-border-emphasized".into(),
        "color-border-control" => "astryx-border-control".into(),
        "color-track" => "astryx-track".into(),
        "color-overlay" => "astryx-overlay".into(),
        "color-neutral" => "astryx-neutral".into(),
        "color-focus" => "astryx-focus".into(),
        "radius-data-key" => "astryx-radius-data-key".into(),
        _ => {
            if let Some(rest) = raw.strip_prefix("color-") {
                format!("astryx-{rest}")
            } else if raw.starts_with("radius-") || raw.starts_with("astryx-") {
                format!("astryx-{}", raw.strip_prefix("astryx-").unwrap_or(raw))
            } else {
                raw.to_owned()
            }
        }
    }
}

impl JsValue for ThemeTokenOverrides {
    fn ts_type(types: &mut TsTypes) -> String {
        types.declare("ThemeTokens", |_| {
            "export type ThemeTokens = Record<string, string | readonly [string, string]>;".into()
        })
    }

    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        if value.kind() != nsh_core::element::JsKind::Object {
            return Err(value.expected("a theme token object"));
        }
        let mut tokens = Self::default();
        for key in value.keys()? {
            let field = value.field(&key)?;
            let field = field.get();
            let key_norm = normalize_token_key(&key);
            if let Some(text) = field.as_string() {
                if let Some(color) = parse_color(&text) {
                    tokens.set_color_raw(key_norm, AdaptiveColor::from(color));
                } else if let Some(number) = parse_number(&text) {
                    tokens.set_number_raw(key_norm, number);
                } else if key_norm.contains("font") {
                    tokens.set_font_raw(key_norm, text);
                }
            } else if let Some(len) = field.array_len()? {
                if len == 2 {
                    let first = field.index(0)?;
                    let second = field.index(1)?;
                    let light = first.get().as_string().and_then(|s| parse_color(&s));
                    let dark = second.get().as_string().and_then(|s| parse_color(&s));
                    if let Some(light) = light {
                        tokens.set_color_raw(
                            key_norm,
                            AdaptiveColor::new(light, dark.unwrap_or(light)),
                        );
                    }
                }
            } else if let Some(number) = field.as_number() {
                tokens.set_number_raw(key_norm, number as f32);
            }
        }
        Ok(tokens)
    }

    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        let object = JsOwned::new(host, host.new_object()?);
        for (key, color) in &self.colors {
            let light = format!("#{:08x}", nsh_core::Color::from(color.light).0);
            let dark = format!("#{:08x}", nsh_core::Color::from(color.dark).0);
            let array = host.new_array(vec![host.new_string(&light)?, host.new_string(&dark)?])?;
            host.set_field(object.get().raw(), key, array)?;
        }
        for (key, number) in &self.numbers {
            host.set_field(object.get().raw(), key, host.new_number(*number as f64))?;
        }
        for (key, family) in &self.fonts {
            host.set_field(
                object.get().raw(),
                key,
                host.new_string(family)?,
            )?;
        }
        Ok(object)
    }
}

#[derive(Clone, Debug, PartialEq, Props)]
pub struct ThemeProps {
    /// Color mode applied to this subtree. Defaults to `"system"`.
    #[prop(default)]
    pub mode: Prop<ThemeMode>,
    /// Token overrides applied within this subtree.
    #[prop(default)]
    pub tokens: Prop<ThemeTokenOverrides>,
    /// Subtree rendered with this scoped theme.
    pub children: Prop<Children>,
}

/// Scope a color-scheme mode and token overrides to a subtree.
#[component]
pub fn Theme(props: ThemeProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let parent = use_context::<ThemeScope>();
    let forced_dark = computed(move || match props.mode.get() {
        ThemeMode::Light => Some(false),
        ThemeMode::Dark => Some(true),
        ThemeMode::System => None,
    });
    let tokens = computed(move || {
        let mut merged = parent
            .map(|p| p.tokens.get().as_ref().clone())
            .unwrap_or_default();
        let own = props.tokens.get();
        if !own.is_empty() {
            merged = merged.merge_over(&own);
        }
        Arc::new(merged)
    });
    provide_context(ThemeScope {
        forced_dark,
        tokens,
    });
    theme::reset_foreground_override();
    theme::restore_icon_foreground_inheritance(None);
    theme::enable_surface_foreground_inheritance();
    let in_padded_container = super::scrollable_area::use_container_padding().is_some();
    let stack = if in_padded_container {
        None
    } else {
        use_context::<super::stack::StackProps>()
    };
    let container = view().style_with(move |mut s| {
        if let Some(stack) = stack {
            s = match stack.direction.get() {
                super::stack::StackDirection::Horizontal => s.flex_row(),
                super::stack::StackDirection::Vertical => s.flex_col(),
            };
            s = s.gap(stack.gap.get().points());
        }
        s.text_color(theme::foreground)
    });
    container
        .child(Children::from(props.children))
        .into_element()
}
