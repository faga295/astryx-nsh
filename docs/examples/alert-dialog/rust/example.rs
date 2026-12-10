use astryx_nsh::alert_dialog;
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let confirm_open = signal(false);

    view()
        .p(px(24.))
        .child(
            alert_dialog()
                .is_open(true)
                .is_inline(true)
                .title("Delete item?")
                .description(
                    "This action cannot be undone. The item and all its data will be permanently removed.",
                )
                .action_label("Delete")
                .on_open_change(|_: &bool| {})
                .on_action(move || confirm_open.set(true)),
        )
        .child(
            alert_dialog()
                .is_open(move || confirm_open.get())
                .title("Delete item?")
                .description(
                    "This action cannot be undone. The item and all its data will be permanently removed.",
                )
                .action_label("Delete")
                .on_open_change(move |next: &bool| confirm_open.set(*next))
                .on_action(move || confirm_open.set(false)),
        )
}
