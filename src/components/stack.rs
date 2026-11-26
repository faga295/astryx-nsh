//! Astryx flex layout for Rust and TSX.

use nsh_core::{
    StyleKey, StyleValue,
    element::{PropEnum, Style, StyleRefinement},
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

/// Layout and content shared by both Stack entry points.
#[derive(Debug, Clone, PartialEq, Props)]
pub struct StackProps {
    /// Layout direction. Defaults to vertical.
    #[prop(default)]
    pub direction: Prop<StackDirection>,
    /// Space between children and lines. One spacing step is four points.
    #[prop(default)]
    pub gap: Prop<f32>,
    /// Cross-axis alignment: start, center, end or stretch (default).
    pub align: Prop<Option<StackAlignment>>,
    /// Main-axis alignment: start (default), center, end, between, around or evenly.
    pub justify: Prop<Option<StackAlignment>>,
    /// Inline-axis alignment. Overrides align or justify on that axis.
    pub h_align: Prop<Option<StackAlignment>>,
    /// Block-axis alignment. Overrides align or justify on that axis.
    pub v_align: Prop<Option<StackAlignment>>,
    /// Line wrapping. Defaults to nowrap.
    #[prop(default)]
    pub wrap: Prop<StackWrap>,
    /// Inner spacing on all sides, in spacing steps.
    pub padding: Prop<Option<f32>>,
    /// Inner spacing on the inline axis, overriding padding.
    pub padding_inline: Prop<Option<f32>>,
    /// Inner spacing on the block axis, overriding padding.
    pub padding_block: Prop<Option<f32>>,
    /// Inner spacing at the leading edge, overriding paddingInline.
    pub padding_inline_start: Prop<Option<f32>>,
    /// Inner spacing at the trailing edge, overriding paddingInline.
    pub padding_inline_end: Prop<Option<f32>>,
    /// Inner spacing at the top edge, overriding paddingBlock.
    pub padding_block_start: Prop<Option<f32>>,
    /// Inner spacing at the bottom edge, overriding paddingBlock.
    pub padding_block_end: Prop<Option<f32>>,
    /// Container width in points or as a percentage of the parent.
    pub width: Prop<Option<DefiniteLength>>,
    /// Container height in points or as a percentage of the parent.
    pub height: Prop<Option<DefiniteLength>>,
    /// Upper bound on the container width.
    pub max_width: Prop<Option<DefiniteLength>>,
    /// Lower bound on the container height.
    pub min_height: Prop<Option<DefiniteLength>>,
    /// Content arranged in source order.
    pub children: Prop<Children>,
}

/// Arrange children in a row or column while keeping their focus order and semantics.
#[component]
pub fn Stack(props: StackProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let StackProps { wrap, children, .. } = props;
    view()
        .style_with(move |style| layout(style, &props))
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
    style = match main.or_else(|| props.justify.get()) {
        Some(StackAlignment::Center) => style.justify_center(),
        Some(StackAlignment::End) => style.justify_end(),
        Some(StackAlignment::Between) => style.justify_between(),
        Some(StackAlignment::Around) => style.justify_around(),
        Some(StackAlignment::Evenly) => style.justify_evenly(),
        Some(StackAlignment::Start | StackAlignment::Stretch) | None => style.justify_start(),
    };
    style = match cross.or_else(|| props.align.get()) {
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

fn spacing(step: f32) -> Points {
    let points = step * 4.0;
    px(if points.is_finite() {
        points.max(0.0)
    } else {
        0.0
    })
}
