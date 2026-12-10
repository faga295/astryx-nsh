use astryx_nsh::{
    ButtonVariant, SpacingStep, StackAlignment, StackDirection, StackWrap, ToastOptions,
    alert_dialog, button, stack, toast_viewport, use_toast,
};
use nsh_core::prelude::*;

#[component]
fn ButtonDemo() -> impl IntoElement {
    let show_toast = use_toast();
    let confirm_open = signal(false);

    view()
        .p(px(24.))
        .child(
            stack()
                .direction(StackDirection::Horizontal)
                .gap(SpacingStep::from(3.))
                .v_align(Some(StackAlignment::Center))
                .wrap(StackWrap::Wrap)
                .child(
                    button("Primary")
                        .variant(ButtonVariant::Primary)
                        .on_click(move || {
                            let _ = show_toast.show(ToastOptions::new(
                                "Demo: the primary action would run here",
                            ));
                        }),
                )
                .child(
                    button("Secondary")
                        .variant(ButtonVariant::Secondary)
                        .on_click(move || {
                            let _ = show_toast.show(ToastOptions::new(
                                "Demo: the secondary action would run here",
                            ));
                        }),
                )
                .child(
                    button("Ghost")
                        .variant(ButtonVariant::Ghost)
                        .on_click(move || {
                            let _ = show_toast
                                .show(ToastOptions::new("Demo: the ghost action would run here"));
                        }),
                )
                .child(
                    button("Destructive")
                        .variant(ButtonVariant::Destructive)
                        .on_click(move || confirm_open.set(true)),
                ),
        )
        .child(
            alert_dialog()
                .is_open(move || confirm_open.get())
                .title("Run the destructive action?")
                .description("This demo won't change anything.")
                .action_label("Continue")
                .on_open_change(move |next: &bool| confirm_open.set(*next))
                .on_action(move || {
                    confirm_open.set(false);
                    let _ = show_toast.show(ToastOptions::new(
                        "Demo: the destructive action would run here",
                    ));
                }),
        )
}

pub fn scene() -> impl IntoElement {
    toast_viewport().child(button_demo())
}
