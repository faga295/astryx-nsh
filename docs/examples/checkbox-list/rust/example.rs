use astryx_nsh::{
    CheckboxListChangeHandler, NodeContent, checkbox_list, checkbox_list_item,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let value = signal(vec![SharedString::new_static("email")]);

    view().p(px(24.0)).child(
        checkbox_list()
            .label("Notification preferences")
            .description("Choose how you would like to be notified")
            .value(move || Some(value.get()))
            .on_change(Some(CheckboxListChangeHandler::new(
                move |next: Vec<SharedString>| value.set(next),
            )))
            .has_dividers(true)
            .child(
                checkbox_list_item()
                    .label(NodeContent::from("Email"))
                    .value("email")
                    .description(Some(NodeContent::from("Weekly digest every Monday"))),
            )
            .child(
                checkbox_list_item()
                    .label(NodeContent::from("Push notification"))
                    .value("push")
                    .description(Some(NodeContent::from("Instant alerts on your device"))),
            )
            .child(
                checkbox_list_item()
                    .label(NodeContent::from("SMS"))
                    .value("sms")
                    .description(Some(NodeContent::from("Standard messaging rates apply"))),
            ),
    )
}
