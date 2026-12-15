use super::{
    node_content::NodeContent,
    text::{
        TextDisplay, TextJustify, TextProps, TextTruncateTooltip, TextType, TextWeight, TextWrap,
        WordBreak, render_paragraph,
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
        let (size, line_height, weight) = match self.0 {
            1 => (24., 32., FontWeight::SEMIBOLD),
            2 => (20., 28., FontWeight::SEMIBOLD),
            3 => (17., 24., FontWeight::BOLD),
            4 => (14., 20., FontWeight::BOLD),
            5 => (12., 20., FontWeight::SEMIBOLD),
            _ => (10., 16., FontWeight::SEMIBOLD),
        };
        (size, line_height / size, weight)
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

super::theme_variant::theme_variant!(
    HeadingType,
    HeadingTypeMap,
    Display1,
    Display1 = "display-1",
    Display2 = "display-2",
    Display3 = "display-3",
);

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

pub type HeadingColor = super::text::ThemedTextColor;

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
    /// Respects parent flex alignment by default; set block for full width.
    /// Clamped headings and headings with an explicit `justify` prop take full available width.
    pub display: Prop<Option<TextDisplay>>,
    /// Maximum visible lines; zero leaves the paragraph unconstrained.
    #[prop(default)]
    pub max_lines: Prop<u32>,
    /// Disable or position the overflow hint.
    #[prop(default)]
    pub has_truncate_tooltip: Prop<TextTruncateTooltip>,
    /// Control how the heading wraps.
    pub text_wrap: Prop<Option<TextWrap>>,
    /// Word break behavior when wrapping or truncating. Defaults to break-word.
    pub word_break: Prop<Option<WordBreak>>,
    /// Logical alignment; omit to follow parent flex alignment.
    pub justify: Prop<Option<TextJustify>>,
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
        color: Prop::bind(move || props.color.get().map(super::text::TextColor::from_themed)),
        display: Prop::bind(move || props.display.get().unwrap_or(TextDisplay::Block)),
        max_lines: props.max_lines,
        text_wrap: props.text_wrap,
        word_break: props.word_break,
        justify: Prop::bind(move || props.justify.get().unwrap_or_default()),
        has_capsize: props.has_capsize,
        has_strikethrough: props.has_strikethrough,
        has_truncate_tooltip: props.has_truncate_tooltip,
        ..Default::default()
    };
    dynamic(move || render_paragraph(text.clone(), cx, Some(props)))
}
