use super::{
    chat::slot,
    list::provide_list_padding,
    scrollable_area::{ContainerPadding, direct_overflow_viewport, provide_container_padding},
    theme_variant::theme_variant,
};
use crate::{ButtonElevation, CodeBlockLength, NodeContent, SpacingStep, theme};
use nsh_core::{element::StyleRefinement, prelude::*};

theme_variant!(
    CardVariant,
    CardVariantMap,
    Default,
    Default = "default",
    Transparent = "transparent",
    Muted = "muted",
    Blue = "blue",
    Cyan = "cyan",
    Gray = "gray",
    Green = "green",
    Orange = "orange",
    Pink = "pink",
    Purple = "purple",
    Red = "red",
    Teal = "teal",
    Yellow = "yellow"
);

impl CardVariant {
    fn fill(&self) -> AdaptiveColor {
        match self {
            Self::Default => theme::adaptive(
                "astryx-background-card",
                AdaptiveColor::rgb(0xffffff, 0x1b1b1b),
            ),
            Self::Transparent => AdaptiveColor::rgb(0, 0).opacity(0.),
            Self::Muted => theme::adaptive(
                "astryx-background-muted",
                AdaptiveColor::rgb(0xf1f1f1, 0x1b1b1b),
            ),
            Self::Gray => theme::adaptive(
                "astryx-background-gray",
                AdaptiveColor::rgb(0xe2e2e2, 0x303030),
            ),
            Self::Custom(name) => {
                theme::adaptive(&format!("astryx-background-{name}"), theme::surface())
            }
            Self::Blue => theme::adaptive(
                "astryx-background-blue",
                AdaptiveColor::rgb(0xb9d7ff, 0x253c5a),
            ),
            Self::Cyan => theme::adaptive(
                "astryx-background-cyan",
                AdaptiveColor::rgb(0x9ae2f4, 0x274046),
            ),
            Self::Green => theme::adaptive(
                "astryx-background-green",
                AdaptiveColor::rgb(0xbce0bb, 0x2b422b),
            ),
            Self::Orange => theme::adaptive(
                "astryx-background-orange",
                AdaptiveColor::rgb(0xffc7a1, 0x503424),
            ),
            Self::Pink => theme::adaptive(
                "astryx-background-pink",
                AdaptiveColor::rgb(0xffc0d7, 0x572b3d),
            ),
            Self::Purple => theme::adaptive(
                "astryx-background-purple",
                AdaptiveColor::rgb(0xf7d5ff, 0x4a2f51),
            ),
            Self::Red => theme::adaptive(
                "astryx-background-red",
                AdaptiveColor::rgb(0xffc4be, 0x5b2b28),
            ),
            Self::Teal => theme::adaptive(
                "astryx-background-teal",
                AdaptiveColor::rgb(0xa9e2d6, 0x28413c),
            ),
            Self::Yellow => theme::adaptive(
                "astryx-background-yellow",
                AdaptiveColor::rgb(0xfae19e, 0x453a1c),
            ),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Props)]
pub struct CardProps {
    pub width: Prop<Option<CodeBlockLength>>,
    pub height: Prop<Option<CodeBlockLength>>,
    pub max_width: Prop<Option<CodeBlockLength>>,
    pub min_height: Prop<Option<CodeBlockLength>>,
    pub children: Prop<Option<NodeContent>>,
    pub padding: Prop<Option<SpacingStep>>,
    #[prop(default)]
    pub variant: Prop<CardVariant>,
    #[prop(default)]
    pub elevation: Prop<ButtonElevation>,
}

pub(super) fn container_size(
    mut style: StyleRefinement,
    width: Prop<Option<CodeBlockLength>>,
    height: Prop<Option<CodeBlockLength>>,
    max_width: Prop<Option<CodeBlockLength>>,
    min_height: Prop<Option<CodeBlockLength>>,
) -> StyleRefinement {
    if let Some(length) = width.get().and_then(|v| v.length()) {
        style = style.w(length);
    }
    if let Some(length) = height.get().and_then(|v| v.length()) {
        style = style.h(length);
    }
    if let Some(length) = max_width.get().and_then(|v| v.length()) {
        style = style.max_w(length);
    }
    if let Some(length) = min_height.get().and_then(|v| v.length()) {
        style = style.min_h(length);
    }
    style
}

#[component]
pub fn Card(props: CardProps, cx: Scope<NoEvent>) -> impl IntoElement {
    super::app_shell::reset_app_shell_top_nav_slot();
    let scroll_ref = element_ref();
    let content_ref = element_ref();
    let layout_tick = signal(0_u64);
    let scroll_content_height = signal(0_f32);
    let (root, padding) = card_surface(
        props.padding,
        props.variant,
        props.elevation,
        props.children,
        content_ref,
        layout_tick,
        scroll_content_height,
        false,
    );
    let fixed = computed(move || props.height.get().and_then(|v| v.length()).is_some());
    effect(move || {
        if !fixed.get() {
            scroll_content_height.set(0.);
        }
    });
    root.style_with(move |s| {
        container_size(
            s,
            props.width,
            props.height,
            props.max_width,
            props.min_height,
        )
    })
    .child(dynamic(move || {
        if fixed.get() {
            direct_overflow_viewport(scroll_ref, scroll_content_height, layout_tick)
                .min_h(px(0.))
                .flex_auto()
                .child(
                    view()
                        .element_ref(&content_ref)
                        .on_layout(move |_: &Bounds<Points>| layout_tick.update(|n| *n += 1))
                        .h(relative(1.))
                        .min_h(px(0.))
                        .flex_shrink_0()
                        .ps(move || padding.inline_start.get())
                        .pe(move || padding.inline_end.get())
                        .pt(move || padding.effective_block_start.get())
                        .pb(move || padding.effective_block_end.get())
                        .child(slot(props.children, cx.__host(), "children")),
                )
                .into_element()
        } else {
            view()
                .element_ref(&content_ref)
                .on_layout(move |_: &Bounds<Points>| layout_tick.update(|n| *n += 1))
                .ps(move || padding.inline_start.get())
                .pe(move || padding.inline_end.get())
                .pt(move || padding.effective_block_start.get())
                .pb(move || padding.effective_block_end.get())
                .flex_grow(1.)
                .child(slot(props.children, cx.__host(), "children"))
                .into_element()
        }
    }))
}

#[allow(clippy::too_many_arguments)]
pub(super) fn card_surface(
    padding: Prop<Option<SpacingStep>>,
    variant: Prop<CardVariant>,
    elevation: Prop<ButtonElevation>,
    children: Prop<Option<NodeContent>>,
    host_ref: ElementRef,
    layout_tick: Signal<u64>,
    scroll_content_height: Signal<f32>,
    host_has_border: bool,
) -> (View, ContainerPadding) {
    theme::bind_surface_foreground_boundary(move || variant.get() == CardVariant::Transparent);
    let pad = computed(move || {
        let inset = padding.get().map_or_else(
            || {
                nsh_core::element::tokens()
                    .number("astryx-card-padding")
                    .unwrap_or(12.)
            },
            |p| p.points().0,
        );
        px(if variant.get() == CardVariant::Default {
            (inset - 1.).max(0.)
        } else {
            inset
        })
    });
    let border = computed(move || {
        if host_has_border && variant.get() == CardVariant::Default {
            px(1.)
        } else {
            px(0.)
        }
    });
    let container_padding = ContainerPadding::new(
        pad,
        pad,
        pad,
        pad,
        border,
        border,
        children,
        host_ref,
        layout_tick,
        scroll_content_height,
    );
    provide_container_padding(container_padding);
    provide_list_padding(move || pad.get(), move || pad.get());
    let root = view()
        .min_w(px(0.))
        .rounded(px(12.))
        .overflow_hidden()
        .bg(move || variant.get().fill())
        .style_with(move |s| {
            let s = if variant.get() != CardVariant::Transparent
                || !theme::inherits_surface_foreground()
            {
                s.text_color(theme::foreground())
            } else {
                s
            };
            let s = elevation.get().style(s);
            if variant.get() == CardVariant::Default {
                s.border_1().border_color(theme::border())
            } else {
                s
            }
        });
    (root, container_padding)
}
