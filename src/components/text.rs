use crate::theme;
use nsh_core::{
    LineHeight, PropertyValue, StyleDecl, StyleKey, TextAlign,
    element::{FontWeight, Style, os},
    platform::Os,
    prelude::*,
};

/// A semantic role in the Astryx Neutral type scale.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PropEnum)]
pub enum TextType {
    #[default]
    Body,
    Large,
    Label,
    Supporting,
    Code,
    #[prop(rename = "display-1")]
    Display1,
    #[prop(rename = "display-2")]
    Display2,
    #[prop(rename = "display-3")]
    Display3,
    Inherit,
}

impl TextType {
    fn typography(self) -> Option<(f32, f32, FontWeight)> {
        let (size, line_height, weight) = match self {
            Self::Body | Self::Code => (14.0, 20.0, TextWeight::Normal),
            Self::Large => (17.0, 24.0, TextWeight::Semibold),
            Self::Label => (14.0, 20.0, TextWeight::Medium),
            Self::Supporting => (12.0, 20.0, TextWeight::Normal),
            Self::Display1 => (42.0, 52.0, TextWeight::Normal),
            Self::Display2 => (35.0, 44.0, TextWeight::Normal),
            Self::Display3 => (29.0, 36.0, TextWeight::Normal),
            Self::Inherit => return None,
        };
        Some((size, line_height / size, weight.font_weight()))
    }

    fn color(self) -> TextColor {
        match self {
            Self::Supporting => TextColor::Secondary,
            Self::Inherit => TextColor::Inherit,
            _ => TextColor::Primary,
        }
    }
}

/// Explicit size overrides from the Neutral font scale.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PropEnum)]
pub enum TextSize {
    #[prop(rename = "4xs")]
    XxxxSmall,
    #[prop(rename = "3xs")]
    XxxSmall,
    #[prop(rename = "2xs")]
    XxSmall,
    #[prop(rename = "xsm")]
    XSmall,
    #[prop(rename = "sm")]
    Small,
    Base,
    #[prop(rename = "lg")]
    Large,
    #[prop(rename = "xl")]
    XLarge,
    #[prop(rename = "2xl")]
    XxLarge,
    #[prop(rename = "3xl")]
    XxxLarge,
    #[prop(rename = "4xl")]
    XxxxLarge,
}

impl TextSize {
    fn points(self) -> Points {
        px(match self {
            Self::XxxxSmall => 6.0,
            Self::XxxSmall => 7.0,
            Self::XxSmall => 8.0,
            Self::XSmall => 10.0,
            Self::Small => 12.0,
            Self::Base => 14.0,
            Self::Large => 17.0,
            Self::XLarge => 20.0,
            Self::XxLarge => 24.0,
            Self::XxxLarge => 29.0,
            Self::XxxxLarge => 35.0,
        })
    }
}

/// A semantic foreground color.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PropEnum)]
pub enum TextColor {
    Primary,
    Secondary,
    Disabled,
    Placeholder,
    Accent,
    Inherit,
}

impl TextColor {
    fn resolve(self) -> Option<AdaptiveColor> {
        Some(match self {
            Self::Primary => theme::foreground(),
            Self::Secondary | Self::Placeholder => theme::secondary_foreground(),
            Self::Disabled => theme::text_disabled(),
            Self::Accent => theme::text_accent(),
            Self::Inherit => return None,
        })
    }
}

/// An explicit weight override.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PropEnum)]
pub enum TextWeight {
    Normal,
    Medium,
    Semibold,
    Bold,
}

impl TextWeight {
    fn font_weight(self) -> FontWeight {
        match self {
            Self::Normal => FontWeight::NORMAL,
            Self::Medium => FontWeight::MEDIUM,
            Self::Semibold => FontWeight::SEMIBOLD,
            Self::Bold => FontWeight::BOLD,
        }
    }
}

/// Alignment of the text within its layout box.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PropEnum)]
pub enum TextJustify {
    #[default]
    Start,
    Center,
    /// Align to the right edge.
    End,
}

/// Properties shared by Rust and TSX Text instances.
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TextProps {
    /// The full plain-text content, including when the visible lines are clamped.
    pub content: Prop<SharedString>,
    /// Semantic typography. Defaults to body.
    #[prop(default, rename = "type")]
    pub text_type: Prop<TextType>,
    /// Overrides the size without changing the semantic leading ratio.
    pub size: Prop<Option<TextSize>>,
    /// Defaults to secondary for supporting, inherited for inherit, and primary otherwise.
    pub color: Prop<Option<TextColor>>,
    /// Overrides the semantic weight.
    pub weight: Prop<Option<TextWeight>>,
    /// Maximum visible lines. Zero allows all lines.
    #[prop(default)]
    pub max_lines: Prop<u32>,
    /// Alignment. Defaults to the natural start for the writing direction.
    #[prop(default)]
    pub justify: Prop<TextJustify>,
    /// Draw a line through the text.
    #[prop(default)]
    pub has_strikethrough: Prop<bool>,
    /// Use equal-width digits when supported by the font.
    #[prop(default)]
    pub has_tabular_numbers: Prop<bool>,
}

/// Themed static text with platform wrapping and accessible full content.
#[component]
pub fn Text(props: TextProps) -> impl IntoElement {
    let clamped = move || props.max_lines.get() > 0;
    let text = nsh_core::element::text(props.content).number_of_lines(props.max_lines);
    if os() == Os::Web {
        // The web host emits only the visible runs, and a generic element's
        // aria-label does not replace its text in the accessibility tree.
        let root = view()
            .child(text.accessibility_elements_hidden(clamped))
            .child(when(clamped, move || {
                nsh_core::element::text(props.content)
                    .absolute()
                    .top(px(0.0))
                    .left(px(0.0))
                    .size(px(1.0))
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .opacity(0.0)
                    .select_none()
                    .pointer_events(PointerEvents::None)
            }));
        style_text(root, props).into_element()
    } else {
        let root = text.optional_label(move || clamped().then(|| props.content.get()));
        style_text(root, props).into_element()
    }
}

fn style_text<E: Element>(root: E, props: TextProps) -> E {
    root.min_w(px(0.0))
        .inline_style(move || {
            let align = match props.justify.get() {
                TextJustify::Start => TextAlign::Auto,
                TextJustify::Center => TextAlign::Center,
                TextJustify::End => TextAlign::Right,
            };
            Style::from_decls([StyleDecl::Set(
                StyleKey::TextAlign,
                PropertyValue::TextAlign(Some(align), false),
            )])
        })
        .style_with(move |mut style| {
            let text_type = props.text_type.get();
            if let Some((size, leading, weight)) = text_type.typography() {
                style = style
                    .text_size(px(size))
                    .line_height(LineHeight::Multiple(leading))
                    .font_weight(weight);
            }
            if text_type == TextType::Code {
                style = style.font_family("monospace");
            }
            if let Some(size) = props.size.get() {
                style = style.text_size(size.points());
            }
            if let Some(weight) = props.weight.get() {
                style = style.font_weight(weight.font_weight());
            }
            if let Some(color) = props
                .color
                .get()
                .unwrap_or_else(|| text_type.color())
                .resolve()
            {
                style = style.text_color(color);
            }
            style
        })
        .style_when(props.has_strikethrough, |style| style.line_through())
        .style_when(props.has_tabular_numbers, |style| style.tabular_nums())
}
