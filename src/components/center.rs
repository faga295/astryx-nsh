//! Flex centering container along one or both axes.
use super::list::{ListContainerPadding, provide_list_padding};
use super::scrollable_area::{provide_container_bleed_allowed, use_container_bleed_allowed};
use crate::{NodeContent, SpacingStep};
use nsh_core::prelude::*;

/// Which flex axes Center aligns its children along.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CenterAxis {
    #[default]
    Both,
    Horizontal,
    Vertical,
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct CenterProps {
    /// Center on both axes (default), horizontal only, or vertical only.
    #[prop(default)]
    pub axis: Prop<CenterAxis>,
    /// Container width in points or as a percentage of the parent.
    pub width: Prop<Option<DefiniteLength>>,
    /// Container height in points or as a percentage of the parent.
    pub height: Prop<Option<DefiniteLength>>,
    /// Upper bound on the container width.
    pub max_width: Prop<Option<DefiniteLength>>,
    /// Lower bound on the container height.
    pub min_height: Prop<Option<DefiniteLength>>,
    /// Inner padding on all sides, using the spacing scale.
    pub padding: Prop<Option<SpacingStep>>,
    /// Logical inline-axis padding, overriding padding on inline edges.
    pub padding_inline: Prop<Option<SpacingStep>>,
    /// Logical inline-start padding, overriding paddingInline and padding.
    pub padding_inline_start: Prop<Option<SpacingStep>>,
    /// Logical inline-end padding, overriding paddingInline and padding.
    pub padding_inline_end: Prop<Option<SpacingStep>>,
    /// Logical block-axis padding, overriding padding on block edges.
    pub padding_block: Prop<Option<SpacingStep>>,
    /// Logical block-start padding, overriding paddingBlock and padding.
    pub padding_block_start: Prop<Option<SpacingStep>>,
    /// Logical block-end padding, overriding paddingBlock and padding.
    pub padding_block_end: Prop<Option<SpacingStep>>,
    /// Shrink-wrap the container to its content width like inline-flex.
    #[prop(default)]
    pub is_inline: Prop<bool>,
    /// Content centered inside the container.
    #[prop(default)]
    pub children: Prop<NodeContent>,
}

/// Center children along one or both flex axes.
#[component]
pub fn Center(props: CenterProps, cx: Scope<NoEvent>) -> impl IntoElement {
    let host = cx.__host();
    let padding = props.padding;
    let padding_inline = props.padding_inline;
    let padding_block = props.padding_block;
    let padding_inline_start = props.padding_inline_start;
    let padding_inline_end = props.padding_inline_end;
    let padding_block_start = props.padding_block_start;
    let padding_block_end = props.padding_block_end;
    let pad_start = move || {
        let general = padding.get();
        let inline = padding_inline.get().or(general);
        padding_inline_start.get().or(inline)
    };
    let pad_end = move || {
        let general = padding.get();
        let inline = padding_inline.get().or(general);
        padding_inline_end.get().or(inline)
    };
    let pad_block_start = move || {
        let general = padding.get();
        let block = padding_block.get().or(general);
        padding_block_start.get().or(block)
    };
    let pad_block_end = move || {
        let general = padding.get();
        let block = padding_block.get().or(general);
        padding_block_end.get().or(block)
    };
    let outer_inline = use_context::<ListContainerPadding>();
    let outer_allow_bleed = use_container_bleed_allowed();
    provide_list_padding(
        move || {
            if pad_start().is_some_and(|step| step.points().0 != 0.) {
                px(0.)
            } else {
                outer_inline.map_or(px(0.), |p| p.inline(true))
            }
        },
        move || {
            if pad_end().is_some_and(|step| step.points().0 != 0.) {
                px(0.)
            } else {
                outer_inline.map_or(px(0.), |p| p.inline(false))
            }
        },
    );
    provide_container_bleed_allowed(computed(move || {
        outer_allow_bleed.get()
            && !pad_block_start().is_some_and(|step| step.points().0 != 0.)
            && !pad_block_end().is_some_and(|step| step.points().0 != 0.)
    }));
    view()
        .style_with(move |mut style| {
            style = style.flex().flex_row();
            if props.is_inline.get() {
                style = style.self_start();
            }
            match props.axis.get() {
                CenterAxis::Both => {
                    style = style.items_center().justify_center();
                }
                CenterAxis::Horizontal => {
                    style = style.justify_center();
                }
                CenterAxis::Vertical => {
                    style = style.items_center();
                }
            }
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
            if let Some(step) = pad_start() {
                style = style.ps(step.points());
            }
            if let Some(step) = pad_end() {
                style = style.pe(step.points());
            }
            if let Some(step) = pad_block_start() {
                style = style.pt(step.points());
            }
            if let Some(step) = pad_block_end() {
                style = style.pb(step.points());
            }
            style
        })
        .child(dynamic(move || {
            props.children.get().render(host, "children")
        }))
}

impl CenterElement {
    /// Append native content without replacing earlier children.
    pub fn child(mut self, content: impl IntoElement) -> Self {
        let previous = self.__element().__props_mut().children;
        let content = NodeContent::element(content);
        self.children(move || NodeContent::List(vec![previous.get(), content.clone()]))
    }
}
