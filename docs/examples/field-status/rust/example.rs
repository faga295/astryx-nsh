use astryx_nsh::{
    ButtonSize, ButtonVariant, FieldStatusVariant, InputStatusType, button, field_status, theme,
};
use nsh_core::prelude::*;

fn status_message(status: InputStatusType) -> SharedString {
    SharedString::new_static(match status {
        InputStatusType::Error => "Workspace slug is already taken.",
        InputStatusType::Warning => "Caps Lock is enabled.",
        InputStatusType::Success => "Workspace slug is available.",
    })
}

pub fn scene() -> impl IntoElement {
    let status_type = signal(InputStatusType::Error);

    let mode_button = move |label: &'static str, target: InputStatusType| {
        button(label)
            .size(ButtonSize::Sm)
            .variant(move || {
                if status_type.get() == target {
                    ButtonVariant::Primary
                } else {
                    ButtonVariant::Secondary
                }
            })
            .on_click(move || status_type.set(target))
    };

    view()
        .w(px(320.))
        .gap(px(16.))
        .child(
            view()
                .flex_row()
                .gap(px(8.))
                .child(mode_button("Error", InputStatusType::Error))
                .child(mode_button("Warning", InputStatusType::Warning))
                .child(mode_button("Success", InputStatusType::Success)),
        )
        .child(
            view()
                .gap(px(4.))
                .child(text("Detached variant"))
                .child(
                    field_status()
                        .id("detached-status")
                        .status_type(status_type)
                        .message(move || status_message(status_type.get()))
                        .variant(FieldStatusVariant::Detached),
                ),
        )
        .child(
            view()
                .child(
                    view()
                        .rounded(px(8.))
                        .border_1()
                        .border_color(theme::border)
                        .bg(theme::surface)
                        .px(px(12.))
                        .py(px(8.))
                        .child(text("workspace-alpha")),
                )
                .child(
                    field_status()
                        .id("attached-status")
                        .status_type(status_type)
                        .message(move || status_message(status_type.get()))
                        .variant(FieldStatusVariant::Attached),
                ),
        )
}
