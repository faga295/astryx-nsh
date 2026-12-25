use super::{
    chat::{slot, visible},
    collection_focus::{CollectionFocus, bind},
    field::local,
};
use crate::{
    ButtonElevation, ButtonSize, FieldSize, NodeContent, SectionEdge, SectionVariant, SpacingStep,
    theme,
};
use nsh_core::{
    element::{OrderWatch, layout_rtl, watch_order},
    geometry::Axis,
    prelude::*,
};
use std::{cell::RefCell, rc::Rc};

/// Cascaded element size provided by Toolbar and ButtonGroup for descendant controls.
#[derive(Clone, Copy)]
pub(crate) struct ElementSizeContext(pub Memo<FieldSize>);

#[derive(Clone)]
pub(super) struct ActionGroup {
    pub size: Memo<ButtonSize>,
    pub disabled: Memo<bool>,
    pub focus: CollectionFocus,
    pub axis: Prop<Axis>,
    pub connected: Option<Prop<Axis>>,
    pub reaches_disabled: bool,
    keep_disabled_stop: bool,
    members: Rc<RefCell<Vec<ElementRef>>>,
    members_changed: Signal<u64>,
    order: OrderWatch,
}

impl ActionGroup {
    pub fn register(&self, disabled: Memo<bool>) -> ElementRef {
        let node = self.focus.register(computed(|| false), disabled);
        self.members.borrow_mut().push(node);
        self.members_changed.update(|n| *n += 1);
        self.order.invalidate();
        let members = self.members.clone();
        let members_changed = self.members_changed;
        let order = self.order.clone();
        cleanup(move || {
            members.borrow_mut().retain(|item| *item != node);
            if let Some(n) = members_changed.try_get() {
                members_changed.try_set(n + 1);
                order.invalidate();
            }
        });
        node
    }

    /// Single keyboard Tab stop kept when every member in the group is disabled.
    pub fn disabled_fallback_stop(&self) -> Option<ElementRef> {
        if !self.keep_disabled_stop || self.focus.tab_stop().get().is_some() {
            return None;
        }
        self.members_changed.get();
        self.members.borrow().first().copied()
    }
}

pub(super) fn provide_actions(
    size: Prop<Option<ButtonSize>>,
    disabled: Prop<bool>,
    axis: Prop<Axis>,
    connected: bool,
    keep_disabled_stop: bool,
    reaches_disabled: bool,
) {
    let parent = use_context::<ActionGroup>();
    let inherited = parent.as_ref().map(|g| g.size);
    let inactive = parent.map(|g| g.disabled);
    let resolved_size = computed(move || {
        size.get()
            .or_else(|| inherited.map(|s| s.get()))
            .unwrap_or_default()
    });
    provide_context(ElementSizeContext(computed(move || match resolved_size.get() {
        ButtonSize::Sm => FieldSize::Sm,
        ButtonSize::Md => FieldSize::Md,
        ButtonSize::Lg => FieldSize::Lg,
    })));
    let members: Rc<RefCell<Vec<ElementRef>>> = Rc::new(RefCell::new(Vec::new()));
    let members_changed = signal(0_u64);
    let (read_order, write_order) = (members.clone(), members.clone());
    let order = watch_order(
        move || read_order.borrow().clone(),
        move |indices| {
            let prev = write_order.borrow().clone();
            *write_order.borrow_mut() = indices
                .iter()
                .filter_map(|&idx| prev.get(idx).copied())
                .collect();
            members_changed.update(|n| *n += 1);
        },
    );
    let group = ActionGroup {
        size: resolved_size,
        disabled: computed(move || disabled.get() || inactive.is_some_and(|p| p.get())),
        focus: CollectionFocus::new(),
        axis,
        connected: connected.then_some(axis),
        reaches_disabled,
        keep_disabled_stop,
        members,
        members_changed,
        order,
    };
    let focus = group.focus.clone();
    let members = group.members.clone();
    let members_changed = group.members_changed;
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
            let members = members.clone();
            bind(key, move || {
                if !reaches_disabled {
                    focus.step(step, true);
                    return;
                }
                let _ = members_changed.get_untracked();
                let nodes = members.borrow().clone();
                if nodes.is_empty() {
                    return;
                }
                let Some(at) = nodes
                    .iter()
                    .position(|node| Some(*node) == focus.focused.get_untracked())
                else {
                    return;
                };
                let len = nodes.len();
                let next = match step {
                    "home" => 0,
                    "end" => len - 1,
                    "previous" => (at + len - 1) % len,
                    _ => (at + 1) % len,
                };
                focus.go(nodes[next]);
            });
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
    provide_actions(
        props.size,
        props.is_disabled,
        props.orientation,
        true,
        true,
        false,
    );
    view()
        .role(AccessibilityRole::Group)
        .label(props.label)
        .items_stretch()
        .rounded(theme::radius_element)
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
    provide_actions(
        props.size,
        Prop::default(),
        props.orientation,
        false,
        true,
        true,
    );
    let has_start = move || props.start_content.get().as_ref().is_some_and(visible);
    let has_center = move || props.center_content.get().as_ref().is_some_and(visible);
    let has_end = move || props.end_content.get().as_ref().is_some_and(visible);
    let is_vertical = move || props.orientation.get() == Axis::Vertical;
    let lane = move |content, key, align: Align| {
        view()
            .min_w(px(0.))
            .gap(move || props.gap.get().points())
            .style_with(move |s| {
                if is_vertical() {
                    return s.flex_col().items_stretch();
                }
                let s = s.flex_row().flex_wrap().items_center();
                let s = if has_center() && align != Align::Center {
                    s.flex_1()
                } else if !has_center() && align == Align::Start && !has_end() {
                    s.flex_1()
                } else if !has_center() && align == Align::End {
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
        .padding_block(2.)
        .children(Some(NodeContent::new(move || {
            view()
                .role(AccessibilityRole::Toolbar)
                .label(props.label)
                .accessibility_orientation(move || Some(props.orientation.get()))
                .min_h(px(28.))
                .gap(move || props.gap.get().points())
                .style_with(move |s| {
                    if is_vertical() {
                        s.flex_col().items_stretch()
                    } else if has_center() {
                        s.flex_row().flex_wrap().items_center()
                    } else {
                        s.flex_row().flex_wrap().items_center().justify_between()
                    }
                })
                .child(when(
                    move || has_center() || has_start(),
                    move || lane(props.start_content, "startContent", Align::Start),
                ))
                .child(when(has_center, move || {
                    lane(props.center_content, "centerContent", Align::Center)
                }))
                .child(when(
                    move || has_center() || has_end(),
                    move || lane(props.end_content, "endContent", Align::End),
                ))
                .child(crate::visually_hidden(move || {
                    if is_vertical() {
                        local(
                            "Use Up and Down arrow keys to navigate",
                            "使用上下方向键导航",
                        )
                    } else {
                        local(
                            "Use Left and Right arrow keys to navigate",
                            "使用左右方向键导航",
                        )
                    }
                }))
        })))
}
