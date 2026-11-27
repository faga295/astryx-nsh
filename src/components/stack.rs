//! Astryx flex layout for Rust and TSX.

use super::scrollable_area::{ScrollableAreaAxis, overflow_viewport};
use nsh_core::{
    StyleKey, StyleValue, WebElement,
    element::{
        IntoProp, JsHost, JsIn, JsOwned, JsValue, PropEnum, PropError, Style, StyleRefinement,
        TsTypes,
    },
    prelude::*,
};

/// The axis along which Stack places its children.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum StackDirection {
    /// Place children from top to bottom.
    #[default]
    Vertical,
    /// Place children along the inline axis.
    Horizontal,
}

/// Where children sit on a main or cross axis.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PropEnum)]
pub enum StackAlignment {
    /// Pack children at the start.
    Start,
    /// Center children.
    Center,
    /// Pack children at the end.
    End,
    /// Stretch children without an explicit cross-axis size.
    Stretch,
    /// Distribute free space between children on the main axis.
    Between,
    /// Distribute free space around children on the main axis.
    Around,
    /// Distribute free space equally on the main axis.
    Evenly,
}

/// Alignment along the main axis.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PropEnum)]
pub enum StackMainAlignment {
    Start,
    Center,
    End,
    Between,
    Around,
    Evenly,
}

/// Alignment along the cross axis.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PropEnum)]
pub enum StackCrossAlignment {
    Start,
    Center,
    End,
    Stretch,
}

/// How Stack starts new lines when items run out of room.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum StackWrap {
    /// Keep children on one line.
    #[default]
    #[prop(rename = "nowrap")]
    NoWrap,
    /// Start new lines in the usual cross-axis direction.
    Wrap,
    /// Start new lines in the opposite cross-axis direction.
    #[prop(rename = "wrap-reverse")]
    WrapReverse,
}

/// A numeric spacing token on the Astryx scale.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct SpacingStep(f32);

impl From<f32> for SpacingStep {
    fn from(step: f32) -> Self {
        Self(match step {
            0.0 | 0.5 | 1.0 | 1.5 | 2.0 | 3.0 | 4.0 | 5.0 | 6.0 | 8.0 | 10.0 => step,
            _ => 0.0,
        })
    }
}

impl JsValue for SpacingStep {
    fn ts_type(types: &mut TsTypes) -> String {
        types.declare("SpacingStep", |_| {
            "export type SpacingStep = 0 | 0.5 | 1 | 1.5 | 2 | 3 | 4 | 5 | 6 | 8 | 10;".into()
        })
    }

    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        f32::from_js(value).map(Self::from)
    }

    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        self.0.to_js(host)
    }
}

#[doc(hidden)]
pub struct OptionalSpacingStep;

impl IntoProp<Option<SpacingStep>, OptionalSpacingStep> for f32 {
    fn into_prop(self) -> Reactive<Option<SpacingStep>> {
        Reactive::Static(Some(self.into()))
    }
}

/// The Stack root's HTML element on the web platform.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum StackTag {
    #[default]
    Div,
    Web(WebElement),
}

impl From<WebElement> for StackTag {
    fn from(tag: WebElement) -> Self {
        Self::Web(tag)
    }
}

impl JsValue for StackTag {
    fn ts_type(types: &mut TsTypes) -> String {
        types.declare("StackTag", |types| {
            format!(
                "export type StackTag = \"div\" | {};",
                WebElement::ts_type(types)
            )
        })
    }

    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        if value.as_string().as_deref() == Some("div") {
            return Ok(Self::Div);
        }
        WebElement::from_js(value).map(Self::Web)
    }

    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        match self {
            Self::Div => SharedString::new_static("div").to_js(host),
            Self::Web(tag) => tag.to_js(host),
        }
    }
}

fn stack_tag<T: Interactive>(element: T, tag: StackTag) -> T {
    match tag {
        StackTag::Div => element,
        StackTag::Web(tag) => element.web_element(tag),
    }
}

/// Layout and content shared by both Stack entry points.
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct StackProps {
    /// Layout direction. Defaults to vertical.
    #[prop(default)]
    pub direction: Prop<StackDirection>,
    /// Space between children and lines. One spacing step is four points.
    #[prop(default)]
    pub gap: Prop<SpacingStep>,
    /// Cross-axis alignment: start, center, end or stretch (default).
    pub align: Prop<Option<StackCrossAlignment>>,
    /// Main-axis alignment: start (default), center, end, between, around or evenly.
    pub justify: Prop<Option<StackMainAlignment>>,
    /// Inline-axis alignment. Overrides align or justify on that axis.
    pub h_align: Prop<Option<StackAlignment>>,
    /// Block-axis alignment. Overrides align or justify on that axis.
    pub v_align: Prop<Option<StackAlignment>>,
    /// Line wrapping. Defaults to nowrap.
    #[prop(default)]
    pub wrap: Prop<StackWrap>,
    /// Inner spacing on all sides, in spacing steps.
    pub padding: Prop<Option<SpacingStep>>,
    /// Inner spacing on the inline axis, overriding padding.
    pub padding_inline: Prop<Option<SpacingStep>>,
    /// Inner spacing on the block axis, overriding padding.
    pub padding_block: Prop<Option<SpacingStep>>,
    /// Inner spacing at the leading edge, overriding paddingInline.
    pub padding_inline_start: Prop<Option<SpacingStep>>,
    /// Inner spacing at the trailing edge, overriding paddingInline.
    pub padding_inline_end: Prop<Option<SpacingStep>>,
    /// Inner spacing at the top edge, overriding paddingBlock.
    pub padding_block_start: Prop<Option<SpacingStep>>,
    /// Inner spacing at the bottom edge, overriding paddingBlock.
    pub padding_block_end: Prop<Option<SpacingStep>>,
    /// Container width in points or as a percentage of the parent.
    pub width: Prop<Option<DefiniteLength>>,
    /// Container height in points or as a percentage of the parent.
    pub height: Prop<Option<DefiniteLength>>,
    /// Upper bound on the container width.
    pub max_width: Prop<Option<DefiniteLength>>,
    /// Lower bound on the container height.
    pub min_height: Prop<Option<DefiniteLength>>,
    /// Scroll overflowing content along the stack direction. Off by default. Set when mounting.
    #[prop(default)]
    pub is_scrollable: Prop<bool>,
    /// Native accessible name. Scrollable views default to Content.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Initial HTML root tag on the web. Defaults to div.
    #[prop(default, rename = "as")]
    pub tag: Prop<StackTag>,
    /// Content arranged in source order.
    pub children: Prop<Children>,
}

/// Arrange children in a row or column while keeping their focus order and semantics.
#[component]
pub fn Stack(props: StackProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    dynamic(move || {
        let tag = props.tag.get_untracked();
        if !props.is_scrollable.get_untracked() {
            return stack_tag(stack_content(props, true), tag)
                .optional_label(props.accessibility_label)
                .into_element();
        }

        let axis = match props.direction.get_untracked() {
            StackDirection::Horizontal => ScrollableAreaAxis::Inline,
            StackDirection::Vertical => ScrollableAreaAxis::Block,
        };
        stack_tag(overflow_viewport(axis, stack_content(props, false)), tag)
            .style_with(move |style| stack_size(style, &props))
            .role(AccessibilityRole::Group)
            .label(move || scroll_label(props.accessibility_label))
            .into_element()
    })
}

fn stack_content(props: StackProps, apply_size: bool) -> View {
    let StackProps { wrap, children, .. } = props;
    view()
        .style_with(move |style| {
            let style = layout(style, &props);
            if apply_size {
                stack_size(style, &props)
            } else {
                style
            }
        })
        .state_inline_style(move || {
            let key = StyleKey::FlexWrap;
            let value = key
                .parse_value(StyleValue::Str(wrap.get().js_name()))
                .expect("StackWrap names are NSH flexWrap values");
            Style::default().with(key, value)
        })
        .child(children)
}

fn layout(mut style: StyleRefinement, props: &StackProps) -> StyleRefinement {
    let padding = props.padding.get().unwrap_or_default();
    let inline = props.padding_inline.get().unwrap_or(padding);
    let block = props.padding_block.get().unwrap_or(padding);
    style = style
        .flex()
        .gap(spacing(props.gap.get()))
        .ps(spacing(props.padding_inline_start.get().unwrap_or(inline)))
        .pe(spacing(props.padding_inline_end.get().unwrap_or(inline)))
        .pt(spacing(props.padding_block_start.get().unwrap_or(block)))
        .pb(spacing(props.padding_block_end.get().unwrap_or(block)));

    let (main, cross) = match props.direction.get() {
        StackDirection::Horizontal => {
            style = style.flex_row();
            (props.h_align.get(), props.v_align.get())
        }
        StackDirection::Vertical => {
            style = style.flex_col();
            (props.v_align.get(), props.h_align.get())
        }
    };
    style = match main.or_else(|| {
        props.justify.get().map(|value| match value {
            StackMainAlignment::Start => StackAlignment::Start,
            StackMainAlignment::Center => StackAlignment::Center,
            StackMainAlignment::End => StackAlignment::End,
            StackMainAlignment::Between => StackAlignment::Between,
            StackMainAlignment::Around => StackAlignment::Around,
            StackMainAlignment::Evenly => StackAlignment::Evenly,
        })
    }) {
        Some(StackAlignment::Center) => style.justify_center(),
        Some(StackAlignment::End) => style.justify_end(),
        Some(StackAlignment::Between) => style.justify_between(),
        Some(StackAlignment::Around) => style.justify_around(),
        Some(StackAlignment::Evenly) => style.justify_evenly(),
        Some(StackAlignment::Start | StackAlignment::Stretch) | None => style.justify_start(),
    };
    style = match cross.or_else(|| {
        props.align.get().map(|value| match value {
            StackCrossAlignment::Start => StackAlignment::Start,
            StackCrossAlignment::Center => StackAlignment::Center,
            StackCrossAlignment::End => StackAlignment::End,
            StackCrossAlignment::Stretch => StackAlignment::Stretch,
        })
    }) {
        Some(StackAlignment::Start) => style.items_start(),
        Some(StackAlignment::Center) => style.items_center(),
        Some(StackAlignment::End) => style.items_end(),
        Some(
            StackAlignment::Stretch
            | StackAlignment::Between
            | StackAlignment::Around
            | StackAlignment::Evenly,
        )
        | None => style.items_stretch(),
    };

    style
}

fn stack_size(mut style: StyleRefinement, props: &StackProps) -> StyleRefinement {
    if let Some(width) = props.width.get() {
        style = style.w(width);
    }
    if let Some(height) = props.height.get() {
        style = style.h(height);
    }
    if let Some(max_width) = props.max_width.get() {
        style = style.max_w(max_width);
    }
    if let Some(min_height) = props.min_height.get() {
        style = style.min_h(min_height);
    }
    style
}

fn spacing(step: SpacingStep) -> Points {
    px(step.0 * 4.0)
}

/// Flex sizing behavior for a StackItem.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum StackItemSize {
    #[default]
    Static,
    Fill,
}

#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct StackItemProps {
    /// Use intrinsic size by default, or grow into available space.
    #[prop(default)]
    pub size: Prop<StackItemSize>,
    /// Override the parent Stack's cross-axis alignment for this child.
    pub cross_align_self: Prop<Option<StackCrossAlignment>>,
    /// Scroll overflowing item content vertically. Off by default. Set when mounting.
    #[prop(default)]
    pub is_scrollable: Prop<bool>,
    /// Native accessible name. Scrollable views default to Content.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Initial HTML root tag on the web. Defaults to div.
    #[prop(default, rename = "as")]
    pub tag: Prop<StackTag>,
    /// Content rendered inside the item.
    pub children: Prop<Children>,
}

/// Size or align an individual child of a Stack.
#[component]
pub fn StackItem(props: StackItemProps) -> impl IntoElement {
    dynamic(move || {
        let tag = props.tag.get_untracked();
        if props.is_scrollable.get_untracked() {
            stack_tag(
                overflow_viewport(ScrollableAreaAxis::Block, view().child(props.children)),
                tag,
            )
            .style_with(move |style| item_layout(style, &props))
            .role(AccessibilityRole::Group)
            .label(move || scroll_label(props.accessibility_label))
            .into_element()
        } else {
            stack_tag(view(), tag)
                .flex_col()
                .optional_label(props.accessibility_label)
                .style_with(move |style| item_layout(style, &props))
                .child(props.children)
                .into_element()
        }
    })
}

fn item_layout(style: StyleRefinement, props: &StackItemProps) -> StyleRefinement {
    let style = style.min_w(px(0.)).min_h(px(0.));
    let style = match props.size.get() {
        StackItemSize::Static => style.flex_none(),
        StackItemSize::Fill => style.flex_grow(1.).flex_shrink(1.),
    };
    match props.cross_align_self.get() {
        Some(StackCrossAlignment::Start) => style.self_start(),
        Some(StackCrossAlignment::Center) => style.self_center(),
        Some(StackCrossAlignment::End) => style.self_end(),
        Some(StackCrossAlignment::Stretch) => style.self_stretch(),
        None => style,
    }
}

fn scroll_label(label: Prop<Option<SharedString>>) -> SharedString {
    label
        .get()
        .unwrap_or_else(|| SharedString::new_static("Content"))
}
