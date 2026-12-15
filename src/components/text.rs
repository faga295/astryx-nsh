use super::heading::HeadingProps;
use super::node_content::NodeContent;
use crate::theme;
use super::field::effective_rtl;
use nsh_base::tooltip;
use nsh_core::{
    LineHeight, PropertyValue, StyleDecl, StyleKey, TextAlign, WebElement,
    element::{
        FontWeight, JsHost, JsIn, JsOwned, JsValue, PropError, Style, TsTypes, os,
    },
    platform::Os,
    prelude::*,
};

/// A built-in text color or a color supplied by the active theme.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ThemedTextColor {
    Builtin(TextColor),
    Custom(SharedString),
}

impl JsValue for ThemedTextColor {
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

impl From<TextColor> for ThemedTextColor {
    fn from(color: TextColor) -> Self {
        Self::Builtin(color)
    }
}

impl ThemedTextColor {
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
    pub(super) fn typography(self) -> Option<(f32, f32, FontWeight)> {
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

/// A semantic foreground color or a theme-supplied custom color name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TextColor {
    Primary,
    Secondary,
    Disabled,
    Placeholder,
    Accent,
    Inherit,
    Custom(SharedString),
}

impl TextColor {
    pub(super) fn resolve(&self) -> Option<AdaptiveColor> {
        Some(match self {
            Self::Primary => {
                if theme::inherits_surface_foreground() {
                    return None;
                }
                theme::foreground()
            }
            Self::Secondary | Self::Placeholder => theme::secondary_foreground(),
            Self::Disabled => theme::text_disabled(),
            Self::Accent => theme::text_accent(),
            Self::Inherit => return None,
            Self::Custom(name) => nsh_core::element::tokens()
                .color(&format!("color-text-{name}"))
                .unwrap_or_else(theme::foreground),
        })
    }

    pub(crate) fn from_themed(color: ThemedTextColor) -> Self {
        match color {
            ThemedTextColor::Builtin(color) => color,
            ThemedTextColor::Custom(name) => Self::Custom(name),
        }
    }
}

impl JsValue for TextColor {
    fn ts_type(types: &mut TsTypes) -> String {
        types.declare("TextColorMap", |_| "export interface TextColorMap { primary: true; secondary: true; disabled: true; placeholder: true; accent: true; inherit: true; }".into());
        types.declare("TextColor", |_| "export type TextColor = keyof TextColorMap;".into());
        "keyof TextColorMap".into()
    }
    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        match value.as_string().as_deref() {
            Some("primary") => Ok(Self::Primary),
            Some("secondary") => Ok(Self::Secondary),
            Some("disabled") => Ok(Self::Disabled),
            Some("placeholder") => Ok(Self::Placeholder),
            Some("accent") => Ok(Self::Accent),
            Some("inherit") => Ok(Self::Inherit),
            Some(name) => Ok(Self::Custom(name.to_owned().into())),
            None => Err(value.expected("a text color name")),
        }
    }
    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        let name: &str = match self {
            Self::Primary => "primary",
            Self::Secondary => "secondary",
            Self::Disabled => "disabled",
            Self::Placeholder => "placeholder",
            Self::Accent => "accent",
            Self::Inherit => "inherit",
            Self::Custom(name) => return name.to_js(host),
        };
        SharedString::new_static(name).to_js(host)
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
    End,
}

/// Size the paragraph to its content or stretch it in a column.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PropEnum)]
pub enum TextDisplay {
    #[default]
    Inline,
    Block,
}

/// Paragraph wrapping supported by the NSH text engines.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PropEnum)]
pub enum TextWrap {
    Wrap,
    Nowrap,
    /// NSH resolves its text-balance utility to normal wrapping.
    Balance,
    Pretty,
}

/// Word breaking behavior for wrapped or truncated text.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PropEnum)]
pub enum WordBreak {
    #[prop(rename = "break-word")]
    BreakWord,
    #[prop(rename = "break-all")]
    BreakAll,
}

/// The semantic role of the paragraph or inline span.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PropEnum)]
pub enum TextAs {
    #[default]
    Span,
    P,
    Div,
    #[prop(rename = "h1")]
    H1,
    #[prop(rename = "h2")]
    H2,
    #[prop(rename = "h3")]
    H3,
    Label,
}

impl TextAs {
    fn heading_level(self) -> u32 {
        match self {
            Self::H1 => 1,
            Self::H2 => 2,
            Self::H3 => 3,
            _ => 0,
        }
    }
}

/// Enable or place the truncation hint.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum TextTruncateTooltip {
    Disabled,
    #[default]
    Above,
    Below,
    Start,
    End,
}

impl JsValue for TextTruncateTooltip {
    fn ts_type(_: &mut TsTypes) -> String {
        "boolean | 'above' | 'below' | 'start' | 'end'".into()
    }

    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        match (value.as_bool(), value.as_string().as_deref()) {
            (Some(false), _) => Ok(Self::Disabled),
            (Some(true), _) | (_, Some("above")) => Ok(Self::Above),
            (_, Some("below")) => Ok(Self::Below),
            (_, Some("start")) => Ok(Self::Start),
            (_, Some("end")) => Ok(Self::End),
            _ => Err(value.expected("a boolean or a tooltip placement")),
        }
    }

    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        match self {
            Self::Disabled => false.to_js(host),
            Self::Above => "above".to_owned().to_js(host),
            Self::Below => "below".to_owned().to_js(host),
            Self::Start => "start".to_owned().to_js(host),
            Self::End => "end".to_owned().to_js(host),
        }
    }
}

impl TextTruncateTooltip {
    fn placement(self, rtl: bool) -> Placement {
        match self {
            Self::Disabled | Self::Above => Placement::Top,
            Self::Below => Placement::Bottom,
            Self::Start if rtl => Placement::Right,
            Self::End if rtl => Placement::Left,
            Self::Start => Placement::Left,
            Self::End => Placement::Right,
        }
    }
}

/// Properties shared by Rust and TSX Text instances.
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TextProps {
    /// The full plain-text content, including when the visible lines are clamped.
    #[prop(default)]
    pub content: Prop<SharedString>,
    /// Inline text, styled spans, and NSH inline attachments.
    #[prop(default)]
    pub children: Prop<NodeContent>,
    /// Defaults to span. Heading values assign the native heading role and level.
    #[prop(default, rename = "as")]
    pub text_as: Prop<TextAs>,
    /// Defaults to inline. Clamping and cap-height trim make it block-sized.
    #[prop(default)]
    pub display: Prop<TextDisplay>,
    /// Explicit wrapping treatment.
    pub text_wrap: Prop<Option<TextWrap>>,
    /// Word break behavior when wrapping or truncating. Defaults to break-word.
    pub word_break: Prop<Option<WordBreak>>,
    /// Trim to cap height and the final baseline. Overrides multi-line clamping.
    #[prop(default)]
    pub has_capsize: Prop<bool>,
    /// Show the full plain-text content when clamped. Defaults to above.
    #[prop(default)]
    pub has_truncate_tooltip: Prop<TextTruncateTooltip>,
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

#[derive(Clone, Copy)]
struct TextParagraph;

/// Themed text with native rich spans and paragraph wrapping.
#[component]
pub fn Text(props: TextProps, cx: Scope<NoEvent>) -> impl IntoElement {
    render_paragraph(props, cx, None)
}

pub(super) fn render_paragraph(
    mut props: TextProps,
    cx: Scope<NoEvent>,
    heading: Option<HeadingProps>,
) -> AnyElement {
    let outer_icon = theme::icon_foreground_inheritance();
    let props_color = props.color;
    let props_text_type = props.text_type;
    theme::provide_icon_foreground_inheritance(computed(move || {
        outer_icon.is_some_and(|flag| flag.get())
            || resolve_paragraph_color(props_color, props_text_type, heading).is_some()
    }));
    let lines = move || effective_lines(props.max_lines.get(), props.has_capsize.get());
    let nested = use_context::<TextParagraph>().is_some();
    provide_context(TextParagraph);
    let children = props.children;
    let scalar = computed(move || scalar_text(&children.get()));
    let content = props.content;
    let plain_content = move || -> SharedString {
        let mut value = content.get().to_string();
        if let Some(children) = scalar.get() {
            value.push_str(&children);
        }
        value.into()
    };
    props.content = Prop::bind(plain_content);
    let paragraph = !nested && (heading.is_some() || scalar.get().is_some());
    let clamped = move || paragraph && lines() > 0;
    let tooltip_enabled =
        move || clamped() && props.has_truncate_tooltip.get() != TextTruncateTooltip::Disabled;
    let visible_run = element_ref();
    let rich_text = signal(SharedString::default());
    let full_text = Prop::bind(move || {
        if heading.is_some() && scalar.get().is_none() {
            rich_text.get()
        } else {
            plain_content()
        }
    });
    let visible_height = signal(0.0_f32);
    let full_height = signal(0.0_f32);
    let truncated = move || full_height.get() > visible_height.get() + 0.5;
    let trim = signal((0.0_f32, 0.0_f32));
    let geometry = signal_with(None, SignalEquals::Never);

    let text = nsh_core::element::text(props.content)
        .element_ref(&visible_run)
        .child(dynamic(move || {
            scalar
                .get()
                .is_none()
                .then(|| children.get().render(cx.__host(), "children"))
        }))
        .number_of_lines(lines)
        .on_layout(move |bounds: &Bounds<Points>| visible_height.set(bounds.size.height.0))
        .on_text_layout(move |layout| {
            geometry.set(Some(layout.clone()));
            if heading.is_some() && clamped() && scalar.get().is_none() {
                spawn(async move {
                    rich_text.set(visible_run.text_content().await.into());
                });
            }
        });

    effect(move || {
        let capsize = props.has_capsize.get();
        if !capsize {
            return;
        }
        let Some(geometry) = geometry.get() else {
            return;
        };
        let visible_lines = geometry.lines();
        let edges = visible_lines
            .first()
            .zip(visible_lines.last())
            .map(|(first, last)| {
                (
                    (first.y.0 + first.ascender.0 - first.cap_height.0).max(0.0),
                    (last.height.0 - last.ascender.0).max(0.0),
                )
            });
        trim.set(edges.unwrap_or_default());
    });

    if paragraph || (!nested && matches!(props.text_as.get(), TextAs::P | TextAs::Div)) {
        let web = os() == Os::Web;
        // Web needs a separate accessible copy because its host paints visible runs only.
        let root = view()
            .optional_label(move || (!web && clamped()).then(|| full_text.get()))
            .child(text.accessibility_elements_hidden(move || web && clamped()))
            // CoreText and the headless engine can report the source range
            // of the whole last line even when some glyphs were ellipsized.
            .child(when(tooltip_enabled, move || {
                nsh_core::element::text(full_text)
                    .absolute()
                    .top(px(0.0))
                    .left(px(0.0))
                    .right(px(0.0))
                    .invisible()
                    // NSH ignores nowrap on the visible paragraph when a clamp is active.
                    .style_when(
                        move || props.text_wrap.get() == Some(TextWrap::Nowrap),
                        |style| style.whitespace_normal(),
                    )
                    .accessibility_elements_hidden(true)
                    .select_none()
                    .pointer_events(PointerEvents::None)
                    .on_layout(move |bounds: &Bounds<Points>| full_height.set(bounds.size.height.0))
            }))
            .child(when(
                move || web && clamped(),
                move || {
                    nsh_core::element::text(full_text)
                        .absolute()
                        .top(px(0.0))
                        .left(px(0.0))
                        .size(px(1.0))
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .opacity(0.0)
                        .select_none()
                        .pointer_events(PointerEvents::None)
                },
            ));
        let root = root
            .when_some(
                heading.and_then(|h| h.id.get()),
                super::outline::heading_target,
            )
            .child(when(move || props.text_as.get() == TextAs::Label, || {
                view()
                    .size(px(0.))
                    .invisible()
                    .pointer_events(PointerEvents::None)
                    .accessibility_elements_hidden(true)
                    .test_id("astryx-text-label")
            }))
            .child(dynamic(move || {
                let marker = match props.word_break.get() {
                    Some(WordBreak::BreakAll) => "astryx-word-break:break-all",
                    _ => "astryx-word-break:break-word",
                };
                view()
                    .size(px(0.))
                    .invisible()
                    .pointer_events(PointerEvents::None)
                    .accessibility_elements_hidden(true)
                    .test_id(marker)
            }));
        text_root(root, props, full_text, truncated, trim, heading).into_element()
    } else {
        let text = text.when_some(heading.and_then(|h| h.id.get()), |text, id| {
            text.native_id(&id)
        });
        text_root(text, props, full_text, truncated, trim, heading).into_element()
    }
}

pub(super) fn scalar_text(content: &NodeContent) -> Option<String> {
    match content {
        NodeContent::Text(value) => Some(value.to_string()),
        NodeContent::Number(value) => Some(value.to_string()),
        NodeContent::Empty | NodeContent::Bool(_) => Some(String::new()),
        NodeContent::List(values) => values
            .iter()
            .map(scalar_text)
            .collect::<Option<Vec<_>>>()
            .map(|parts| parts.concat()),
        NodeContent::Native(_) | NodeContent::Script(_) => None,
    }
}

impl TextElement {
    /// Append native spans or attachments without replacing earlier children.
    pub fn child(mut self, content: impl IntoElement) -> Self {
        let previous = self.__element().__props_mut().children;
        let content = NodeContent::element(content);
        self.children(move || NodeContent::List(vec![previous.get(), content.clone()]))
    }
}

fn text_root<E: Interactive + Accessible>(
    root: E,
    props: TextProps,
    full_text: Prop<SharedString>,
    truncated: impl Fn() -> bool + Copy + 'static,
    trim: Signal<(f32, f32)>,
    heading: Option<HeadingProps>,
) -> E {
    let rtl = effective_rtl();
    let lines = move || effective_lines(props.max_lines.get(), props.has_capsize.get());
    let root = if props.text_as.get() == TextAs::P {
        root.web_element(WebElement::P)
    } else {
        root
    };
    let level = move || {
        heading.map_or_else(
            || props.text_as.get().heading_level(),
            HeadingProps::outline_level,
        )
    };
    style_text(root, props.clone(), heading)
        .role(move || {
            if level() > 0 {
                AccessibilityRole::Header
            } else {
                AccessibilityRole::None
            }
        })
        .accessibility_level(level)
        .app_class(move || {
            let inline_unclamped = lines() == 0
                && !props.has_capsize.get()
                && props.display.get() != TextDisplay::Block;
            inline_unclamped.then(|| "w-fit".into())
        })
        .style_with(move |style| {
            let style = if lines() > 0 || props.has_capsize.get() {
                style.self_stretch()
            } else if props.display.get() == TextDisplay::Block
                && (heading.is_none()
                    || heading.is_some_and(|h| {
                        h.justify.get().is_some()
                            || h.display.get() == Some(TextDisplay::Block)
                    }))
            {
                style.w_full()
            } else {
                style.max_w(relative(1.0))
            };
            if props.has_capsize.get() {
                let (top, bottom) = trim.get();
                style.mt(px(-top)).mb(px(-bottom))
            } else {
                style
            }
        })
        .tooltip(
            tooltip()
                .disabled(move || {
                    lines() == 0
                        || !truncated()
                        || props.has_truncate_tooltip.get() == TextTruncateTooltip::Disabled
                })
                .placement(move || props.has_truncate_tooltip.get().placement(rtl))
                .rounded(px(8.0))
                .bg(theme::inverse_surface)
                .text_color(theme::surface)
                .text_size(px(12.0))
                .px(px(8.0))
                .py(px(4.0))
                .child(nsh_core::element::text(full_text)),
        )
}

fn effective_lines(lines: u32, has_capsize: bool) -> u32 {
    if has_capsize && lines > 1 { 0 } else { lines }
}

fn resolve_paragraph_color(
    color: Prop<Option<TextColor>>,
    text_type: Prop<TextType>,
    heading: Option<HeadingProps>,
) -> Option<AdaptiveColor> {
    match heading.and_then(|h| h.color.get()) {
        Some(color) => color.resolve(),
        None => color
            .get()
            .unwrap_or_else(|| text_type.get().color())
            .resolve(),
    }
}

fn style_text<E: Element>(
    root: E,
    props: TextProps,
    heading: Option<HeadingProps>,
) -> E {
    root.min_w(px(0.0))
        .inline_style(move || {
            let rtl = effective_rtl();
            let align = match props.justify.get() {
                TextJustify::Start if rtl => TextAlign::Right,
                TextJustify::Start => TextAlign::Left,
                TextJustify::Center => TextAlign::Center,
                TextJustify::End if rtl => TextAlign::Left,
                TextJustify::End => TextAlign::Right,
            };
            Style::from_decls([StyleDecl::Set(
                StyleKey::TextAlign,
                PropertyValue::TextAlign(Some(align), true),
            )])
        })
        .style_with(move |mut style| {
            let text_type = props.text_type.get();
            if let Some((size, leading, weight)) = heading
                .map(HeadingProps::typography)
                .or_else(|| text_type.typography())
            {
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
            let color = resolve_paragraph_color(props.color, props.text_type, heading);
            if let Some(color) = color {
                style = style.text_color(color);
            }
            match props.text_wrap.get() {
                Some(TextWrap::Wrap | TextWrap::Balance) => style.whitespace_normal(),
                Some(TextWrap::Nowrap) => style.whitespace_nowrap(),
                Some(TextWrap::Pretty) => style.text_pretty(),
                None => style,
            }
        })
        .style_when(props.has_strikethrough, |style| style.line_through())
        .style_when(props.has_tabular_numbers, |style| style.tabular_nums())
}
