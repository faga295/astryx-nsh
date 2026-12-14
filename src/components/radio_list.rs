use super::{
    chat::slot,
    field::{FieldLabelIds, field_props},
};
use crate::{CheckboxSize, ListItemAlign, NodeContent, theme};
use nsh_core::{geometry::Axis, prelude::*};

field_props!(RadioListProps {
    pub value: Prop<SharedString>,
    #[prop(default = Axis::Vertical)] pub orientation: Prop<Axis>,
    #[prop(default)] pub size: Prop<CheckboxSize>,
    pub disabled_message: Prop<Option<SharedString>>,
    pub html_name: Prop<Option<SharedString>>,
    pub children: Prop<Children>,
});
#[derive(Debug, Clone, PartialEq, Event)]
pub enum RadioListEvent {
    #[args(event)]
    Change(SharedString),
}
#[derive(Clone, Copy)]
struct RadioSet {
    current: Prop<SharedString>,
    disabled: Prop<bool>,
    size: Prop<CheckboxSize>,
    disabled_message: Prop<Option<SharedString>>,
    cx: Scope<RadioListEvent>,
}

#[component]
pub fn RadioList(props: RadioListProps, cx: Scope<RadioListEvent>) -> impl IntoElement {
    let field = props.field();
    provide_context(RadioSet {
        current: props.value,
        disabled: props.is_disabled,
        size: props.size,
        disabled_message: props.disabled_message,
        cx,
    });
    let root = element_ref();
    let group = nsh_base::radio_group()
        .accessibility_label(move || Some(field.name()))
        .style_with(move |s| {
            if props.orientation.get() == Axis::Horizontal {
                s.flex_row().flex_wrap()
            } else {
                s.flex_col()
            }
        })
        .gap(px(8.))
        .child(props.children);
    let control = view()
        .element_ref(&root)
        .tooltip(super::field::tip(move || {
            props
                .disabled_message
                .get()
                .filter(|_| props.is_disabled.get())
                .unwrap_or_default()
        }))
        .child(group);
    field.wrap(
        control,
        move || root.focus(),
        None,
        FieldLabelIds::default(),
        cx.__host(),
    )
}

#[derive(Clone, Debug, PartialEq, Props)]
pub struct RadioListItemProps {
    pub label: Prop<NodeContent>,
    pub value: Prop<SharedString>,
    pub description: Prop<Option<NodeContent>>,
    pub start_content: Prop<Option<NodeContent>>,
    pub end_content: Prop<Option<NodeContent>>,
    pub accessibility_label: Prop<Option<SharedString>>,
    #[prop(default)]
    pub is_disabled: Prop<bool>,
    #[prop(default)]
    pub align: Prop<ListItemAlign>,
}

#[component]
pub fn RadioListItem(props: RadioListItemProps, cx: Scope<NoEvent>) -> impl IntoElement {
    let group = use_context::<RadioSet>().expect("RadioListItem requires a RadioList");
    let checked = move || group.current.get() == props.value.get();
    let disabled = move || props.is_disabled.get() || group.disabled.get();
    let name = move || {
        props
            .accessibility_label
            .get()
            .or_else(|| super::text::scalar_text(&props.label.get()).map(Into::into))
    };
    let mark = view()
        .rounded_full()
        .border_1()
        .items_center()
        .justify_center()
        .flex_shrink_0()
        .size(move || {
            if group.size.get() == CheckboxSize::Sm {
                px(20.)
            } else {
                px(24.)
            }
        })
        .border_color(move || {
            if checked() {
                theme::accent()
            } else {
                theme::control_border()
            }
        })
        .child(when(checked, || {
            view().size(px(10.)).rounded_full().bg(theme::accent)
        }))
        .accessibility_elements_hidden(true);
    let description = move || {
        props
            .description
            .get()
            .map(|n| n.plain_text())
            .filter(|s| !s.is_empty())
    };
    let label = view()
        .min_w(px(0.))
        .flex_1()
        .text_color(theme::foreground)
        .child(dynamic(move || {
            props.label.get().render(cx.__host(), "label")
        }))
        .child(
            view()
                .text_color(theme::secondary_foreground)
                .child(slot(props.description, cx.__host(), "description")),
        );
    nsh_base::radio()
        .checked(checked)
        .disabled(disabled)
        .accessibility_label(name)
        .text_color(theme::foreground)
        .flex_row()
        .gap(px(8.))
        .items_center()
        .style_with(move |s| {
            if props.align.get() == ListItemAlign::Center {
                s
            } else {
                s.items_start()
            }
        })
        .style_when(disabled, |s| s.opacity(0.5))
        .focus_visible(|s| s.outline(px(2.)).outline_color(theme::focus))
        .on_change(move |_: &bool| {
            if !disabled() {
                group
                    .cx
                    .emit(RadioListEvent::Change(props.value.get_untracked()));
            }
        })
        .child(mark)
        .child(slot(props.start_content, cx.__host(), "startContent"))
        .child(label)
        .child(slot(props.end_content, cx.__host(), "endContent"))
        .child(when(
            move || {
                group.disabled.get()
                    && group.disabled_message.get().is_some()
                    && description().is_none()
            },
            move || {
                crate::visually_hidden(move || {
                    NodeContent::from(group.disabled_message.get().unwrap_or_default())
                })
            },
        ))
}
