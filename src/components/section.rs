use super::{
    card::container_size,
    chat::slot,
    list::{ListContainerPadding, provide_list_padding},
    scrollable_area::{BleedHost, ContainerPadding, block_bleed_class},
    theme_variant::theme_variant,
};
use crate::{CodeBlockLength, NodeContent, SpacingStep, theme};
use nsh_core::prelude::*;

theme_variant!(
    SectionVariant,
    SectionVariantMap,
    Section,
    Section = "section",
    Transparent = "transparent",
    Muted = "muted"
);
impl SectionVariant {
    pub(super) fn fill(&self) -> AdaptiveColor {
        match self {
            Self::Section => theme::surface(),
            Self::Transparent => AdaptiveColor::rgb(0, 0).opacity(0.),
            Self::Muted => theme::adaptive(
                "astryx-background-muted",
                AdaptiveColor::rgb(0xf1f1f1, 0x1b1b1b),
            ),
            Self::Custom(name) => {
                theme::adaptive(&format!("astryx-section-{name}"), theme::surface())
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PropEnum)]
pub enum SectionEdge {
    Top,
    Bottom,
    Start,
    End,
}

#[derive(Clone, Debug, PartialEq, Props)]
pub struct SectionProps {
    pub width: Prop<Option<CodeBlockLength>>,
    pub height: Prop<Option<CodeBlockLength>>,
    pub max_width: Prop<Option<CodeBlockLength>>,
    pub min_height: Prop<Option<CodeBlockLength>>,
    pub children: Prop<Option<NodeContent>>,
    pub padding: Prop<Option<SpacingStep>>,
    pub padding_inline: Prop<Option<SpacingStep>>,
    pub padding_block: Prop<Option<SpacingStep>>,
    pub padding_inline_start: Prop<Option<SpacingStep>>,
    pub padding_inline_end: Prop<Option<SpacingStep>>,
    pub padding_block_start: Prop<Option<SpacingStep>>,
    pub padding_block_end: Prop<Option<SpacingStep>>,
    #[prop(default)]
    pub variant: Prop<SectionVariant>,
    #[prop(default)]
    pub dividers: Prop<Vec<SectionEdge>>,
}

#[component]
pub fn Section(props: SectionProps, cx: Scope<NoEvent>) -> impl IntoElement {
    theme::bind_surface_foreground_boundary(move || props.variant.get() == SectionVariant::Transparent);
    let outer_inline = use_context::<ListContainerPadding>();
    let outer = use_context::<ContainerPadding>();
    let bleed_host = use_context::<Option<BleedHost>>()
        .flatten()
        .map_or(cx.__host(), |h| h.0);
    provide_context(None::<BleedHost>);
    let edge = move |side: Prop<Option<SpacingStep>>, axis: Prop<Option<SpacingStep>>| {
        computed(move || {
            side.get()
                .or_else(|| axis.get())
                .or_else(|| props.padding.get())
                .map_or_else(
                    || {
                        px(nsh_core::element::tokens()
                            .number("astryx-section-padding")
                            .unwrap_or(16.))
                    },
                    SpacingStep::points,
                )
        })
    };
    let p = ContainerPadding {
        inline_start: edge(props.padding_inline_start, props.padding_inline),
        inline_end: edge(props.padding_inline_end, props.padding_inline),
        block_start: edge(props.padding_block_start, props.padding_block),
        block_end: edge(props.padding_block_end, props.padding_block),
        children: Some(props.children),
    };
    provide_context(p);
    provide_list_padding(move || p.inline_start.get(), move || p.inline_end.get());
    view()
        .ps(move || p.inline_start.get())
        .pe(move || p.inline_end.get())
        .pt(move || p.block_start.get())
        .pb(move || p.block_end.get())
        .ms(move || outer_inline.map_or(px(0.), |p| -p.inline(true)))
        .me(move || outer_inline.map_or(px(0.), |p| -p.inline(false)))
        .app_class(move || block_bleed_class(outer, bleed_host))
        .bg(move || props.variant.get().fill())
        .style_with(move |s| {
            let s = if props.variant.get() != SectionVariant::Transparent
                || !theme::inherits_surface_foreground()
            {
                s.text_color(theme::foreground())
            } else {
                s
            };
            let mut s = container_size(
                s,
                props.width,
                props.height,
                props.max_width,
                props.min_height,
            )
            .border_color(theme::border());
            for edge in props.dividers.get() {
                s = match edge {
                    SectionEdge::Top => s.border_t_1(),
                    SectionEdge::Bottom => s.border_b_1(),
                    SectionEdge::Start => s.border_s(px(1.)),
                    SectionEdge::End => s.border_e(px(1.)),
                };
            }
            s
        })
        .child(slot(props.children, cx.__host(), "children"))
}
