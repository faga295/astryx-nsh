use super::{collection_focus::{self, CollectionFocus}, field::local};
use crate::{AvatarShape, AvatarSize, ButtonClickHandler, NodeContent, theme};
use nsh_core::prelude::*;

const OVERLAP_RATIO: f32 = 0.25;
const BORDER_WIDTH: f32 = 2.;
const OVERFLOW_FONT_RATIO: f32 = 0.35;

#[derive(Clone)]
pub(super) struct AvatarGroupContext {
    pub size: Prop<AvatarSize>,
    pub shape: Prop<AvatarShape>,
    pub overlap: Memo<f32>,
    pub focus: CollectionFocus,
}

impl AvatarGroupContext {
    pub(super) fn radius(shape: AvatarShape, pixels: f32) -> f32 {
        match shape {
            AvatarShape::Circle => 9999.,
            AvatarShape::Rounded => pixels * 0.2,
            AvatarShape::Square => 0.,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Props)]
pub struct AvatarGroupProps {
    pub children: Prop<Children>,
    #[prop(default)]
    pub size: Prop<AvatarSize>,
    #[prop(default)]
    pub shape: Prop<AvatarShape>,
    pub label: Prop<Option<SharedString>>,
}

/// Stacked avatar row sharing uniform size, shape, overlap, and roving keyboard focus.
#[component]
pub fn AvatarGroup(props: AvatarGroupProps) -> impl IntoElement {
    let overlap = computed(move || (props.size.get().points() * OVERLAP_RATIO).round());
    let focus = CollectionFocus::new();
    let ctx = AvatarGroupContext {
        size: props.size,
        shape: props.shape,
        overlap,
        focus: focus.clone(),
    };
    provide_context(ctx);
    let root = element_ref();
    let nav = focus.clone();
    effect(move || {
        if nav.focused.get().is_none() {
            return;
        }
        let bind_dir = |key: &'static str, step_key: &'static str| {
            let nav = nav.clone();
            collection_focus::bind(key, move || nav.step(step_key, true));
        };
        bind_dir("left", "previous");
        bind_dir("right", "next");
        bind_dir("home", "home");
        bind_dir("end", "end");
    });

    view()
        .element_ref(&root)
        .flex_row()
        .items_center()
        .self_start()
        .ps(move || px(overlap.get()))
        .role(AccessibilityRole::Group)
        .label(move || {
            props
                .label
                .get()
                .filter(|s| !s.trim().is_empty())
                .unwrap_or_else(|| local("Avatars", "头像组").into())
        })
        .child(props.children)
}

#[derive(Clone, Debug, PartialEq, Props)]
pub struct AvatarGroupOverflowProps {
    #[prop(default)]
    pub count: Prop<i32>,
    #[prop(rename = "onClick")]
    pub click_handler: Prop<Option<ButtonClickHandler>>,
    pub label: Prop<Option<SharedString>>,
    pub children: Prop<Option<NodeContent>>,
}

/// Overflow "+N" indicator matching the enclosing AvatarGroup's size and shape.
#[component]
pub fn AvatarGroupOverflow(
    props: AvatarGroupOverflowProps,
    cx: Scope<NoEvent>,
) -> impl IntoElement {
    let group = use_context::<AvatarGroupContext>();
    let group_size = group.as_ref().map(|g| g.size);
    let group_shape = group.as_ref().map(|g| g.shape);
    let group_overlap = group.as_ref().map(|g| g.overlap);
    let pixels = move || group_size.map_or_else(|| AvatarSize::Md.points(), |s| s.get().points());
    let shape = move || group_shape.map_or(AvatarShape::Circle, |s| s.get());
    let overlap = move || group_overlap.map_or(0., |o| o.get());
    let safe_count = move || props.count.get().max(0);
    let accessible_name = move || -> SharedString {
        props
            .label
            .get()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| {
                let n = safe_count();
                if local("en", "zh") == "zh" {
                    format!("还有 {n} 位").into()
                } else {
                    format!("{n} more").into()
                }
            })
    };
    let host = cx.__host();
    let content = move || {
        let pixels = pixels();
        let font_px = (pixels * OVERFLOW_FONT_RATIO).max(12.);
        let radius = px(AvatarGroupContext::radius(shape(), pixels));
        view()
            .min_w(px(pixels + BORDER_WIDTH * 2.))
            .h(px(pixels + BORDER_WIDTH * 2.))
            .px(px(8.))
            .items_center()
            .justify_center()
            .rounded(radius)
            .bg(theme::surface)
            .border(px(BORDER_WIDTH))
            .border_color(theme::surface)
            .child(
                view()
                    .absolute()
                    .inset(px(0.))
                    .rounded(radius)
                    .bg(theme::neutral)
                    .pointer_events(PointerEvents::None),
            )
            .child(dynamic(move || {
                if let Some(custom) = props.children.get() {
                    custom.render(host, "children").into_element()
                } else {
                    text(format!("+{}", safe_count()))
                        .text_size(px(font_px))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(theme::secondary_foreground)
                        .into_element()
                }
            }))
    };

    let selected = computed(|| false);
    let disabled = computed(move || props.click_handler.get().is_none());
    let node = group
        .as_ref()
        .map(|g| g.focus.register(selected, disabled));

    dynamic(move || {
        let interactive = props.click_handler.get().is_some();
        let base = if interactive {
            if let (Some(g), Some(node)) = (&group, node) {
                g.focus.row(node)
            } else {
                view()
                    .focusable(true)
                    .focus_visible(|s| s.outline(px(2.)).outline_color(theme::focus))
            }
            .role(AccessibilityRole::Button)
            .on_press(move |p: &PressEvent| {
                super::interactive_card::activate(*p, props.click_handler.get_untracked(), None)
            })
        } else {
            view().role(AccessibilityRole::Image)
        };
        base.ms(move || px(-overlap()))
            .label(accessible_name)
            .child(content())
    })
}
