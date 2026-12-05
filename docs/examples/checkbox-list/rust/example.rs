use astryx_nsh::{
    CheckboxListChangeHandler, CheckboxValue, NodeContent, SyncCallbackProp, badge, checkbox_list,
    checkbox_list_item,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let selected = signal(vec![SharedString::new_static("email")]);
    let select_all = signal(CheckboxValue::Indeterminate);

    view()
        .w(px(384.))
        .gap(px(16.))
        .child(
            checkbox_list()
                .label("Notification channels")
                .description("Choose how you receive project updates.")
                .has_dividers(true)
                .value(move || Some(selected.get()))
                .on_change(Some(CheckboxListChangeHandler::new(
                    move |next: Vec<SharedString>| selected.set(next),
                )))
                .child(
                    checkbox_list_item()
                        .label(NodeContent::from("Email"))
                        .value("email")
                        .description(Some(NodeContent::from("Daily summary at 9:00")))
                        .end_content(Some(NodeContent::new(|| badge().label("Default")))),
                )
                .child(
                    checkbox_list_item()
                        .label(NodeContent::from("Push"))
                        .value("push")
                        .description(Some(NodeContent::from(
                            "Instant alerts on desktop and mobile",
                        ))),
                )
                .child(
                    checkbox_list_item()
                        .label(NodeContent::from("SMS"))
                        .value("sms")
                        .description(Some(NodeContent::from(
                            "Unavailable for this workspace plan",
                        )))
                        .is_disabled(true),
                ),
        )
        .child(text(move || {
            let items = selected.get();
            if items.is_empty() {
                "Selected: none".to_owned()
            } else {
                let joined = items
                    .iter()
                    .map(|item| item.as_ref())
                    .collect::<Vec<_>>()
                    .join(", ");
                format!("Selected: {joined}")
            }
        }))
        .child(
            checkbox_list().label("Standalone tri-state").child(
                checkbox_list_item()
                    .label(NodeContent::from("Select all alerts"))
                    .description(Some(NodeContent::from(
                        "Cycles indeterminate -> checked -> unchecked",
                    )))
                    .is_checked(move || Some(select_all.get()))
                    .on_check(Some(SyncCallbackProp::new(move |next: bool| {
                        select_all.set(next.into());
                    }))),
            ),
        )
        .child(text(move || match select_all.get() {
            CheckboxValue::Unchecked => "Standalone: false",
            CheckboxValue::Checked => "Standalone: true",
            CheckboxValue::Indeterminate => "Standalone: indeterminate",
        }))
}
