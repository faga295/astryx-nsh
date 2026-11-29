use astryx_nsh::{
    ButtonVariant, CheckboxChangeHandler, button, checkbox_input, dialog, dialog_header,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let open = signal(false);
    let draft = signal(false);
    let saved = signal(false);
    view()
        .gap(px(16.))
        .child(button("Settings").on_click(move || {
            draft.set(saved.get());
            open.set(true);
        }))
        .child(text(move || {
            if saved.get() {
                "Notifications on"
            } else {
                "Notifications off"
            }
        }))
        .child(preferences(open, draft, saved))
}

fn preferences(open: Signal<bool>, draft: Signal<bool>, saved: Signal<bool>) -> impl IntoElement {
    dialog("")
        .is_open(move || Some(open.get()))
        .on_open_change(move |next: &bool| open.set(*next))
        .child(dialog_header().title(astryx_nsh::NodeContent::element(text("Preferences"))))
        .child(
            checkbox_input("Notifications")
                .value(move || draft.get())
                .on_change(Some(CheckboxChangeHandler::new(move |checked, _| {
                    draft.set(checked)
                }))),
        )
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
