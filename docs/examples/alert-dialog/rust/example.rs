use astryx_nsh::{ButtonVariant, alert_dialog, button};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let open = signal(false);

    view()
        .p(px(24.))
        .child(
            button("Delete item")
                .variant(ButtonVariant::Destructive)
                .on_click(move || open.set(true)),
        )
        .child(
            alert_dialog()
                .is_open(move || open.get())
                .title("Delete item?")
                .description(
                    "This action cannot be undone. The item and all its data will be permanently removed.",
                )
                .action_label("Delete")
                .on_open_change(move |next: &bool| open.set(*next))
                .on_action(move || open.set(false)),
        )
}
