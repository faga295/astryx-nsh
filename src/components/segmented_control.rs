use super::chat::slot;
use crate::{ButtonSize, NodeContent, TabListLayout, theme};
use nsh_core::prelude::*;

#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SegmentedControlProps {
    /// Selected item value, owned by the caller.
    pub value: Prop<SharedString>,
    /// Accessible name of the group.
    pub label: Prop<SharedString>,
    #[prop(default)]
    pub size: Prop<ButtonSize>,
    #[prop(default)]
    pub layout: Prop<TabListLayout>,
    #[prop(default)]
    pub is_disabled: Prop<bool>,
    pub disabled_message: Prop<Option<SharedString>>,
    pub children: Prop<Children>,
}

#[derive(Debug, Clone, PartialEq, Event)]
pub enum SegmentedControlEvent {
    #[args(event)]
    Change(SharedString),
}

#[derive(Clone, Copy)]
struct Segments {
    props: SegmentedControlProps,
    cx: Scope<SegmentedControlEvent>,
}

/// A single-choice row of connected segments.
#[component]
pub fn SegmentedControl(
    props: SegmentedControlProps,
    cx: Scope<SegmentedControlEvent>,
) -> impl IntoElement {
    provide_context(Segments { props, cx });
    nsh_base::radio_group()
        .accessibility_label(move || Some(props.label.get()))
        .flex_row()
        .items_stretch()
        .p(px(2.))
        .gap(px(2.))
        .max_w(relative(1.))
        .rounded(px(10.))
        .bg(theme::neutral)
        .app_class(move || {
            Some(
                if props.layout.get() == TabListLayout::Fill {
                    "h-fit"
                } else {
                    "w-fit h-fit"
                }
                .into(),
            )
        })
        .style_when(
            move || props.layout.get() == TabListLayout::Fill,
            |s| s.self_stretch(),
        )
        .child(props.children)
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct SegmentedControlItemProps {
    pub value: Prop<SharedString>,
    pub label: Prop<SharedString>,
    #[prop(default)]
    pub is_label_hidden: Prop<bool>,
    pub icon: Prop<Option<NodeContent>>,
    #[prop(default)]
    pub is_disabled: Prop<bool>,
}

/// One radio option in a SegmentedControl.
#[component]
pub fn SegmentedControlItem(
    props: SegmentedControlItemProps,
    cx: Scope<NoEvent>,
) -> impl IntoElement {
    let Segments {
        props: group,
        cx: owner,
    } = use_context().expect("SegmentedControlItem requires a SegmentedControl");
    let selected = move || group.value.get() == props.value.get();
    let disabled = move || group.is_disabled.get() || props.is_disabled.get();
    theme::bind_surface_foreground_boundary(move || !selected());
    let tip = move || {
        if group.is_disabled.get() {
            group.disabled_message.get().unwrap_or_default()
        } else if props.is_label_hidden.get() {
            props.label.get()
        } else {
            SharedString::default()
        }
    };
    let contents = view()
        .items_center()
        .justify_center()
        .min_w(px(0.))
        .flex_row()
        .gap(px(4.))
        .child(slot(props.icon, cx.__host(), "icon"))
        .child(when(
            move || !props.is_label_hidden.get(),
            move || text(props.label).min_w(px(0.)).truncate(),
        ))
        .tooltip(super::field::tip(tip));
    nsh_base::radio()
        .checked(selected)
        .disabled(disabled)
        .accessibility_label(move || Some(props.label.get()))
        .style_when(
            move || selected() || !theme::inherits_surface_foreground(),
            |s| s.text_color(theme::foreground),
        )
        .style_when(
            move || group.layout.get() == TabListLayout::Fill,
            |s| s.flex_1(),
        )
        .min_w(px(0.))
        .items_center()
        .justify_center()
        .px(px(8.))
        .rounded(px(8.))
        .h(move || {
            px(match group.size.get() {
                ButtonSize::Sm => 24.,
                ButtonSize::Md => 28.,
                ButtonSize::Lg => 32.,
            })
        })
        .style_when(selected, |s| s.bg(theme::surface))
        .style_when(disabled, |s| s.opacity(0.5))
        .focus_visible(|s| s.outline(px(2.)).outline_color(theme::focus))
        .on_change(move |_: &bool| {
            if !disabled() {
                owner.emit(SegmentedControlEvent::Change(props.value.get_untracked()));
            }
        })
        .child(contents)
}
