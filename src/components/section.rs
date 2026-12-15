use super::{
    card::container_size,
    chat::slot,
    list::{ListContainerPadding, provide_list_padding},
    scrollable_area::{
        ContainerPadding, provide_container_padding, use_container_block_bleed,
        use_container_padding,
    },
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

#[derive(Clone, Copy)]
struct SectionPropagatedPadding(Memo<Option<Points>>);

/// Clear propagated ancestor `Section` padding across a layout root such as `AppShell`.
pub(super) fn reset_section_propagated_padding() {
    if use_context::<SectionPropagatedPadding>().is_some() {
        provide_context(SectionPropagatedPadding(computed(|| None)));
    }
}

#[component]
pub fn Section(props: SectionProps, cx: Scope<NoEvent>) -> impl IntoElement {
    theme::bind_surface_foreground_boundary(move || {
        props.variant.get() == SectionVariant::Transparent
    });
    let outer_inline = use_context::<ListContainerPadding>();
    let outer = use_container_padding();
    let outer_propagated = use_context::<SectionPropagatedPadding>();
    let propagated = computed(move || {
        props
            .padding
            .get()
            .map(SpacingStep::points)
            .or_else(|| outer_propagated.and_then(|p| p.0.get()))
    });
    provide_context(SectionPropagatedPadding(propagated));
    let node_ref = element_ref();
    let bleed = use_container_block_bleed(outer, node_ref, || true);
    let layout_tick = signal(0_u64);
    let edge = move |side: Prop<Option<SpacingStep>>, axis: Prop<Option<SpacingStep>>| {
        computed(move || {
            side.get()
                .or_else(|| axis.get())
                .or_else(|| props.padding.get())
                .map(SpacingStep::points)
                .or_else(|| outer_propagated.and_then(|p| p.0.get()))
                .unwrap_or_else(|| {
                    px(nsh_core::element::tokens()
                        .number("astryx-section-padding")
                        .unwrap_or(12.))
                })
        })
    };
    let border_start = computed(move || {
        if props.dividers.get().contains(&SectionEdge::Top) {
            px(1.)
        } else {
            px(0.)
        }
    });
    let border_end = computed(move || {
        if props.dividers.get().contains(&SectionEdge::Bottom) {
            px(1.)
        } else {
            px(0.)
        }
    });
    let p = ContainerPadding::new(
        edge(props.padding_inline_start, props.padding_inline),
        edge(props.padding_inline_end, props.padding_inline),
        edge(props.padding_block_start, props.padding_block),
        edge(props.padding_block_end, props.padding_block),
        border_start,
        border_end,
        props.children,
        node_ref,
        layout_tick,
        signal(0.),
    );
    provide_container_padding(p);
    provide_list_padding(move || p.inline_start.get(), move || p.inline_end.get());
    view()
        .element_ref(&node_ref)
        .on_layout(move |_: &Bounds<Points>| {
            bleed.note_layout();
            layout_tick.update(|n| *n += 1);
        })
        .ps(move || p.inline_start.get())
        .pe(move || p.inline_end.get())
        .pt(move || p.effective_block_start.get())
        .pb(move || p.effective_block_end.get())
        .ms(move || outer_inline.map_or(px(0.), |p| -p.inline(true)))
        .me(move || outer_inline.map_or(px(0.), |p| -p.inline(false)))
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
