use astryx_nsh::{
    ButtonVariant, IconColor, NodeContent, SpacingStep, StackAlignment, StackDirection, StackWrap,
    ToastOptions, button, button_group, icon, icon_button, stack, toast_viewport, use_toast,
};
use nsh_core::prelude::*;

#[component]
fn ButtonGroupDemo() -> impl IntoElement {
    let show_toast = use_toast();

    view().p(px(24.)).child(
        stack()
            .direction(StackDirection::Horizontal)
            .gap(SpacingStep::from(6.))
            .v_align(Some(StackAlignment::Center))
            .wrap(StackWrap::Wrap)
            .child(
                button_group()
                    .label("Clipboard actions")
                    .child(
                        button("Copy")
                            .icon(Some(NodeContent::new(|| icon("copy"))))
                            .on_click(move || {
                                let _ = show_toast.show(ToastOptions::new(
                                    "Demo: the selection would be copied here",
                                ));
                            }),
                    )
                    .child(
                        button("Cut")
                            .icon(Some(NodeContent::new(|| icon("edit"))))
                            .on_click(move || {
                                let _ = show_toast.show(ToastOptions::new(
                                    "Demo: the selection would be cut here",
                                ));
                            }),
                    )
                    .child(
                        button("Paste")
                            .icon(Some(NodeContent::new(|| icon("document"))))
                            .on_click(move || {
                                let _ = show_toast.show(ToastOptions::new(
                                    "Demo: the clipboard would be pasted here",
                                ));
                            }),
                    ),
            )
            .child(
                button_group()
                    .label("Save options")
                    .child(
                        button("Save")
                            .variant(ButtonVariant::Primary)
                            .on_click(move || {
                                let _ = show_toast.show(ToastOptions::new(
                                    "Demo: your changes would be saved here",
                                ));
                            }),
                    )
                    .child(
                        icon_button(
                            "Save options",
                            NodeContent::new(|| icon("chevronDown").color(IconColor::Inherit)),
                        )
                        .variant(ButtonVariant::Primary)
                        .on_click(move || {
                            let _ = show_toast.show(ToastOptions::new(
                                "Demo: more ways to save would open here",
                            ));
                        }),
                    ),
            ),
    )
}

pub fn scene() -> impl IntoElement {
    toast_viewport().child(button_group_demo())
}
