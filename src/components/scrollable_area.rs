use crate::theme;
use nsh_core::{element::PropEnum, prelude::*};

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
    pub width: Prop<Option<Points>>,
    /// The viewport's height in points, or let the parent layout size it.
    pub height: Prop<Option<Points>>,
    /// Maximum viewport width in points.
    pub max_width: Prop<Option<Points>>,
    /// Minimum viewport height in points.
    pub min_height: Prop<Option<Points>>,
    /// Inset on each edge of the scrolling content, in points.
    #[prop(default)]
    pub padding: Prop<Points>,
    /// Content laid out inside the viewport.
    pub children: Prop<Children>,
}

/// A named native viewport that takes keyboard focus when its content overflows.
#[component]
pub fn ScrollableArea(props: ScrollableAreaProps) -> impl IntoElement {
    dynamic(move || viewport(&props, props.axis.get()))
}

fn viewport(props: &ScrollableAreaProps, axis: ScrollableAreaAxis) -> Scroll {
    let ScrollableAreaProps {
        label,
        role,
        width,
        height,
        max_width,
        min_height,
        padding,
        children,
        ..
    } = *props;
    overflow_viewport(
        axis,
        view()
            .p(move || Length::from(padding.get()))
            .child(children),
    )
    .min_w(px(0.))
    .style_with(move |mut style| {
        if let Some(width) = width.get() {
            style = style.w(width);
        }
        if let Some(height) = height.get() {
            style = style.h(height);
        }
        if let Some(max_width) = max_width.get() {
            style = style.max_w(max_width);
        }
        style.min_h(min_height.get().unwrap_or(px(0.)))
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
