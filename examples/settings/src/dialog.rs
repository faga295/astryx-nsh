use super::checkbox::notification_option;
use astryx_nsh::{ButtonVariant, DialogPadding, button, dialog, dialog_header};
use nsh_core::prelude::*;

pub fn preferences(
    open: Signal<bool>,
    draft: Signal<bool>,
    saved: Signal<bool>,
) -> impl IntoElement {
    dialog()
        .is_open(open)
        .padding(DialogPadding::Four)
        .on_open_change(move |is_open: &bool| open.set(*is_open))
        .header(
            dialog_header("Preferences").on_open_change(move |is_open: &bool| open.set(*is_open)),
        )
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
