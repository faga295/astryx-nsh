use super::{
    avatar::{GROUP_RING_WIDTH, avatar_radius, is_rtl},
    collection_focus::{self, CollectionFocus},
    field::local,
    interaction::{self, FocusRingTone},
};
use crate::{AvatarShape, AvatarSize, ButtonClickHandler, NodeContent, theme};
use nsh_core::{element::KeyOptions, keymap::When, prelude::*};

const OVERLAP_RATIO: f32 = 0.25;
const OVERFLOW_FONT_RATIO: f32 = 0.35;

#[derive(Clone)]
pub(super) struct AvatarGroupContext {
    pub size: Prop<AvatarSize>,
    pub shape: Prop<AvatarShape>,
    pub overlap: Memo<f32>,
    pub focus: CollectionFocus,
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
    let has_interactive = focus.tab_stop();
    let ctx = AvatarGroupContext {
        size: props.size,
        shape: props.shape,
        overlap,
        focus: focus.clone(),
    };
    provide_context(ctx);
    let root = element_ref();
    let items_wrap = element_ref();
    let hint_ref = element_ref();
    let nav = focus.clone();
    effect(move || {
        if nav.focused.get().is_none() {
            return;
        }
        let rtl = is_rtl();
        let bind_dir = |key: &'static str, step_key: &'static str| {
            let nav = nav.clone();
            collection_focus::bind(key, move || nav.step(step_key, true));
        };
        bind_dir("left", if rtl { "next" } else { "previous" });
        bind_dir("right", if rtl { "previous" } else { "next" });
        bind_dir("home", "home");
        bind_dir("end", "end");
        // Keep AvatarGroup a single composite Tab stop in both directions even when
        // custom LinkComponentType children hardcode `focusable: true`.
        let bind_exit = |key: &'static str, forward: bool| {
            on_key_with(
                key,
                KeyOptions {
                    when: When::NotEditing,
                    repeat: false,
                    for_focus: true,
                    ..Default::default()
                },
                move |_| root.focus_past(Some(items_wrap), forward),
            );
        };
        bind_exit("tab", true);
        bind_exit("shift+tab", false);
    });

    view()
        .element_ref(&root)
        .relative()
        .flex_row()
        .items_center()
        .ps(move || px(overlap.get()))
        .role(AccessibilityRole::Group)
        .label(move || {
            props
                .label
                .get()
                .filter(|s| !s.trim().is_empty())
                .unwrap_or_else(|| local("Avatars", "头像组").into())
        })
        .accessibility_described_by(move || has_interactive.get().is_some().then_some(hint_ref))
        .child(
            view()
                .element_ref(&items_wrap)
                .flex_row()
                .items_center()
                .child(props.children),
        )
        .child(when(
            move || has_interactive.get().is_some(),
            move || {
                view()
                    .element_ref(&hint_ref)
                    .absolute()
                    .top(px(0.))
                    .left(px(0.))
                    .size(px(1.))
                    .overflow_hidden()
                    .pointer_events(PointerEvents::None)
                    .select_none()
                    .text_color(theme::foreground)
                    .child(crate::visually_hidden(move || {
                        local(
                            "Use arrow keys to move between avatars",
                            "使用方向键在头像间切换",
                        )
                    }))
            },
        ))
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
    let radius = move || avatar_radius(shape());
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
    let content = move |interactive: bool| {
        let pixels = pixels();
        let font_px = (pixels * OVERFLOW_FONT_RATIO).max(12.);
        let r = radius();
        let tint = view()
            .absolute()
            .inset(px(0.))
            .rounded(r)
            .bg(theme::neutral)
            .pointer_events(PointerEvents::None);
        let plate = view()
            .relative()
            .min_w(px(pixels + GROUP_RING_WIDTH * 2.))
            .h(px(pixels + GROUP_RING_WIDTH * 2.))
            .px(px(8.))
            .items_center()
            .justify_center()
            .overflow_hidden()
            .rounded(r)
            .bg(theme::surface)
            .border(px(GROUP_RING_WIDTH))
            .border_color(theme::surface)
            .child(tint)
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
            }));
        if interactive {
            plate
                .hover(|s| s.bg(|| theme::button_hover(theme::surface())))
                .active(|s| s.bg(|| theme::button_pressed(theme::surface())))
        } else {
            plate
        }
    };

    let selected = computed(|| false);
    let disabled = computed(move || props.click_handler.get().is_none());
    let node = group
        .as_ref()
        .map(|g| g.focus.register(selected, disabled));

    dynamic(move || {
        let interactive = props.click_handler.get().is_some();
        let base = if interactive {
            let root = if let (Some(g), Some(node)) = (&group, node) {
                g.focus.row(node)
            } else {
                view().focusable(true)
            };
            interaction::interactive_cursor(root, || true)
                .role(AccessibilityRole::Button)
                .rounded(radius)
                .focus_visible(|s| interaction::focus_ring_style(s, FocusRingTone::Accent))
                .on_press(move |p: &PressEvent| {
                    super::interactive_card::activate(*p, props.click_handler.get_untracked(), None)
                })
        } else {
            view().role(AccessibilityRole::Image)
        };
        base.ms(move || px(-overlap()))
            .label(accessible_name)
            .child(content(interactive))
    })
}
