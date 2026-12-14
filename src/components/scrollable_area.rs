use super::{chat::visible, node_content::NodeContent};
use crate::{SpacingStep, theme};
use nsh_core::{NodeId, element::PropEnum, prelude::*};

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
    pub(super) children: Option<Prop<Option<NodeContent>>>,
}

/// Outer component host forwarded to a root `Section` (such as `Toolbar`)
/// so multi-child bleed checks match the sibling `NodeId` stored in the parent's `NodeContent`.
#[derive(Clone, Copy)]
pub(super) struct BleedHost(pub(super) NodeId);

fn collect_visible_node_ids(content: &NodeContent, out: &mut Vec<Option<NodeId>>) {
    match content {
        NodeContent::List(items) => {
            for item in items {
                collect_visible_node_ids(item, out);
            }
        }
        other if visible(other) => out.push(other.node_id()),
        _ => {}
    }
}

pub(super) fn block_bleed_class(
    outer: Option<ContainerPadding>,
    host: NodeId,
) -> Option<SharedString> {
    let p = outer?;
    let top = p.block_start.get().0;
    let bottom = p.block_end.get().0;
    if let Some(content) = p.children.and_then(|children| children.get()) {
        let mut items = Vec::new();
        collect_visible_node_ids(&content, &mut items);
        if items.len() > 1 && items.iter().any(|id| *id == Some(host)) {
            let start = items.first().copied().flatten() == Some(host);
            let end = items.last().copied().flatten() == Some(host);
            return match (start, end) {
                (true, true) => Some(format!("-mt-[{top}px] -mb-[{bottom}px]").into()),
                (true, false) => Some(format!("-mt-[{top}px]").into()),
                (false, true) => Some(format!("-mb-[{bottom}px]").into()),
                (false, false) => None,
            };
        }
    }
    Some(format!("first:-mt-[{top}px] last:-mb-[{bottom}px]").into())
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
    let inherited = use_context::<ContainerPadding>();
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
        children: Some(props.children),
    };
    provide_context(padding);
    super::list::provide_list_padding(
        move || {
            props
                .padding_inline_start
                .get()
                .or_else(|| props.padding_inline.get())
                .unwrap_or_else(|| props.padding.get())
                .points()
        },
        move || {
            props
                .padding_inline_end
                .get()
                .or_else(|| props.padding_inline.get())
                .unwrap_or_else(|| props.padding.get())
                .points()
        },
    );
    dynamic(move || viewport(&props, props.axis.get(), inherited, cx.__host()))
}

fn viewport(
    props: &ScrollableAreaProps,
    axis: ScrollableAreaAxis,
    inherited: Option<ContainerPadding>,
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
    .app_class(move || block_bleed_class(inherited.filter(|_| is_full_bleed.get()), host))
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
