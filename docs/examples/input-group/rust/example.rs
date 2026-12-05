use astryx_nsh::{
    ButtonSize, ButtonVariant, FieldSize, InputStatus, InputStatusType, NodeContent,
    TextEntryChangeHandler, button, input_group, input_group_text, text_input,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let domain = signal(SharedString::new_static("acme"));
    let saved = signal(SharedString::new_static("acme.astryx.app"));
    let size = signal(FieldSize::Md);

    let size_button = move |label: &'static str, target: FieldSize| {
        button(label)
            .size(ButtonSize::Sm)
            .variant(move || {
                if size.get() == target {
                    ButtonVariant::Primary
                } else {
                    ButtonVariant::Secondary
                }
            })
            .on_click(move || size.set(target))
    };

    view()
        .w(px(384.))
        .gap(px(16.))
        .child(
            view()
                .flex_row()
                .gap(px(8.))
                .child(size_button("Small", FieldSize::Sm))
                .child(size_button("Medium", FieldSize::Md))
                .child(size_button("Large", FieldSize::Lg)),
        )
        .child(
            input_group()
                .label("Workspace domain")
                .description(
                    "Size and disabled state propagate to nested inputs, addons, and buttons.",
                )
                .size(move || Some(size.get()))
                .status(move || {
                    if domain.get().trim().is_empty() {
                        Some(InputStatus {
                            r#type: InputStatusType::Error,
                            message: Some("Enter a subdomain before saving.".into()),
                        })
                    } else {
                        None
                    }
                })
                .child(input_group_text().children(NodeContent::from("https://")))
                .child(
                    text_input("Domain")
                        .is_label_hidden(true)
                        .value(domain)
                        .on_change(Some(TextEntryChangeHandler::new(move |(next, _)| {
                            domain.set(next);
                        }))),
                )
                .child(input_group_text().children(NodeContent::from(".astryx.app")))
                .child(
                    button("Save")
                        .variant(ButtonVariant::Primary)
                        .on_click(move || {
                            let current = domain.get();
                            let trimmed = current.trim();
                            if !trimmed.is_empty() {
                                saved.set(format!("{trimmed}.astryx.app").into());
                            }
                        }),
                ),
        )
        .child(
            input_group()
                .label("Locked endpoint")
                .is_disabled(true)
                .child(input_group_text().children(NodeContent::from("https://")))
                .child(
                    text_input("Read-only host")
                        .is_label_hidden(true)
                        .value("api.astryx.app"),
                )
                .child(button("Copy")),
        )
        .child(text(move || format!("Saved: https://{}", saved.get())))
}
