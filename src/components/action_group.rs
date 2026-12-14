use super::{
    chat::{slot, visible},
    collection_focus::{CollectionFocus, bind},
    scrollable_area::BleedHost,
};
use crate::{ButtonElevation, ButtonSize, NodeContent, SectionEdge, SectionVariant, SpacingStep};
use nsh_core::{element::layout_rtl, geometry::Axis, prelude::*};

#[derive(Clone)]
pub(super) struct ActionGroup {
    pub size: Memo<ButtonSize>,
    pub disabled: Memo<bool>,
    pub focus: CollectionFocus,
    pub connected: Option<Prop<Axis>>,
}
pub(super) fn provide_actions(
    size: Prop<Option<ButtonSize>>,
    disabled: Prop<bool>,
    axis: Prop<Axis>,
    connected: bool,
) {
    let parent = use_context::<ActionGroup>();
    let inherited = parent.as_ref().map(|g| g.size);
    let inactive = parent.map(|g| g.disabled);
    let group = ActionGroup {
        size: computed(move || {
            size.get()
                .or_else(|| inherited.map(|s| s.get()))
                .unwrap_or_default()
        }),
        disabled: computed(move || disabled.get() || inactive.is_some_and(|p| p.get())),
        focus: CollectionFocus::new(),
        connected: connected.then_some(axis),
    };
    let focus = group.focus.clone();
    effect(move || {
        if focus.focused.get().is_none() {
            return;
        }
        let keys = match axis.get() {
            Axis::Horizontal if layout_rtl() => ["right", "left"],
            Axis::Horizontal => ["left", "right"],
            Axis::Vertical => ["up", "down"],
        };
        for (key, step) in [
            (keys[0], "previous"),
            (keys[1], "next"),
            ("home", "home"),
            ("end", "end"),
        ] {
            let focus = focus.clone();
            bind(key, move || focus.step(step, true));
        }
    });
    provide_context(group);
}

#[derive(Clone, Debug, PartialEq, Props)]
pub struct ButtonGroupProps {
    pub label: Prop<SharedString>,
    pub children: Prop<Children>,
    #[prop(default=Axis::Horizontal)]
    pub orientation: Prop<Axis>,
    pub size: Prop<Option<ButtonSize>>,
    #[prop(default)]
    pub elevation: Prop<ButtonElevation>,
    #[prop(default)]
    pub is_disabled: Prop<bool>,
}
/// Connect adjacent buttons into a single keyboard stop.
#[component]
pub fn ButtonGroup(props: ButtonGroupProps) -> impl IntoElement {
    provide_actions(props.size, props.is_disabled, props.orientation, true);
    view()
        .role(AccessibilityRole::Group)
        .label(props.label)
        .self_start()
        .accessibility_orientation(move || Some(props.orientation.get()))
        .style_with(move |s| {
            let s = props.elevation.get().style(s);
            if props.orientation.get() == Axis::Horizontal {
                s.flex_row()
            } else {
                s.flex_col()
            }
        })
        .child(props.children)
}

#[derive(Clone, Debug, PartialEq, Props)]
pub struct ToolbarProps {
    pub label: Prop<SharedString>,
    pub start_content: Prop<Option<NodeContent>>,
    pub center_content: Prop<Option<NodeContent>>,
    pub end_content: Prop<Option<NodeContent>>,
    #[prop(default=Axis::Horizontal)]
    pub orientation: Prop<Axis>,
    pub size: Prop<Option<ButtonSize>>,
    #[prop(default=SpacingStep::from(1.))]
    pub gap: Prop<SpacingStep>,
    #[prop(default=SectionVariant::Transparent)]
    pub variant: Prop<SectionVariant>,
    #[prop(default)]
    pub dividers: Prop<Vec<SectionEdge>>,
}
/// A named action bar with start, center and end content.
#[component]
pub fn Toolbar(props: ToolbarProps, cx: Scope<NoEvent>) -> impl IntoElement {
    provide_actions(props.size, Prop::default(), props.orientation, false);
    provide_context(Some(BleedHost(cx.__host())));
    let center = move || props.center_content.get().as_ref().is_some_and(visible);
    let lane = move |content, key, align: Align| {
        view()
            .flex_row()
            .flex_wrap()
            .min_w(px(0.))
            .items_center()
            .gap(move || props.gap.get().points())
            .style_with(move |s| {
                let s = if center() && align != Align::Center {
                    s.flex_1()
                } else {
                    s
                };
                match align {
                    Align::Start => s.justify_start(),
                    Align::Center => s.justify_center(),
                    Align::End => s.justify_end(),
                }
            })
            .child(slot(content, cx.__host(), key))
    };
    crate::section()
        .variant(props.variant)
        .dividers(props.dividers)
        .padding(2.)
        .children(Some(NodeContent::new(move || {
            view()
                .role(AccessibilityRole::Toolbar)
                .label(props.label)
                .accessibility_orientation(move || Some(props.orientation.get()))
                .gap(move || props.gap.get().points())
                .style_with(move |s| {
                    if props.orientation.get() == Axis::Horizontal {
                        s.flex_row().flex_wrap().items_center().justify_between()
                    } else {
                        s.flex_col()
                    }
                })
                .child(lane(props.start_content, "startContent", Align::Start))
                .child(when(center, move || {
                    lane(props.center_content, "centerContent", Align::Center)
                }))
                .child(lane(props.end_content, "endContent", Align::End))
        })))
}
