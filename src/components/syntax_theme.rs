//! Syntax theme provider, context scope, factory helper, and community presets.
use crate::SyntaxThemeDefinition;
use nsh_core::{
    element::{JsHost, JsIn, JsKind, JsOwned, PropError, TsTypes},
    prelude::*,
};
use std::collections::BTreeMap;

/// Built-in syntax theme preset identifier accepted by `SyntaxTheme`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PropEnum)]
pub enum SyntaxThemePresetId {
    #[prop(rename = "one-dark-pro")]
    OneDarkPro,
    #[prop(rename = "dracula")]
    Dracula,
    #[prop(rename = "monokai")]
    Monokai,
    #[prop(rename = "nord")]
    Nord,
    #[prop(rename = "tokyo-night")]
    TokyoNight,
    #[prop(rename = "catppuccin-mocha")]
    CatppuccinMocha,
    #[prop(rename = "github-dark")]
    GithubDark,
    #[prop(rename = "github-light")]
    GithubLight,
    #[prop(rename = "solarized-light")]
    SolarizedLight,
    #[prop(rename = "one-light")]
    OneLight,
    #[prop(rename = "catppuccin-latte")]
    CatppuccinLatte,
    #[prop(rename = "tokyo-night-light")]
    TokyoNightLight,
}

impl SyntaxThemePresetId {
    pub fn from_id(id: &str) -> Option<Self> {
        Some(match id {
            "one-dark-pro" => Self::OneDarkPro,
            "dracula" => Self::Dracula,
            "monokai" => Self::Monokai,
            "nord" => Self::Nord,
            "tokyo-night" => Self::TokyoNight,
            "catppuccin-mocha" => Self::CatppuccinMocha,
            "github-dark" => Self::GithubDark,
            "github-light" => Self::GithubLight,
            "solarized-light" => Self::SolarizedLight,
            "one-light" => Self::OneLight,
            "catppuccin-latte" => Self::CatppuccinLatte,
            "tokyo-night-light" => Self::TokyoNightLight,
            _ => return None,
        })
    }

    pub fn definition(self) -> SyntaxThemeDefinition {
        match self {
            Self::OneDarkPro => one_dark_pro(),
            Self::Dracula => dracula(),
            Self::Monokai => monokai(),
            Self::Nord => nord(),
            Self::TokyoNight => tokyo_night(),
            Self::CatppuccinMocha => catppuccin_mocha(),
            Self::GithubDark => github_dark(),
            Self::GithubLight => github_light(),
            Self::SolarizedLight => solarized_light(),
            Self::OneLight => one_light(),
            Self::CatppuccinLatte => catppuccin_latte(),
            Self::TokyoNightLight => tokyo_night_light(),
        }
    }
}

/// Resolve a built-in syntax theme preset by its string ID.
pub fn syntax_theme_preset(id: &str) -> Option<SyntaxThemeDefinition> {
    SyntaxThemePresetId::from_id(id).map(SyntaxThemePresetId::definition)
}

/// Syntax theme input accepted by [`SyntaxTheme`]: either a full definition or a built-in preset ID.
#[derive(Debug, Clone, PartialEq)]
pub enum SyntaxThemeSource {
    Definition(SyntaxThemeDefinition),
    Preset(SyntaxThemePresetId),
    Name(SharedString),
}

impl Default for SyntaxThemeSource {
    fn default() -> Self {
        Self::Definition(SyntaxThemeDefinition::default())
    }
}

impl SyntaxThemeSource {
    pub fn resolve(&self) -> Option<SyntaxThemeDefinition> {
        match self {
            Self::Definition(def) => Some(def.clone()),
            Self::Preset(id) => Some(id.definition()),
            Self::Name(name) => syntax_theme_preset(name.as_ref()),
        }
    }
}

impl From<SyntaxThemeDefinition> for SyntaxThemeSource {
    fn from(definition: SyntaxThemeDefinition) -> Self {
        Self::Definition(definition)
    }
}

impl From<SyntaxThemePresetId> for SyntaxThemeSource {
    fn from(preset: SyntaxThemePresetId) -> Self {
        Self::Preset(preset)
    }
}

impl From<&str> for SyntaxThemeSource {
    fn from(name: &str) -> Self {
        match SyntaxThemePresetId::from_id(name) {
            Some(preset) => Self::Preset(preset),
            None => Self::Name(name.to_owned().into()),
        }
    }
}

impl From<String> for SyntaxThemeSource {
    fn from(name: String) -> Self {
        match SyntaxThemePresetId::from_id(&name) {
            Some(preset) => Self::Preset(preset),
            None => Self::Name(name.into()),
        }
    }
}

impl From<SharedString> for SyntaxThemeSource {
    fn from(name: SharedString) -> Self {
        match SyntaxThemePresetId::from_id(name.as_ref()) {
            Some(preset) => Self::Preset(preset),
            None => Self::Name(name),
        }
    }
}

#[doc(hidden)]
pub struct SyntaxThemeHandle;

macro_rules! syntax_theme_handle {
    ($($handle:ident),+) => {$(
        impl nsh_core::element::IntoProp<SyntaxThemeSource, SyntaxThemeHandle>
            for $handle<SyntaxThemeDefinition>
        {
            fn into_prop(self) -> Reactive<SyntaxThemeSource> {
                self.into_reactive().map(SyntaxThemeSource::from)
            }
        }
        impl nsh_core::element::IntoProp<SyntaxThemeSource, SyntaxThemeHandle>
            for $handle<SyntaxThemePresetId>
        {
            fn into_prop(self) -> Reactive<SyntaxThemeSource> {
                self.into_reactive().map(SyntaxThemeSource::from)
            }
        }
    )+};
}
syntax_theme_handle!(Signal, ReadSignal, Memo, Prop);

impl nsh_core::element::IntoProp<SyntaxThemeSource, SyntaxThemeHandle>
    for Reactive<SyntaxThemeDefinition>
{
    fn into_prop(self) -> Reactive<SyntaxThemeSource> {
        self.map(SyntaxThemeSource::from)
    }
}

impl nsh_core::element::IntoProp<SyntaxThemeSource, SyntaxThemeHandle>
    for Reactive<SyntaxThemePresetId>
{
    fn into_prop(self) -> Reactive<SyntaxThemeSource> {
        self.map(SyntaxThemeSource::from)
    }
}

impl JsValue for SyntaxThemeSource {
    fn ts_type(t: &mut TsTypes) -> String {
        format!(
            "{} | {}",
            SyntaxThemeDefinition::ts_type(t),
            SyntaxThemePresetId::ts_type(t)
        )
    }

    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        if value.kind() == JsKind::String {
            SyntaxThemePresetId::from_js(value).map(Self::Preset)
        } else {
            SyntaxThemeDefinition::from_js(value).map(Self::Definition)
        }
    }

    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        match self {
            Self::Definition(def) => def.to_js(host),
            Self::Preset(id) => id.to_js(host),
            Self::Name(name) => name.to_js(host),
        }
    }
}

#[derive(Clone, Copy)]
pub(crate) struct SyntaxThemeScope(pub Prop<SyntaxThemeSource>);

pub(crate) fn current_syntax_theme() -> Option<SyntaxThemeDefinition> {
    use_context::<SyntaxThemeScope>().and_then(|scope| scope.0.get().resolve())
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct SyntaxThemeProps {
    /// Syntax theme definition or built-in preset ID applied to descendant code surfaces.
    pub theme: Prop<SyntaxThemeSource>,
    /// Subtree rendered under this syntax theme.
    pub children: Prop<Children>,
}

/// Provides a syntax theme to descendant `CodeBlock` and `Markdown` code surfaces.
#[component]
pub fn SyntaxTheme(props: SyntaxThemeProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    provide_context(SyntaxThemeScope(props.theme));
    view()
        .min_w(px(0.))
        .project_data("astryx-syntax-theme", || true)
        .app_class("data-astryx-syntax-theme:min-w-0")
        .child(Children::from(props.children))
}

/// Construct a `SyntaxThemeDefinition` from a name and token entries, filling in default diff
/// marker and diff header slots when omitted.
pub fn define_syntax_theme<N, K, V, I>(name: N, tokens: I) -> SyntaxThemeDefinition
where
    N: Into<SharedString>,
    K: Into<String>,
    V: Into<String>,
    I: IntoIterator<Item = (K, V)>,
{
    let mut map = BTreeMap::new();
    for (k, v) in tokens {
        map.insert(k.into(), v.into());
    }
    // Mirror TSX `defineSyntaxTheme` defaults for keys omitted by the caller.
    const DEFAULTS: &[(&str, &str)] = &[
        ("keyword", "var(--color-text-accent)"),
        ("string", "var(--color-text-green)"),
        ("comment", "var(--color-text-secondary)"),
        ("number", "var(--color-text-orange)"),
        ("function", "var(--color-text-blue)"),
        ("type", "var(--color-text-purple)"),
        ("variable", "var(--color-text-primary)"),
        ("operator", "var(--color-text-cyan)"),
        ("constant", "var(--color-text-orange)"),
        ("tag", "var(--color-text-red)"),
        ("attribute", "var(--color-text-teal)"),
        ("property", "var(--color-text-cyan)"),
        ("punctuation", "var(--color-text-secondary)"),
        ("background", "var(--color-background-muted)"),
        (
            "added",
            "color-mix(in srgb, var(--color-success-muted) 25%, transparent)",
        ),
        (
            "removed",
            "color-mix(in srgb, var(--color-error-muted) 25%, transparent)",
        ),
        ("diff-header", "transparent"),
        ("added-marker", "var(--color-syntax-punctuation)"),
        ("removed-marker", "var(--color-syntax-punctuation)"),
    ];
    for (key, value) in DEFAULTS {
        map.entry((*key).to_owned())
            .or_insert_with(|| (*value).to_owned());
    }
    map.entry("added-marker".to_owned())
        .or_insert_with(|| "var(--color-syntax-punctuation)".to_owned());
    map.entry("removed-marker".to_owned())
        .or_insert_with(|| "var(--color-syntax-punctuation)".to_owned());
    map.entry("diff-header".to_owned())
        .or_insert_with(|| "transparent".to_owned());
    SyntaxThemeDefinition {
        name: name.into(),
        tokens: map,
        input_tokens: None,
    }
}

fn preset(name: &'static str, pairs: [(&'static str, &'static str); 14]) -> SyntaxThemeDefinition {
    define_syntax_theme(name, pairs)
}

/// One Dark Pro (Binaryify) — MIT.
pub fn one_dark_pro() -> SyntaxThemeDefinition {
    preset(
        "one-dark-pro",
        [
            ("keyword", "#c678dd"),
            ("string", "#98c379"),
            ("comment", "#5c6370"),
            ("number", "#d19a66"),
            ("function", "#61afef"),
            ("type", "#e5c07b"),
            ("variable", "#e06c75"),
            ("operator", "#56b6c2"),
            ("constant", "#d19a66"),
            ("tag", "#e06c75"),
            ("attribute", "#d19a66"),
            ("property", "#e06c75"),
            ("punctuation", "#abb2bf"),
            ("background", "#282c34"),
        ],
    )
}

/// Dracula (Zeno Rocha) — MIT.
pub fn dracula() -> SyntaxThemeDefinition {
    preset(
        "dracula",
        [
            ("keyword", "#ff79c6"),
            ("string", "#f1fa8c"),
            ("comment", "#6272a4"),
            ("number", "#bd93f9"),
            ("function", "#50fa7b"),
            ("type", "#8be9fd"),
            ("variable", "#f8f8f2"),
            ("operator", "#ff79c6"),
            ("constant", "#bd93f9"),
            ("tag", "#ff79c6"),
            ("attribute", "#50fa7b"),
            ("property", "#66d9ef"),
            ("punctuation", "#f8f8f2"),
            ("background", "#282a36"),
        ],
    )
}

/// Monokai (Wimer Hazenberg) — MIT.
pub fn monokai() -> SyntaxThemeDefinition {
    preset(
        "monokai",
        [
            ("keyword", "#f92672"),
            ("string", "#e6db74"),
            ("comment", "#75715e"),
            ("number", "#ae81ff"),
            ("function", "#a6e22e"),
            ("type", "#66d9ef"),
            ("variable", "#f8f8f2"),
            ("operator", "#f92672"),
            ("constant", "#ae81ff"),
            ("tag", "#f92672"),
            ("attribute", "#a6e22e"),
            ("property", "#66d9ef"),
            ("punctuation", "#f8f8f2"),
            ("background", "#272822"),
        ],
    )
}

/// Nord (Arctic Ice Studio) — MIT.
pub fn nord() -> SyntaxThemeDefinition {
    preset(
        "nord",
        [
            ("keyword", "#81a1c1"),
            ("string", "#a3be8c"),
            ("comment", "#616e88"),
            ("number", "#b48ead"),
            ("function", "#88c0d0"),
            ("type", "#8fbcbb"),
            ("variable", "#d8dee9"),
            ("operator", "#81a1c1"),
            ("constant", "#b48ead"),
            ("tag", "#81a1c1"),
            ("attribute", "#8fbcbb"),
            ("property", "#88c0d0"),
            ("punctuation", "#d8dee9"),
            ("background", "#2e3440"),
        ],
    )
}

/// Tokyo Night (enkia) — MIT.
pub fn tokyo_night() -> SyntaxThemeDefinition {
    preset(
        "tokyo-night",
        [
            ("keyword", "#9d7cd8"),
            ("string", "#9ece6a"),
            ("comment", "#565f89"),
            ("number", "#ff9e64"),
            ("function", "#7aa2f7"),
            ("type", "#2ac3de"),
            ("variable", "#c0caf5"),
            ("operator", "#89ddff"),
            ("constant", "#ff9e64"),
            ("tag", "#f7768e"),
            ("attribute", "#bb9af7"),
            ("property", "#73daca"),
            ("punctuation", "#9abdf5"),
            ("background", "#1a1b26"),
        ],
    )
}

/// Catppuccin Mocha (Catppuccin contributors) — MIT.
pub fn catppuccin_mocha() -> SyntaxThemeDefinition {
    preset(
        "catppuccin-mocha",
        [
            ("keyword", "#cba6f7"),
            ("string", "#a6e3a1"),
            ("comment", "#6c7086"),
            ("number", "#fab387"),
            ("function", "#89b4fa"),
            ("type", "#f9e2af"),
            ("variable", "#cdd6f4"),
            ("operator", "#89dceb"),
            ("constant", "#fab387"),
            ("tag", "#f38ba8"),
            ("attribute", "#f9e2af"),
            ("property", "#94e2d5"),
            ("punctuation", "#bac2de"),
            ("background", "#1e1e2e"),
        ],
    )
}

/// GitHub Dark (GitHub Primer team) — MIT.
pub fn github_dark() -> SyntaxThemeDefinition {
    preset(
        "github-dark",
        [
            ("keyword", "#ff7b72"),
            ("string", "#a5d6ff"),
            ("comment", "#8b949e"),
            ("number", "#79c0ff"),
            ("function", "#d2a8ff"),
            ("type", "#ffa657"),
            ("variable", "#e6edf3"),
            ("operator", "#ff7b72"),
            ("constant", "#79c0ff"),
            ("tag", "#7ee787"),
            ("attribute", "#79c0ff"),
            ("property", "#79c0ff"),
            ("punctuation", "#c9d1d9"),
            ("background", "#0d1117"),
        ],
    )
}

/// GitHub Light (GitHub Primer team) — MIT.
pub fn github_light() -> SyntaxThemeDefinition {
    preset(
        "github-light",
        [
            ("keyword", "#cf222e"),
            ("string", "#0a3069"),
            ("comment", "#6e7781"),
            ("number", "#0550ae"),
            ("function", "#8250df"),
            ("type", "#953800"),
            ("variable", "#24292f"),
            ("operator", "#cf222e"),
            ("constant", "#0550ae"),
            ("tag", "#116329"),
            ("attribute", "#0550ae"),
            ("property", "#0550ae"),
            ("punctuation", "#24292f"),
            ("background", "#ffffff"),
        ],
    )
}

/// Solarized Light (Ethan Schoonover) — MIT.
pub fn solarized_light() -> SyntaxThemeDefinition {
    preset(
        "solarized-light",
        [
            ("keyword", "#859900"),
            ("string", "#2aa198"),
            ("comment", "#93a1a1"),
            ("number", "#d33682"),
            ("function", "#268bd2"),
            ("type", "#b58900"),
            ("variable", "#657b83"),
            ("operator", "#859900"),
            ("constant", "#cb4b16"),
            ("tag", "#268bd2"),
            ("attribute", "#b58900"),
            ("property", "#268bd2"),
            ("punctuation", "#586e75"),
            ("background", "#fdf6e3"),
        ],
    )
}

/// One Light (GitHub / Atom team) — MIT.
pub fn one_light() -> SyntaxThemeDefinition {
    preset(
        "one-light",
        [
            ("keyword", "#a626a4"),
            ("string", "#50a14f"),
            ("comment", "#a0a1a7"),
            ("number", "#986801"),
            ("function", "#4078f2"),
            ("type", "#c18401"),
            ("variable", "#e45649"),
            ("operator", "#0184bc"),
            ("constant", "#986801"),
            ("tag", "#e45649"),
            ("attribute", "#986801"),
            ("property", "#e45649"),
            ("punctuation", "#383a42"),
            ("background", "#fafafa"),
        ],
    )
}

/// Catppuccin Latte (Catppuccin contributors) — MIT.
pub fn catppuccin_latte() -> SyntaxThemeDefinition {
    preset(
        "catppuccin-latte",
        [
            ("keyword", "#8839ef"),
            ("string", "#40a02b"),
            ("comment", "#9ca0b0"),
            ("number", "#fe640b"),
            ("function", "#1e66f5"),
            ("type", "#df8e1d"),
            ("variable", "#4c4f69"),
            ("operator", "#179299"),
            ("constant", "#fe640b"),
            ("tag", "#d20f39"),
            ("attribute", "#df8e1d"),
            ("property", "#179299"),
            ("punctuation", "#6c6f85"),
            ("background", "#eff1f5"),
        ],
    )
}

/// Tokyo Night Light (enkia) — MIT.
pub fn tokyo_night_light() -> SyntaxThemeDefinition {
    preset(
        "tokyo-night-light",
        [
            ("keyword", "#8c4351"),
            ("string", "#485e30"),
            ("comment", "#9699a3"),
            ("number", "#965027"),
            ("function", "#34548a"),
            ("type", "#166775"),
            ("variable", "#343b58"),
            ("operator", "#34548a"),
            ("constant", "#965027"),
            ("tag", "#8c4351"),
            ("attribute", "#8f5e15"),
            ("property", "#33635c"),
            ("punctuation", "#343b58"),
            ("background", "#d5d6db"),
        ],
    )
}
