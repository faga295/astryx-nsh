use crate::theme;
use nsh_core::prelude::*;

#[derive(Debug, Clone, PartialEq, Props)]
pub struct CheckboxProps {
    /// Visible and accessible name of the option.
    pub label: Prop<SharedString>,
    /// The current value owned by the application.
    pub checked: Prop<bool>,
    /// Prevents changes.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

#[derive(Debug, Clone, PartialEq, Event)]
pub enum CheckboxEvent {
    /// Requests the next checked value.
    #[args(checked)]
    Change(bool),
}

/// A labeled, controlled checkbox with the Neutral medium indicator.
#[component]
pub fn Checkbox(props: CheckboxProps, cx: Scope<CheckboxEvent>) -> impl IntoElement {
    let checked = props.checked;
    nsh_base::checkbox()
        .accessibility_label(move || Some(props.label.get()))
        .checked(checked)
        .disabled(props.disabled)
        .on_change(move |next: &bool| cx.emit(CheckboxEvent::Change(*next)))
        .flex_row()
        .self_start()
        .items_center()
        .gap(px(8.))
        .min_h(px(32.))
        .rounded(px(6.))
        .focus_visible(|s| {
            s.outline(px(2.))
                .outline_offset(px(3.))
                .outline_color(theme::focus)
        })
        .hover(|s| s.opacity(0.86))
        .disabled_style(|s| s.opacity(0.5))
        .text_size(px(14.))
        .text_color(theme::foreground)
        .indicator_style(move |s| {
            s.w(px(24.))
                .h(px(24.))
                .rounded(px(6.))
                .justify_center()
                .items_center()
                .border_1()
                .border_color(move || {
                    if checked.get() {
                        theme::accent()
                    } else {
                        theme::border()
                    }
                })
                .bg(move || {
                    if checked.get() {
                        theme::accent()
                    } else {
                        theme::surface()
                    }
                })
        })
        .indicator(when(checked, || {
            view()
                .w(px(7.))
                .h(px(13.))
                .mt(px(-3.))
                .border_r(px(2.))
                .border_b(px(2.))
                .rotate(deg(45.))
                .border_color(theme::on_accent)
        }))
        .child(text(props.label))
}
