use crate::theme;
use nsh_core::prelude::*;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
pub enum ButtonVariant {
    #[default]
    Secondary,
    Primary,
    Ghost,
    Destructive,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
pub enum ControlSize {
    Sm,
    #[default]
    Md,
    Lg,
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct ButtonProps {
    /// Visible and accessible action label.
    pub label: Prop<SharedString>,
    #[prop(default)]
    /// Visual priority. Defaults to secondary.
    pub variant: Prop<ButtonVariant>,
    #[prop(default)]
    /// Control height. Defaults to md.
    pub size: Prop<ControlSize>,
    #[prop(default)]
    /// Suppress presses and dim the button.
    pub disabled: Prop<bool>,
}

#[derive(Debug, Clone, PartialEq, Event)]
pub enum ButtonEvent {
    /// Activated by a pointer or the keyboard.
    Press,
}

/// A momentary action that reads the root theme.
#[component]
pub fn Button(props: ButtonProps, cx: Scope<ButtonEvent>) -> impl IntoElement {
    let fill = move || match props.variant.get() {
        ButtonVariant::Secondary => theme::neutral(),
        ButtonVariant::Primary => theme::accent(),
        ButtonVariant::Ghost => AdaptiveColor::TRANSPARENT,
        ButtonVariant::Destructive => theme::danger(),
    };
    view()
        .role(AccessibilityRole::Button)
        .label(move || props.label.get())
        .focusable(true)
        .disabled(move || props.disabled.get())
        .self_start()
        .items_center()
        .justify_center()
        .min_h(move || {
            px(match props.size.get() {
                ControlSize::Sm => 28.0,
                ControlSize::Md => 32.0,
                ControlSize::Lg => 36.0,
            })
        })
        .px(px(12.))
        .rounded(px(10.))
        .bg(fill)
        .text_color(move || match props.variant.get() {
            ButtonVariant::Primary => theme::on_accent(),
            ButtonVariant::Destructive => theme::on_danger(),
            _ => theme::foreground(),
        })
        .text_size(px(14.))
        .font_weight(FontWeight::MEDIUM)
        .cursor_pointer()
        .hover(|s| s.opacity(0.86))
        .active(|s| s.opacity(0.75))
        .focus_visible(|s| {
            s.outline(px(2.))
                .outline_offset(px(3.))
                .outline_color(theme::focus)
        })
        .disabled_style(|s| s.opacity(0.5))
        .on_press(move || {
            if !props.disabled.get() {
                cx.emit(ButtonEvent::Press);
            }
        })
        .child(text(move || props.label.get()))
}
