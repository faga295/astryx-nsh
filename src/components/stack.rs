//! Astryx flex layout for Rust and TSX.

use super::list::{ListContainerPadding, provide_list_padding};
use super::node_content::NodeContent;
use super::scrollable_area::{
    ScrollableAreaAxis, overflow_viewport, provide_container_bleed_allowed,
    use_container_bleed_allowed, use_container_padding,
};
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

impl SpacingStep {
    /// Resolve an Astryx spacing step to native points.
    pub fn points(self) -> Points {
        px(self.0 * 4.0)
    }
}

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

// All three entry points expose the same reactive sizing, spacing and content props.
macro_rules! stack_props {
    ($($(#[$attr:meta])* pub $field:ident: $ty:ident $(<$inner:ident>)?,)*) => {
        #[derive(Debug, Clone, Copy, PartialEq, Props)]
        pub struct StackProps {
            /// Layout direction. Defaults to vertical.
            #[prop(default)]
            pub direction: Prop<StackDirection>,
            /// Horizontal alignment. Overrides the corresponding axis alias.
            pub h_align: Prop<Option<StackAlignment>>,
            /// Vertical alignment. Overrides the corresponding axis alias.
            pub v_align: Prop<Option<StackAlignment>>,
            /// Align children on the cross axis (default stretch).
            pub align: Prop<Option<StackCrossAlignment>>,
            /// Align children on the main axis (default start).
            pub justify: Prop<Option<StackMainAlignment>>,
            $($(#[$attr])* pub $field: Prop<$ty $(<$inner>)?>,)*
        }

        directed_stack!(HStack, HStackProps, Horizontal, h_align, v_align, "Arrange children horizontally.";
            $($(#[$attr])* pub $field: $ty $(<$inner>)?,)*);
        directed_stack!(VStack, VStackProps, Vertical, v_align, h_align, "Arrange children vertically.";
            $($(#[$attr])* pub $field: $ty $(<$inner>)?,)*);
    };
}

macro_rules! directed_stack {
    ($name:ident, $props:ident, $direction:ident, $main:ident, $cross:ident, $doc:literal;
        $($(#[$attr:meta])* pub $field:ident: $ty:ident $(<$inner:ident>)?,)*) => {
        #[derive(Debug, Clone, Copy, PartialEq, Props)]
        pub struct $props {
            /// Main-axis alignment. Takes precedence over justify.
            pub $main: Prop<Option<StackMainAlignment>>,
            /// Cross-axis alignment. Takes precedence over align.
            pub $cross: Prop<Option<StackCrossAlignment>>,
            /// Align children on the main axis (default start).
            pub justify: Prop<Option<StackMainAlignment>>,
            /// Align children on the cross axis (default stretch).
            pub align: Prop<Option<StackCrossAlignment>>,
            $($(#[$attr])* pub $field: Prop<$ty $(<$inner>)?>,)*
        }

        #[doc = $doc]
        #[component]
        pub fn $name(props: $props, cx: Scope<NoEvent>) -> impl IntoElement {
            render_stack(StackProps {
                direction: Prop::new(StackDirection::$direction),
                justify: Prop::bind(move || props.$main.get().or_else(|| props.justify.get())),
                align: Prop::bind(move || props.$cross.get().or_else(|| props.align.get())),
                h_align: Prop::default(),
                v_align: Prop::default(),
                $($field: props.$field,)*
            }, cx)
        }
    };
}

stack_props! {
    /// Space between children and lines. One spacing step is four points.
    #[prop(default)]
    pub gap: SpacingStep,
    /// Line wrapping. Defaults to nowrap.
    #[prop(default)]
    pub wrap: StackWrap,
    /// Inner spacing on all sides, in spacing steps.
    pub padding: Option<SpacingStep>,
    /// Inner spacing on the inline axis, overriding padding.
    pub padding_inline: Option<SpacingStep>,
    /// Inner spacing on the block axis, overriding padding.
    pub padding_block: Option<SpacingStep>,
    /// Inner spacing at the leading edge, overriding paddingInline.
    pub padding_inline_start: Option<SpacingStep>,
    /// Inner spacing at the trailing edge, overriding paddingInline.
    pub padding_inline_end: Option<SpacingStep>,
    /// Inner spacing at the top edge, overriding paddingBlock.
    pub padding_block_start: Option<SpacingStep>,
    /// Inner spacing at the bottom edge, overriding paddingBlock.
    pub padding_block_end: Option<SpacingStep>,
    /// Container width in points or as a percentage of the parent.
    pub width: Option<DefiniteLength>,
    /// Container height in points or as a percentage of the parent.
    pub height: Option<DefiniteLength>,
    /// Upper bound on the container width.
    pub max_width: Option<DefiniteLength>,
    /// Lower bound on the container height.
    pub min_height: Option<DefiniteLength>,
    /// Scroll overflowing content along the stack direction. Off by default. Changes update the viewport.
    #[prop(default)]
    pub is_scrollable: bool,
    /// Native accessible name. Scrollable views default to Content.
    pub accessibility_label: Option<SharedString>,
    /// HTML root tag on the web. Defaults to div.
    #[prop(default, rename = "as")]
    pub tag: StackTag,
    /// Content arranged in source order.
    #[prop(default)]
    pub children: NodeContent,
}

/// Arrange children in a row or column while keeping their focus order and semantics.
#[component]
pub fn Stack(props: StackProps, cx: Scope<NoEvent>) -> impl IntoElement {
    render_stack(props, cx)
}

fn render_stack(props: StackProps, cx: Scope<NoEvent>) -> impl IntoElement {
    let outer_inline = use_context::<ListContainerPadding>();
    let outer_allow_bleed = use_container_bleed_allowed();
    let pad_start = move || {
        let base = props.padding.get().unwrap_or_default();
        let inline = props.padding_inline.get().unwrap_or(base);
        spacing(props.padding_inline_start.get().unwrap_or(inline))
    };
    let pad_end = move || {
        let base = props.padding.get().unwrap_or_default();
        let inline = props.padding_inline.get().unwrap_or(base);
        spacing(props.padding_inline_end.get().unwrap_or(inline))
    };
    let pad_block_start = move || {
        let base = props.padding.get().unwrap_or_default();
        let block = props.padding_block.get().unwrap_or(base);
        spacing(props.padding_block_start.get().unwrap_or(block))
    };
    let pad_block_end = move || {
        let base = props.padding.get().unwrap_or_default();
        let block = props.padding_block.get().unwrap_or(base);
        spacing(props.padding_block_end.get().unwrap_or(block))
    };
    let allow_bleed = computed(move || {
        outer_allow_bleed.get()
            && props.direction.get() == StackDirection::Vertical
            && pad_block_start().0 == 0.
            && pad_block_end().0 == 0.
    });
    provide_container_bleed_allowed(allow_bleed);
    provide_list_padding(
        move || {
            if props.direction.get() == StackDirection::Horizontal || pad_start().0 != 0. {
                px(0.)
            } else {
                outer_inline.map_or(px(0.), |p| p.inline(true))
            }
        },
        move || {
            if props.direction.get() == StackDirection::Horizontal || pad_end().0 != 0. {
                px(0.)
            } else {
                outer_inline.map_or(px(0.), |p| p.inline(false))
            }
        },
    );
    provide_context(props);
    stack_projection().child(dynamic(move || {
        props.children.get().render(cx.__host(), "children")
    }))
}

#[derive(Debug, Clone, PartialEq, Props)]
struct StackProjectionProps {
    children: Prop<Children>,
}

#[component]
fn StackProjection(projection: StackProjectionProps) -> impl IntoElement {
    let props = use_context::<StackProps>().expect("Stack provides its layout");
    let outer_container = use_container_padding();
    let mode = changing_layout(move || {
        (
            props.tag.get(),
            props.is_scrollable.get().then(|| props.direction.get()),
        )
    });
    let (registry, children) = movable_children(projection.children);
    view()
        .on_layout(move |_: &Bounds<Points>| {
            if let Some(outer) = outer_container {
                outer.note_layout();
            }
        })
        .style_with(move |style| stack_size(style, &props))
        .child(registry)
        .child(dynamic(move || {
            let Some((tag, scroll_direction)) = mode.get() else {
                return view().into_element();
            };
            let Some(direction) = scroll_direction else {
                return stack_tag(stack_content(props, true, children), tag)
                    .optional_label(props.accessibility_label)
                    .into_element();
            };

            let axis = match direction {
                StackDirection::Horizontal => ScrollableAreaAxis::Inline,
                StackDirection::Vertical => ScrollableAreaAxis::Block,
            };
            stack_tag(
                overflow_viewport(axis, stack_content(props, false, children)),
                tag,
            )
            .min_w(px(0.))
            .min_h(px(0.))
            .style_with(move |style| stack_fill(style, &props))
            .role(AccessibilityRole::Group)
            .label(move || scroll_label(props.accessibility_label))
            .into_element()
        }))
}

// Keep the component's one Children placement stable while the viewport
// changes. Child handles refer to the original nodes; moving those handles
// does not recreate their components or their state.
fn movable_children(children: Prop<Children>) -> (View, Signal<Vec<(usize, Child)>>) {
    let nodes = signal(Vec::<(usize, Child)>::new());
    let registry = view().hidden().children_each(children, move |child, at| {
        effect(move || {
            let index = at.index();
            nodes.update(|nodes| {
                if let Some(entry) = nodes.iter_mut().find(|(_, node)| *node == child) {
                    entry.0 = index;
                } else {
                    nodes.push((index, child));
                }
                nodes.sort_by_key(|(index, _)| *index);
            });
        });
        cleanup(move || {
            if let Some(mut current) = untracked(|| nodes.try_get()) {
                current.retain(|(_, node)| *node != child);
                nodes.try_set(current);
            }
        });
        view().hidden()
    });
    (registry, nodes)
}

fn place_children(nodes: Signal<Vec<(usize, Child)>>) -> Vec<Child> {
    nodes.get().into_iter().map(|(_, child)| child).collect()
}

// NSH keeps projected children outside their native placement. Release the
// previous placement before moving it to a different wrapper: placing it twice
// in one reconciliation is rejected by the engine. The next answer reuses the
// same children, including their component state.
fn changing_layout<T: Copy + PartialEq + 'static>(
    read: impl Fn() -> T + 'static,
) -> Signal<Option<T>> {
    let mode = signal(Some(untracked(&read)));
    let generation = signal(0_u64);
    effect(move || {
        let next = read();
        if mode.get_untracked() == Some(next) {
            return;
        }
        let token = generation.get_untracked() + 1;
        generation.set(token);
        mode.set(None);
        after_answer(move || {
            if generation.get_untracked() == token {
                mode.set(Some(next));
            }
        });
    });
    mode
}

fn stack_content(
    props: StackProps,
    fill_outer: bool,
    children: Signal<Vec<(usize, Child)>>,
) -> View {
    let StackProps { wrap, .. } = props;
    view()
        .style_with(move |style| {
            let style = layout(style, &props);
            if fill_outer {
                stack_fill(style, &props)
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
        .children(place_children(children))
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

fn stack_fill(style: StyleRefinement, props: &StackProps) -> StyleRefinement {
    if props.height.get().is_some() {
        style.flex_auto().min_h(px(0.)).h(relative(1.))
    } else {
        style.flex_grow(1.)
    }
}

fn spacing(step: SpacingStep) -> Points {
    step.points()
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
    /// Scroll overflowing item content vertically. Off by default. Changes update the viewport.
    #[prop(default)]
    pub is_scrollable: Prop<bool>,
    /// Native accessible name. Scrollable views default to Content.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// HTML root tag on the web. Defaults to div.
    #[prop(default, rename = "as")]
    pub tag: Prop<StackTag>,
    /// Content rendered inside the item.
    #[prop(default)]
    pub children: Prop<NodeContent>,
}

/// Size or align an individual child of a Stack.
#[component]
pub fn StackItem(props: StackItemProps, cx: Scope<NoEvent>) -> impl IntoElement {
    provide_context(props.clone());
    stack_item_projection().child(dynamic(move || {
        props.children.get().render(cx.__host(), "children")
    }))
}

#[component]
fn StackItemProjection(projection: StackProjectionProps) -> impl IntoElement {
    let props = use_context::<StackItemProps>().expect("StackItem provides its layout");
    let parent = use_context::<StackProps>();
    let outer_limit = move |style: StyleRefinement| {
        let mut style = item_layout(style, &props);
        if props.size.get() == StackItemSize::Fill
            && let Some(parent) = parent
        {
            if let Some(height) = parent.height.get() {
                style = match height {
                    DefiniteLength::Absolute(_) => style.max_h(height),
                    DefiniteLength::Fraction(_) => style.max_h(relative(1.)),
                };
            }
            if let Some(width) = parent.width.get() {
                style = match width {
                    DefiniteLength::Absolute(_) => style.max_w(width),
                    DefiniteLength::Fraction(_) => style.max_w(relative(1.)),
                };
            }
        }
        style
    };
    let inner_fill = move |style: StyleRefinement| {
        let style = style.min_w(px(0.)).min_h(px(0.));
        if props.size.get() == StackItemSize::Fill {
            style.flex_auto().h(relative(1.))
        } else {
            style.flex_grow(1.)
        }
    };
    let mode = changing_layout(move || (props.tag.get(), props.is_scrollable.get()));
    let (registry, children) = movable_children(projection.children);
    view()
        .project_data("size-static", move || {
            props.size.get() == StackItemSize::Static
        })
        .project_data("size-fill", move || {
            props.size.get() == StackItemSize::Fill
        })
        .style_with(outer_limit)
        .child(registry)
        .child(dynamic(move || {
            let Some((tag, scrolling)) = mode.get() else {
                return view().into_element();
            };
            if scrolling {
                stack_tag(
                    overflow_viewport(
                        ScrollableAreaAxis::Block,
                        view().children(place_children(children)),
                    ),
                    tag,
                )
                .style_with(inner_fill)
                .role(AccessibilityRole::Group)
                .label(move || scroll_label(props.accessibility_label))
                .into_element()
            } else {
                stack_tag(view(), tag)
                    .flex_col()
                    .optional_label(props.accessibility_label)
                    .style_with(inner_fill)
                    .children(place_children(children))
                    .into_element()
            }
        }))
}

macro_rules! stack_children {
    ($($element:ty),*) => {$(
        impl $element {
            /// Append native content without replacing earlier children.
            pub fn child(mut self, content: impl IntoElement) -> Self {
                let previous = self.__element().__props_mut().children;
                let content = NodeContent::element(content);
                self.children(move || NodeContent::List(vec![previous.get(), content.clone()]))
            }
        }
    )*};
}

stack_children!(StackElement, HStackElement, VStackElement, StackItemElement);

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
