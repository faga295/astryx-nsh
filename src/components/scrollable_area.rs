use super::{chat::visible, node_content::NodeContent};
use crate::{SpacingStep, theme};
use nsh_core::{
    element::{PropEnum, watch_scroll},
    prelude::*,
};

/// The direction of the native scroll viewport.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PropEnum)]
pub enum ScrollableAreaAxis {
    /// Scroll vertically in the block direction.
    #[default]
    Block,
    /// Scroll horizontally in the inline direction.
    Inline,
}

/// The semantics of the named viewport.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PropEnum)]
pub enum ScrollableAreaRole {
    /// A group of related content.
    #[default]
    Group,
    /// A significant region users can navigate to.
    Region,
}

#[derive(Clone, Copy)]
pub(super) struct ContainerPadding {
    pub(super) inline_start: Memo<Points>,
    pub(super) inline_end: Memo<Points>,
    pub(super) block_start: Memo<Points>,
    pub(super) block_end: Memo<Points>,
    pub(super) border_start: Memo<Points>,
    pub(super) border_end: Memo<Points>,
    pub(super) single_child: Memo<bool>,
    pub(super) host_ref: ElementRef,
    pub(super) layout_tick: Signal<u64>,
    pub(super) scroll_offset_y: Signal<f32>,
    pub(super) scroll_content_height: Signal<f32>,
}

fn count_visible_children(content: &NodeContent) -> usize {
    match content {
        NodeContent::List(items) => items.iter().map(count_visible_children).sum(),
        other if visible(other) => 1,
        _ => 0,
    }
}

pub(super) fn single_visible_child(children: Prop<Option<NodeContent>>) -> Memo<bool> {
    computed(move || {
        children
            .get()
            .as_ref()
            .is_none_or(|c| count_visible_children(c) <= 1)
    })
}

pub(super) fn provide_container_padding(padding: ContainerPadding) {
    provide_context(Some(padding));
}

pub(super) fn reset_container_padding() {
    provide_context(None::<ContainerPadding>);
}

pub(super) fn use_container_padding() -> Option<ContainerPadding> {
    use_context::<Option<ContainerPadding>>().flatten()
}

#[derive(Clone, Copy)]
pub(super) struct BlockBleed {
    pub(super) mt: Memo<Points>,
    pub(super) mb: Memo<Points>,
    pub(super) child_tick: Signal<u64>,
}

impl BlockBleed {
    pub(super) fn note_layout(self) {
        self.child_tick.update(|n| *n += 1);
    }
}

/// Geometrically resolve whether a bleeding child touches the top and/or bottom
/// inner edge of its nearest padded `ContainerPadding` ancestor.
///
/// Uses the exact algebraic fixed point of `child.margin_box` relative to
/// `container.content_box` in root page coordinates, so sibling detection works
/// identically across TSX thunks, wrapper components (`Toolbar`,
/// `TableSelectionToolbar`, `Stack`), Rust-native children, and scroll views.
pub(super) fn use_container_block_bleed(
    outer: Option<ContainerPadding>,
    child_ref: ElementRef,
    enabled: impl Fn() -> bool + Copy + 'static,
) -> BlockBleed {
    let initial = outer.is_some_and(|p| p.single_child.get_untracked() && untracked(enabled));
    let edges = signal((initial, initial));
    let child_tick = signal(0_u64);
    let generation = signal(0_u64);

    if let Some(outer) = outer {
        effect(move || {
            let active = enabled();
            let _ = outer.layout_tick.get();
            let _ = child_tick.get();
            let _ = outer.block_start.get();
            let _ = outer.block_end.get();
            let _ = outer.border_start.get();
            let _ = outer.border_end.get();

            let token = generation.get_untracked() + 1;
            generation.set(token);
            if !active {
                if edges.get_untracked() != (false, false) {
                    edges.set((false, false));
                }
                return;
            }
            let container_measure = outer.host_ref.measure();
            let child_measure = child_ref.measure();
            spawn(async move {
                let Some(container) = container_measure.await else {
                    return;
                };
                let Some(child) = child_measure.await else {
                    return;
                };
                if generation.get_untracked() != token {
                    return;
                }
                let (was_top, was_bottom) = edges.get_untracked();
                let pad_top = outer.block_start.get_untracked().0;
                let pad_bottom = outer.block_end.get_untracked().0;
                let border_top = outer.border_start.get_untracked().0;
                let border_bottom = outer.border_end.get_untracked().0;
                let scroll_y = outer.scroll_offset_y.get_untracked();
                let container_h = outer
                    .scroll_content_height
                    .get_untracked()
                    .max(container.frame.size.height.0);
                let child_h = child.frame.size.height.0;
                let next = if child_h <= 0.0 || container_h <= 0.0 {
                    (false, false)
                } else {
                    let m_top = if was_top { -pad_top } else { 0.0 };
                    let m_bottom = if was_bottom { -pad_bottom } else { 0.0 };
                    let rel_top = (child.page.y.0 - container.page.y.0) + scroll_y;
                    let inner_top = border_top + pad_top;
                    let inner_h = (container_h - inner_top - border_bottom - pad_bottom).max(0.0);
                    let height_above = (rel_top - m_top) - inner_top;
                    let effective_bottom = (rel_top + child_h + m_bottom) - inner_top;
                    let height_below = inner_h
                        - if was_bottom {
                            effective_bottom.max(0.0)
                        } else {
                            effective_bottom
                        };
                    (
                        pad_top > 0.0 && height_above <= 1.0,
                        pad_bottom > 0.0 && height_below <= 1.0,
                    )
                };
                if next != (was_top, was_bottom) {
                    edges.set(next);
                }
            });
        });
    }

    let mt = computed(move || {
        outer
            .filter(|_| enabled() && edges.get().0)
            .map_or(px(0.), |p| -p.block_start.get())
    });
    let mb = computed(move || {
        outer
            .filter(|_| enabled() && edges.get().1)
            .map_or(px(0.), |p| -p.block_end.get())
    });
    BlockBleed { mt, mb, child_tick }
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct ScrollableAreaProps {
    /// An accessible name that describes the scrollable content.
    pub label: Prop<SharedString>,
    /// Scroll direction, vertical by default. Changing it creates a new viewport.
    #[prop(default)]
    pub axis: Prop<ScrollableAreaAxis>,
    /// Use a region for content that belongs in landmark navigation.
    #[prop(default)]
    pub role: Prop<ScrollableAreaRole>,
    /// The viewport's width in points, or let the parent layout size it.
    pub width: Prop<Option<DefiniteLength>>,
    /// The viewport's height in points, or let the parent layout size it.
    pub height: Prop<Option<DefiniteLength>>,
    /// Maximum viewport width in points.
    pub max_width: Prop<Option<DefiniteLength>>,
    /// Minimum viewport height in points.
    pub min_height: Prop<Option<DefiniteLength>>,
    /// Content inset on the Astryx spacing scale (one step is four points).
    #[prop(default)]
    pub padding: Prop<SpacingStep>,
    /// Inline-axis padding overrides padding.
    pub padding_inline: Prop<Option<SpacingStep>>,
    /// Block-axis padding overrides padding.
    pub padding_block: Prop<Option<SpacingStep>>,
    /// Inline-start padding, taking precedence over axis and all padding.
    pub padding_inline_start: Prop<Option<SpacingStep>>,
    /// Inline-end padding, taking precedence over axis and all padding.
    pub padding_inline_end: Prop<Option<SpacingStep>>,
    /// Block-start padding, taking precedence over axis and all padding.
    pub padding_block_start: Prop<Option<SpacingStep>>,
    /// Block-end padding, taking precedence over axis and all padding.
    pub padding_block_end: Prop<Option<SpacingStep>>,
    /// Escape the nearest Astryx container's padding, including block edges
    /// only when this viewport is the first or last child.
    #[prop(default)]
    pub is_full_bleed: Prop<bool>,
    /// Content laid out inside the viewport.
    pub children: Prop<Option<NodeContent>>,
}

/// A named native viewport that takes keyboard focus when its content overflows.
#[component]
pub fn ScrollableArea(props: ScrollableAreaProps, cx: Scope<NoEvent>) -> impl IntoElement {
    let inherited = use_container_padding();
    let content_ref = element_ref();
    let layout_tick = signal(0_u64);
    let zero_border = computed(|| px(0.));
    let padding = ContainerPadding {
        inline_start: computed(move || {
            props
                .padding_inline_start
                .get()
                .or_else(|| props.padding_inline.get())
                .unwrap_or_else(|| props.padding.get())
                .points()
        }),
        inline_end: computed(move || {
            props
                .padding_inline_end
                .get()
                .or_else(|| props.padding_inline.get())
                .unwrap_or_else(|| props.padding.get())
                .points()
        }),
        block_start: computed(move || {
            props
                .padding_block_start
                .get()
                .or_else(|| props.padding_block.get())
                .unwrap_or_else(|| props.padding.get())
                .points()
        }),
        block_end: computed(move || {
            props
                .padding_block_end
                .get()
                .or_else(|| props.padding_block.get())
                .unwrap_or_else(|| props.padding.get())
                .points()
        }),
        border_start: zero_border,
        border_end: zero_border,
        single_child: single_visible_child(props.children),
        host_ref: content_ref,
        layout_tick,
        scroll_offset_y: signal(0.),
        scroll_content_height: signal(0.),
    };
    effect(move || {
        let _ = props.children.get();
        layout_tick.update(|n| *n += 1);
    });
    provide_container_padding(padding);
    super::list::provide_list_padding(
        move || padding.inline_start.get(),
        move || padding.inline_end.get(),
    );
    let bleed_ref = element_ref();
    let bleed = use_container_block_bleed(inherited, bleed_ref, move || props.is_full_bleed.get());
    dynamic(move || {
        viewport(
            &props,
            props.axis.get(),
            inherited,
            bleed_ref,
            bleed,
            content_ref,
            layout_tick,
            cx.__host(),
        )
    })
}

#[allow(clippy::too_many_arguments)]
fn viewport(
    props: &ScrollableAreaProps,
    axis: ScrollableAreaAxis,
    inherited: Option<ContainerPadding>,
    bleed_ref: ElementRef,
    bleed: BlockBleed,
    content_ref: ElementRef,
    layout_tick: Signal<u64>,
    host: nsh_core::NodeId,
) -> Scroll {
    let ScrollableAreaProps {
        label,
        role,
        width,
        height,
        max_width,
        min_height,
        padding,
        padding_inline,
        padding_block,
        padding_inline_start,
        padding_inline_end,
        padding_block_start,
        padding_block_end,
        is_full_bleed,
        children,
        ..
    } = *props;
    overflow_viewport(
        axis,
        view()
            .element_ref(&content_ref)
            .on_layout(move |_: &Bounds<Points>| layout_tick.update(|n| *n += 1))
            .ps(move || {
                padding_inline_start
                    .get()
                    .or_else(|| padding_inline.get())
                    .unwrap_or_else(|| padding.get())
                    .points()
            })
            .pe(move || {
                padding_inline_end
                    .get()
                    .or_else(|| padding_inline.get())
                    .unwrap_or_else(|| padding.get())
                    .points()
            })
            .pt(move || {
                padding_block_start
                    .get()
                    .or_else(|| padding_block.get())
                    .unwrap_or_else(|| padding.get())
                    .points()
            })
            .pb(move || {
                padding_block_end
                    .get()
                    .or_else(|| padding_block.get())
                    .unwrap_or_else(|| padding.get())
                    .points()
            })
            .child(dynamic(move || {
                children
                    .get()
                    .map(|content| content.render(host, "children"))
            })),
    )
    .element_ref(&bleed_ref)
    .on_layout(move |_: &Bounds<Points>| bleed.note_layout())
    .min_w(px(0.))
    .ms(move || {
        inherited
            .filter(|_| is_full_bleed.get())
            .map_or(px(0.), |padding| -padding.inline_start.get())
    })
    .me(move || {
        inherited
            .filter(|_| is_full_bleed.get())
            .map_or(px(0.), |padding| -padding.inline_end.get())
    })
    .mt(move || bleed.mt.get())
    .mb(move || bleed.mb.get())
    .style_with(move |mut style| {
        if let Some(width) = width.get() {
            style = style.w(width);
        }
        if let Some(height) = height.get() {
            style = style.h(height);
            if is_full_bleed.get() && inherited.is_some() && height == relative(1.) {
                style = style.flex_grow(1.);
            }
        }
        if let Some(max_width) = max_width.get() {
            style = style.max_w(max_width);
        } else if !is_full_bleed.get() {
            style = style.max_w(relative(1.));
        }
        style.min_h(min_height.get().unwrap_or_else(|| px(0.).into()))
    })
    .role(move || match role.get() {
        ScrollableAreaRole::Group => AccessibilityRole::Group,
        ScrollableAreaRole::Region => AccessibilityRole::Region,
    })
    .label(label)
}

/// A focusable-on-overflow vertical scroll viewport that lays children out
/// directly inside the `Scroll` (so `Layout height="fill"` and `height="100%"`
/// children resolve against the viewport's definite height while plain tall
/// children still overflow and scroll).
pub(crate) fn direct_overflow_viewport(
    scroll_ref: ElementRef,
    scroll_offset_y: Signal<f32>,
    scroll_content_height: Signal<f32>,
    layout_tick: Signal<u64>,
) -> Scroll {
    let viewport_height = signal(px(0.));
    let focused = signal(false);
    watch_scroll(
        move || scroll_ref.node(),
        move |event: &nsh_core::element::ScrollEvent| {
            let next_offset = event.offset.y.0;
            if (scroll_offset_y.get_untracked() - next_offset).abs() > 0.5 {
                scroll_offset_y.set(next_offset);
            }
            let next_content = event.content_size.height.0;
            let content_changed = (scroll_content_height.get_untracked() - next_content).abs() > 0.5;
            if content_changed {
                scroll_content_height.set(next_content);
            }
            let next_viewport = event.size.height;
            let viewport_changed = (viewport_height.get_untracked().0 - next_viewport.0).abs() > 0.5;
            if viewport_changed {
                viewport_height.set(next_viewport);
            }
            if content_changed || viewport_changed {
                layout_tick.update(|n| *n += 1);
            }
        },
    );
    scroll()
        .element_ref(&scroll_ref)
        .focusable(move || {
            let viewport = viewport_height.get();
            focused.get()
                || (viewport > px(0.) && scroll_content_height.get() > viewport.0 + 1.)
        })
        .on_focus(move || focused.set(true))
        .on_blur(move || focused.set(false))
        .focus_visible(|style| {
            style
                .outline(px(2.))
                .outline_offset(px(-2.))
                .outline_color(theme::focus)
        })
        .on_layout(move |bounds: &Bounds<Points>| {
            viewport_height.set(bounds.size.height);
            layout_tick.update(|n| *n += 1);
        })
}

pub(crate) fn overflow_viewport(axis: ScrollableAreaAxis, content: View) -> Scroll {
    let viewport_size = signal(px(0.));
    let content_size = signal(px(0.));
    let focused = signal(false);
    let horizontal = axis == ScrollableAreaAxis::Inline;
    let axis_size = move |bounds: &Bounds<Points>| {
        if horizontal {
            bounds.size.width
        } else {
            bounds.size.height
        }
    };

    let viewport = scroll();
    let viewport = if horizontal {
        viewport.horizontal()
    } else {
        viewport
    };
    viewport
        // NSH blurs an active view when focusable becomes false. Keep the
        // active viewport until the user moves focus, then drop its tab stop.
        .focusable(move || {
            let viewport = viewport_size.get();
            focused.get() || (viewport > px(0.) && content_size.get() > viewport + px(1.))
        })
        .on_focus(move || focused.set(true))
        .on_blur(move || focused.set(false))
        .focus_visible(|style| {
            style
                .outline(px(2.))
                .outline_offset(px(-2.))
                .outline_color(theme::focus)
        })
        .on_layout(move |bounds: &Bounds<Points>| viewport_size.set(axis_size(bounds)))
        .child(
            content
                .flex_shrink_0()
                .on_layout(move |bounds: &Bounds<Points>| content_size.set(axis_size(bounds))),
        )
}

impl ScrollableAreaElement {
    /// Append native content inside the viewport.
    pub fn child(mut self, content: impl IntoElement) -> Self {
        let previous = self.0.__props_mut().children;
        let content = NodeContent::element(content);
        self.children(move || {
            Some(match previous.get() {
                Some(previous) => NodeContent::List(vec![previous, content.clone()]),
                None => content.clone(),
            })
        })
    }
}
