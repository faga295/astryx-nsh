//! Single-choice radio or multi-choice checkbox group of [`SelectableCard`](super::interactive_card::SelectableCard)s.
use super::{
    checkbox_list::wrap_group_field,
    field::{effective_rtl, field_props, inline_row},
    interaction,
    selectable_card::{
        SelectableCardGroupContext, SelectableCardGroupOrientation, SelectableCardGroupState,
        SelectableCardGroupType, SelectableCardGroupValue, provide_selectable_card_group,
    },
};
use nsh_core::{
    geometry::Axis,
    keymap::When,
    prelude::*,
};
use std::rc::Rc;

field_props!(SelectableCardGroupProps {
    /// The chosen value (`single`/`singleClearable`) or values (`multiple`).
    pub value: Prop<SelectableCardGroupValue>,
    /// Selection semantics: `single` (default), `singleClearable`, or `multiple`.
    #[prop(default, rename = "type")]
    pub selection_type: Prop<SelectableCardGroupType>,
    /// Optional form name for the group's value.
    pub html_name: Prop<Option<SharedString>>,
    /// `horizontal` (default) wraps cards in rows; `vertical` stacks them.
    #[prop(default)]
    pub orientation: Prop<SelectableCardGroupOrientation>,
    /// SelectableCard children, each with a `value`.
    pub children: Prop<Children>,
});

#[derive(Debug, Clone, PartialEq, Event)]
pub enum SelectableCardGroupEvent {
    /// The newly chosen value or values, or `null` when a clearable choice is cleared.
    #[args(event)]
    Change(SelectableCardGroupValue),
}

/// A set of selectable cards with the semantics of its selection: one choice
/// is a radio group (one tab stop, arrow keys, position spoken), several are a
/// group of checkboxes.
#[component]
pub fn SelectableCardGroup(
    props: SelectableCardGroupProps,
    cx: Scope<SelectableCardGroupEvent>,
) -> impl IntoElement {
    let field = props.field();
    let emit = Rc::new(move |next: SelectableCardGroupValue| {
        cx.emit(SelectableCardGroupEvent::Change(next));
    });
    let state = SelectableCardGroupState::new(
        props.selection_type,
        props.value,
        props.is_disabled,
        emit,
    );
    provide_selectable_card_group(SelectableCardGroupContext::new(state.clone()));

    let nav = state.clone();
    effect(move || {
        if nav.focused.get().is_none() || props.is_disabled.get() || nav.is_multiple() {
            return;
        }
        let (left_dir, right_dir) = if effective_rtl() {
            ("next", "prev")
        } else {
            ("prev", "next")
        };
        let keys: [(&str, &str); 6] = [
            ("left", left_dir),
            ("right", right_dir),
            ("up", "prev"),
            ("down", "next"),
            ("home", "home"),
            ("end", "end"),
        ];
        for (key, dir) in keys {
            let nav = nav.clone();
            on_key_with(
                key,
                nsh_core::element::KeyOptions {
                    when: When::NotEditing,
                    repeat: true,
                    for_focus: true,
                    ..Default::default()
                },
                move |_| nav.step(dir),
            );
        }
    });

    let description = move || {
        interaction::disabled_accessibility_description(
            props.is_disabled.get(),
            None,
            field.description(None, false),
        )
    };
    let group = view()
        .role(move || {
            if state.is_multiple() {
                AccessibilityRole::Group
            } else {
                AccessibilityRole::Radiogroup
            }
        })
        .label(move || field.name())
        .optional_accessibility_description(description)
        .accessibility_orientation(move || {
            Some(match props.orientation.get() {
                SelectableCardGroupOrientation::Horizontal => Axis::Horizontal,
                SelectableCardGroupOrientation::Vertical => Axis::Vertical,
            })
        })
        .project_data("disabled", move || props.is_disabled.get())
        .style_with(move |s| match props.orientation.get() {
            SelectableCardGroupOrientation::Horizontal => {
                let s = inline_row(s, effective_rtl());
                s.flex_wrap().gap(px(12.))
            }
            SelectableCardGroupOrientation::Vertical => s.flex_col().gap(px(12.)),
        })
        .child(props.children);

    wrap_group_field(field, group, cx.__host())
}
