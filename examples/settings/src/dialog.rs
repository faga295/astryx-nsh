use super::checkbox::notification_option;
use astryx_nsh::{ButtonVariant, button, dialog};
use nsh_core::prelude::*;

pub fn preferences(
    open: Signal<bool>,
    draft: Signal<bool>,
    saved: Signal<bool>,
) -> impl IntoElement {
    dialog("Preferences")
        .open(move || open.get())
        .on_dismiss(move || open.set(false))
        .child(notification_option(draft))
        .child(button("Cancel").on_click(move || open.set(false)))
        .child(
            button("Save")
                .variant(ButtonVariant::Primary)
                .on_click(move || {
                    saved.set(draft.get());
                    open.set(false);
                }),
        )
}
