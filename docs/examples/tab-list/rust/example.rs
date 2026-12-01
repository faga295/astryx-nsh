use astryx_nsh::{TabMenuOption, tab, tab_list, tab_menu};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let page = signal(SharedString::from("inbox"));
    view()
        .gap(px(16.))
        .child(
            tab_list()
                .accessibility_label("Workspace")
                .has_divider(true)
                .value(move || page.get())
                .on_change(move |value: &SharedString| page.set(value.clone()))
                .child(tab().value("inbox").label("Inbox"))
                .child(tab().value("sent").label("Sent"))
                .child(tab_menu().label("More").options(vec![
                    TabMenuOption {
                        value: "drafts".into(),
                        label: "Drafts".into(),
                        icon: None,
                    },
                    TabMenuOption {
                        value: "archive".into(),
                        label: "Archive".into(),
                        icon: None,
                    },
                ])),
        )
        .child(text(move || page.get()))
}
