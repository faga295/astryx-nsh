use super::{
    node_content::NodeContent,
    text::{
        TextColor, TextDisplay, TextJustify, TextProps, TextTruncateTooltip, TextType, TextWeight,
        TextWrap, render_paragraph,
    },
};
use nsh_core::{
    element::{JsHost, JsIn, JsOwned, PropError, TsTypes},
    prelude::*,
};

/// Outline level. Invalid dynamic values use a section heading (level two).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HeadingLevel(u32);

impl Default for HeadingLevel {
    fn default() -> Self {
        Self(2)
    }
}
impl From<u32> for HeadingLevel {
    fn from(n: u32) -> Self {
        if (1..=6).contains(&n) {
            Self(n)
        } else {
            Self::default()
        }
    }
}
impl HeadingLevel {
    pub fn get(self) -> u32 {
        self.0
    }

    pub(super) fn typography(self) -> (f32, f32, FontWeight) {
        let (size, line_height) = match self.0 {
            1 => (24., 32.),
            2 => (20., 28.),
            3 => (17., 24.),
            4 => (14., 20.),
            5 => (12., 20.),
            _ => (10., 16.),
        };
        (size, line_height / size, FontWeight::SEMIBOLD)
    }
}

impl JsValue for HeadingLevel {
    fn ts_type(types: &mut TsTypes) -> String {
        types.declare("HeadingLevel", |_| {
            "export type HeadingLevel = 1 | 2 | 3 | 4 | 5 | 6;".into()
        })
    }
    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        let number = value
            .as_number()
            .or_else(|| value.as_string()?.trim().parse().ok());
        Ok(number
            .filter(|n| n.fract() == 0.)
            .map(|n| Self::from(n as u32))
            .unwrap_or_default())
    }
    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        self.0.to_js(host)
    }
}

/// A theme may extend HeadingTypeMap with additional visual roles.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HeadingType {
    Display1,
    Display2,
    Display3,
    Custom(SharedString),
}

impl HeadingType {
    pub(super) fn display_type(&self) -> Option<TextType> {
        match self {
            Self::Display1 => Some(TextType::Display1),
            Self::Display2 => Some(TextType::Display2),
            Self::Display3 => Some(TextType::Display3),
            Self::Custom(_) => None,
        }
    }
}

impl JsValue for HeadingType {
    fn ts_type(types: &mut TsTypes) -> String {
        types.declare("HeadingTypeMap", |_| "export interface HeadingTypeMap { 'display-1': true; 'display-2': true; 'display-3': true; }".into());
        types.declare("HeadingType", |_| {
            "export type HeadingType = keyof HeadingTypeMap;".into()
        })
    }
    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        let value = SharedString::from_js(value)?;
        Ok(match value.as_ref() {
            "display-1" => Self::Display1,
            "display-2" => Self::Display2,
            "display-3" => Self::Display3,
            _ => Self::Custom(value),
        })
    }
    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        let value = match self {
            Self::Display1 => "display-1",
            Self::Display2 => "display-2",
            Self::Display3 => "display-3",
            Self::Custom(value) => value.as_ref(),
        };
        Ok(JsOwned::new(host, host.new_string(value)?))
    }
}

/// A built-in text color or a color supplied by the active theme.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HeadingColor {
    Builtin(TextColor),
    Custom(SharedString),
}

impl From<TextColor> for HeadingColor {
    fn from(color: TextColor) -> Self {
        Self::Builtin(color)
    }
}

impl JsValue for HeadingColor {
    fn ts_type(types: &mut TsTypes) -> String {
        types.declare("TextColorMap", |_| "export interface TextColorMap { primary: true; secondary: true; disabled: true; placeholder: true; accent: true; inherit: true; }".into());
        "keyof TextColorMap".into()
    }
    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        match TextColor::from_js(value) {
            Ok(color) => Ok(Self::Builtin(color)),
            Err(_) => SharedString::from_js(value).map(Self::Custom),
        }
    }
    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        match self {
            Self::Builtin(color) => color.to_js(host),
            Self::Custom(color) => color.to_js(host),
        }
    }
}

impl HeadingColor {
    pub(super) fn resolve(self) -> Option<AdaptiveColor> {
        match self {
            Self::Builtin(color) => color.resolve(),
            Self::Custom(name) => Some(
                nsh_core::element::tokens()
                    .color(&format!("color-text-{name}"))
                    .unwrap_or_else(crate::theme::foreground),
            ),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct HeadingProps {
    /// Identifier on the native element.
    pub id: Prop<Option<SharedString>>,
    /// Semantic and visual heading level, one through six.
    pub level: Prop<HeadingLevel>,
    /// Override only the announced level.
    pub accessibility_level: Prop<Option<HeadingLevel>>,
    /// Display scale or a visual role supplied by the theme.
    #[prop(rename = "type")]
    pub heading_type: Prop<Option<HeadingType>>,
    /// Override the visual scale’s default weight.
    pub weight: Prop<Option<TextWeight>>,
    /// Foreground; defaults to primary.
    pub color: Prop<Option<HeadingColor>>,
    /// Defaults to block. Clamped headings stretch to the available width.
    pub display: Prop<Option<TextDisplay>>,
    /// Maximum visible lines; zero leaves the paragraph unconstrained.
    #[prop(default)]
    pub max_lines: Prop<u32>,
    /// Disable or position the overflow hint.
    #[prop(default)]
    pub has_truncate_tooltip: Prop<TextTruncateTooltip>,
    /// Control how the heading wraps.
    pub text_wrap: Prop<Option<TextWrap>>,
    /// Logical alignment; defaults to start.
    #[prop(default)]
    pub justify: Prop<TextJustify>,
    /// Trim the top and bottom to the font metrics.
    #[prop(default)]
    pub has_capsize: Prop<bool>,
    /// Draw a line through the heading.
    #[prop(default)]
    pub has_strikethrough: Prop<bool>,
    /// Heading content.
    pub children: Prop<NodeContent>,
}

impl HeadingProps {
    pub(super) fn outline_level(self) -> u32 {
        self.accessibility_level
            .get()
            .unwrap_or_else(|| self.level.get())
            .get()
    }

    pub(super) fn typography(self) -> (f32, f32, FontWeight) {
        self.heading_type
            .get()
            .and_then(|role| role.display_type())
            .and_then(TextType::typography)
            .unwrap_or_else(|| self.level.get().typography())
    }
}

/// A semantic heading whose visual scale is independent of its accessible level.
#[component]
pub fn Heading(props: HeadingProps, cx: Scope<NoEvent>) -> impl IntoElement {
    let text = TextProps {
        children: props.children,
        weight: props.weight,
        display: Prop::bind(move || props.display.get().unwrap_or(TextDisplay::Block)),
        max_lines: props.max_lines,
        text_wrap: props.text_wrap,
        justify: props.justify,
        has_capsize: props.has_capsize,
        has_strikethrough: props.has_strikethrough,
        has_truncate_tooltip: props.has_truncate_tooltip,
        ..Default::default()
    };
    dynamic(move || render_paragraph(text.clone(), cx, Some(props)))
}
