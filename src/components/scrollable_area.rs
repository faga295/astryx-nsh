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
struct BleedEntry {
    id: u64,
    node_ref: ElementRef,
    enabled: Memo<bool>,
}

impl PartialEq for BleedEntry {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
    }
}

#[derive(Clone, Copy)]
struct ContainerBleedAllowed(Memo<bool>);

pub(super) fn provide_container_bleed_allowed(allowed: Memo<bool>) {
    provide_context(ContainerBleedAllowed(allowed));
}

pub(super) fn use_container_bleed_allowed() -> Memo<bool> {
    use_context::<ContainerBleedAllowed>()
        .map(|flag| flag.0)
        .unwrap_or_else(|| computed(|| true))
}

#[derive(Clone, Copy)]
pub(super) struct ContainerPadding {
    pub(super) inline_start: Memo<Points>,
    pub(super) inline_end: Memo<Points>,
    pub(super) block_start: Memo<Points>,
    pub(super) block_end: Memo<Points>,
    pub(super) effective_block_start: Memo<Points>,
    pub(super) effective_block_end: Memo<Points>,
    single_child: Memo<bool>,
    layout_tick: Signal<u64>,
    bleed_edges: Signal<(bool, bool)>,
    measured: Signal<bool>,
    bleeders: Signal<Vec<BleedEntry>>,
    next_bleeder_id: Signal<u64>,
}

impl ContainerPadding {
    #[allow(clippy::too_many_arguments)]
    pub(super) fn new(
        inline_start: Memo<Points>,
        inline_end: Memo<Points>,
        block_start: Memo<Points>,
        block_end: Memo<Points>,
        border_start: Memo<Points>,
        border_end: Memo<Points>,
        children: Prop<Option<NodeContent>>,
        host_ref: ElementRef,
        layout_tick: Signal<u64>,
        scroll_content_height: Signal<f32>,
    ) -> Self {
        let single_child = single_visible_child(children);
        let bleed_edges = signal((false, false));
        let measured = signal(false);
        let bleeders = signal(Vec::<BleedEntry>::new());
        let next_bleeder_id = signal(1_u64);
        let generation = signal(0_u64);

        effect(move || {
            let _ = children.get();
            layout_tick.update(|n| *n += 1);
        });

        // Single-owner block-bleed resolution: the padded container suppresses
        // its own block_start/block_end padding whenever a registered bleeding
        // child touches that inner edge. Because children apply zero negative
        // block margins, changing container pt/pb never alters relative child
        // positions — eliminating closed-loop oscillation and parasitic fixed
        // points by construction.
        effect(move || {
            let _ = layout_tick.get();
            let _ = block_start.get();
            let _ = block_end.get();
            let _ = border_start.get();
            let _ = border_end.get();
            let entries = bleeders.get();
            let active: Vec<ElementRef> = entries
                .iter()
                .filter(|entry| entry.enabled.get())
                .map(|entry| entry.node_ref)
                .collect();

            let token = generation.get_untracked() + 1;
            generation.set(token);

            if active.is_empty() {
                if bleed_edges.get_untracked() != (false, false) {
                    bleed_edges.set((false, false));
                }
                return;
            }

            let container_measure = host_ref.measure();
            let child_measures: Vec<_> = active.iter().map(ElementRef::measure).collect();
            spawn(async move {
                let Some(container) = container_measure.await else {
                    return;
                };
                let mut children_bounds = Vec::with_capacity(child_measures.len());
                for measure in child_measures {
                    if let Some(bounds) = measure.await {
                        children_bounds.push(bounds);
                    }
                }
                if generation.get_untracked() != token {
                    return;
                }
                measured.set(true);
                let (was_top, was_bottom) = bleed_edges.get_untracked();
                let pad_top = block_start.get_untracked().0;
                let pad_bottom = block_end.get_untracked().0;
                let current_pt = if was_top { 0.0 } else { pad_top };
                let current_pb = if was_bottom { 0.0 } else { pad_bottom };
                let border_top = border_start.get_untracked().0;
                let border_bottom = border_end.get_untracked().0;
                let frame_h = container.frame.size.height.0;
                let scroll_h = scroll_content_height.get_untracked();
                let next = if frame_h <= 0.0 {
                    (false, false)
                } else {
                    let content_top = container.page.y.0 + border_top + current_pt;
                    let content_bottom = if scroll_h > frame_h + 0.5 {
                        container.page.y.0 + scroll_h
                    } else {
                        container.page.y.0 + frame_h - border_bottom - current_pb
                    };
                    let mut touches_top = false;
                    let mut touches_bottom = false;
                    for child in children_bounds {
                        let child_h = child.frame.size.height.0;
                        if child_h <= 0.0 {
                            continue;
                        }
                        if pad_top > 0.0 && (child.page.y.0 - content_top) <= 1.0 {
                            touches_top = true;
                        }
                        let child_bottom = child.page.y.0 + child_h;
                        if pad_bottom > 0.0 && (content_bottom - child_bottom) <= 1.0 {
                            touches_bottom = true;
                        }
                    }
                    (touches_top, touches_bottom)
                };
                if next != (was_top, was_bottom) {
                    bleed_edges.set(next);
                }
            });
        });

        let effective_block_start = computed(move || {
            if bleed_edges.get().0 {
                px(0.)
            } else {
                block_start.get()
            }
        });
        let effective_block_end = computed(move || {
            if bleed_edges.get().1 {
                px(0.)
            } else {
                block_end.get()
            }
        });

        Self {
            inline_start,
            inline_end,
            block_start,
            block_end,
            effective_block_start,
            effective_block_end,
            single_child,
            layout_tick,
            bleed_edges,
            measured,
            bleeders,
            next_bleeder_id,
        }
    }

    pub(super) fn note_layout(self) {
        if let Some(current) = untracked(|| self.layout_tick.try_get()) {
            let _ = self.layout_tick.try_set(current + 1);
        }
    }
}

fn count_visible_children(content: &NodeContent) -> usize {
    match content {
        NodeContent::List(items) => items.iter().map(count_visible_children).sum(),
        other if visible(other) => 1,
        _ => 0,
    }
}

fn single_visible_child(children: Prop<Option<NodeContent>>) -> Memo<bool> {
    computed(move || {
        children
            .get()
            .as_ref()
            .is_none_or(|c| count_visible_children(c) <= 1)
    })
}

pub(super) fn provide_container_padding(padding: ContainerPadding) {
    provide_context(Some(padding));
    provide_container_bleed_allowed(computed(|| true));
}

pub(super) fn reset_container_padding() {
    provide_context(None::<ContainerPadding>);
    provide_container_bleed_allowed(computed(|| true));
}

pub(super) fn use_container_padding() -> Option<ContainerPadding> {
    use_context::<Option<ContainerPadding>>().flatten()
}

#[derive(Clone, Copy)]
pub(super) struct BlockBleed {
    outer: Option<ContainerPadding>,
}

impl BlockBleed {
    pub(super) fn note_layout(self) {
        if let Some(outer) = self.outer {
            outer.note_layout();
        }
    }
}

/// Register a bleeding child (`Section`, `Layout`, `ScrollableArea`) with its
/// nearest padded `ContainerPadding` ancestor so the container suppresses its
/// own block padding when this child touches the top or bottom inner edge.
pub(super) fn use_container_block_bleed(
    outer: Option<ContainerPadding>,
    child_ref: ElementRef,
    enabled: impl Fn() -> bool + Copy + 'static,
) -> BlockBleed {
    let allow_bleed = use_container_bleed_allowed();
    let active = computed(move || allow_bleed.get() && enabled());

    if let Some(outer) = outer {
        let id = untracked(|| {
            let next = outer.next_bleeder_id.get_untracked();
            outer.next_bleeder_id.set(next + 1);
            next
        });
        untracked(|| {
            if let Some(mut list) = outer.bleeders.try_get() {
                list.push(BleedEntry {
                    id,
                    node_ref: child_ref,
                    enabled: active,
                });
                let _ = outer.bleeders.try_set(list);
            }
            if !outer.measured.get_untracked()
                && outer.single_child.get_untracked()
                && active.get_untracked()
            {
                let _ = outer.bleed_edges.try_set((true, true));
            }
        });
        effect(move || {
            let _ = active.get();
            outer.note_layout();
        });
        cleanup(move || {
            if let Some(mut list) = untracked(|| outer.bleeders.try_get()) {
                list.retain(|entry| entry.id != id);
                let _ = outer.bleeders.try_set(list);
            }
            outer.note_layout();
        });
    }

    BlockBleed { outer }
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
    let allow_bleed = use_container_bleed_allowed();
    let bleed_ref = element_ref();
    let bleed = use_container_block_bleed(inherited, bleed_ref, move || props.is_full_bleed.get());

    let content_ref = element_ref();
    let layout_tick = signal(0_u64);
    let zero_border = computed(|| px(0.));
    let padding = ContainerPadding::new(
        computed(move || {
            props
                .padding_inline_start
                .get()
                .or_else(|| props.padding_inline.get())
                .unwrap_or_else(|| props.padding.get())
                .points()
        }),
        computed(move || {
            props
                .padding_inline_end
                .get()
                .or_else(|| props.padding_inline.get())
                .unwrap_or_else(|| props.padding.get())
                .points()
        }),
        computed(move || {
            props
                .padding_block_start
                .get()
                .or_else(|| props.padding_block.get())
                .unwrap_or_else(|| props.padding.get())
                .points()
        }),
        computed(move || {
            props
                .padding_block_end
                .get()
                .or_else(|| props.padding_block.get())
                .unwrap_or_else(|| props.padding.get())
                .points()
        }),
        zero_border,
        zero_border,
        props.children,
        content_ref,
        layout_tick,
        signal(0.),
    );
    provide_container_padding(padding);
    super::list::provide_list_padding(
        move || padding.inline_start.get(),
        move || padding.inline_end.get(),
    );
    dynamic(move || {
        viewport(
            &props,
            props.axis.get(),
            inherited,
            allow_bleed,
            bleed_ref,
            bleed,
            padding,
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
    allow_bleed: Memo<bool>,
    bleed_ref: ElementRef,
    bleed: BlockBleed,
    padding: ContainerPadding,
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
        is_full_bleed,
        children,
        ..
    } = *props;
    overflow_viewport(
        axis,
        view()
            .element_ref(&content_ref)
            .on_layout(move |_: &Bounds<Points>| layout_tick.update(|n| *n += 1))
            .ps(move || padding.inline_start.get())
            .pe(move || padding.inline_end.get())
            .pt(move || padding.effective_block_start.get())
            .pb(move || padding.effective_block_end.get())
            .child(dynamic(move || {
                children
                    .get()
                    .map(|content| content.render(host, "children"))
            })),
    )
    .element_ref(&bleed_ref)
    .on_layout(move |_: &Bounds<Points>| bleed.note_layout())
    .min_w(px(0.))
    .flex_shrink(1.)
    .ms(move || {
        inherited
            .filter(|_| is_full_bleed.get() && allow_bleed.get())
            .map_or(px(0.), |padding| -padding.inline_start.get())
    })
    .me(move || {
        inherited
            .filter(|_| is_full_bleed.get() && allow_bleed.get())
            .map_or(px(0.), |padding| -padding.inline_end.get())
    })
    .style_with(move |mut style| {
        if let Some(width) = width.get() {
            style = style.w(width);
        }
        if let Some(height) = height.get() {
            style = style.h(height);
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

/// A focusable-on-overflow vertical scroll viewport that tracks content height
/// via `watch_scroll` so an inner `h(100%)` flex-column wrapper preserves normal
/// flex-shrink and percentage-height resolution while overflowing plain content
/// still propagates to the scroll container.
pub(crate) fn direct_overflow_viewport(
    scroll_ref: ElementRef,
    scroll_content_height: Signal<f32>,
    layout_tick: Signal<u64>,
) -> Scroll {
    let viewport_height = signal(px(0.));
    let focused = signal(false);
    watch_scroll(
        move || scroll_ref.node(),
        move |event: &nsh_core::element::ScrollEvent| {
            let next_content = event.content_size.height.0;
            let content_changed =
                (scroll_content_height.get_untracked() - next_content).abs() > 0.5;
            if content_changed {
                scroll_content_height.set(next_content);
            }
            let next_viewport = event.size.height;
            let viewport_changed =
                (viewport_height.get_untracked().0 - next_viewport.0).abs() > 0.5;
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
            focused.get() || (viewport > px(0.) && scroll_content_height.get() > viewport.0 + 1.)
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
