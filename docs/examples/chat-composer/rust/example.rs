use astryx_nsh::{NodeContent, chat_composer, chat_composer_drawer};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let draft = signal(SharedString::default());
    let sent = signal(SharedString::default());
    let working = signal(false);
    view()
        .gap(px(12.))
        .child(
            chat_composer()
                .value(move || Some(draft.get()))
                .on_change(move |value: &SharedString| draft.set(value.clone()))
                .is_disabled(working)
                .is_stop_shown(working)
                .on_stop(move || working.set(false))
                .on_submit(move |value: &SharedString| {
                    sent.set(value.clone());
                    working.set(true);
                })
                .drawer(Some(NodeContent::new(|| {
                    chat_composer_drawer()
                        .count(Some(1))
                        .label(Some(SharedString::from("Attachments")))
                        .children(NodeContent::from("README.md"))
                }))),
        )
        .child(text(move || {
            if working.get() {
                format!("Responding to {}", sent.get())
            } else {
                "Ready".into()
            }
        }))
}
