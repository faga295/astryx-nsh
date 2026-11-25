use crate::theme;
use nsh_core::prelude::*;

/// The Neutral size of a checkbox indicator and its row.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PropEnum)]
pub enum CheckboxSize {
    /// A compact checkbox for dense lists.
    Sm,
    /// The default size.
    #[default]
    Md,
}

impl CheckboxSize {
    fn indicator(self) -> Points {
        px(match self {
            Self::Sm => 20.0,
            Self::Md => 24.0,
        })
    }

    fn row(self) -> Points {
        px(match self {
            Self::Sm => 28.0,
            Self::Md => 32.0,
        })
    }
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct CheckboxProps {
    /// Visible and accessible name of the option.
    pub label: Prop<SharedString>,
    /// The current value owned by the application.
    pub checked: Prop<bool>,
    /// Show a mixed selection. Activation requests a checked value.
    #[prop(default)]
    pub indeterminate: Prop<bool>,
    /// The indicator and row size. Defaults to md.
    #[prop(default)]
    pub size: Prop<CheckboxSize>,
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

/// A labeled, controlled checkbox for checked, unchecked, and mixed choices.
#[component]
pub fn Checkbox(props: CheckboxProps, cx: Scope<CheckboxEvent>) -> impl IntoElement {
    let marked = move || props.checked.get() || props.indeterminate.get();
    nsh_base::checkbox()
        .accessibility_label(move || Some(props.label.get()))
        .checked(props.checked)
        .indeterminate(props.indeterminate)
        .disabled(props.disabled)
        .on_change(move |next: &bool| cx.emit(CheckboxEvent::Change(*next)))
        .flex_row()
        .self_start()
        .items_center()
        .gap(px(8.))
        .min_h(move || props.size.get().row())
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
            s.size(props.size.get().indicator())
                .flex_shrink_0()
                .rounded(px(6.))
                .justify_center()
                .items_center()
                .border_1()
                .border_color(move || {
                    if marked() {
                        theme::accent()
                    } else {
                        theme::border()
                    }
                })
                .bg(move || {
                    if marked() {
                        theme::accent()
                    } else {
                        theme::surface()
                    }
                })
        })
        .indicator(
            when(props.indeterminate, || {
                view()
                    .w(relative(0.5))
                    .h(px(2.))
                    .rounded_full()
                    .bg(theme::on_accent)
            })
            .otherwise(move || {
                when(props.checked, || {
                    view()
                        .w(px(7.))
                        .h(px(13.))
                        .mt(px(-3.))
                        .border_r(px(2.))
                        .border_b(px(2.))
                        .rotate(deg(45.))
                        .border_color(theme::on_accent)
                })
            }),
        )
        .child(text(props.label))
}
