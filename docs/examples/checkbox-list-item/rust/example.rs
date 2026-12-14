use astryx_nsh::{
    BadgeVariant, CheckboxListChangeHandler, CheckboxValue, ListItemAlign, NodeContent,
    StackDirection, SyncCallbackProp, badge, checkbox_list, checkbox_list_item, stack,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let selected = signal(vec![SharedString::new_static("email")]);
    let select_all_state = move || match selected.get().len() {
        0 => CheckboxValue::Unchecked,
        2 => CheckboxValue::Checked,
        _ => CheckboxValue::Indeterminate,
    };

    view().p(px(24.0)).child(
        stack()
            .direction(StackDirection::Vertical)
            .gap(3.0)
            .width(DefiniteLength::from(px(360.0)))
            .child(
                checkbox_list_item()
                    .label(NodeContent::from("Select all active channels"))
                    .description(Some(NodeContent::from(
                        "Standalone tri-state row controlling the list below",
                    )))
                    .is_checked(move || Some(select_all_state()))
                    .on_check(Some(SyncCallbackProp::new(move |checked: bool| {
                        if checked {
                            selected.set(vec![
                                SharedString::new_static("email"),
                                SharedString::new_static("push"),
                            ]);
                        } else {
                            selected.set(Vec::new());
                        }
                    })))
                    .end_content(Some(NodeContent::new(move || {
                        badge()
                            .label(move || NodeContent::from(format!("{}/2", selected.get().len())))
                            .variant(BadgeVariant::Neutral)
                    }))),
            )
            .child(
                checkbox_list()
                    .label("Notification channels")
                    .value(move || Some(selected.get()))
                    .on_change(Some(CheckboxListChangeHandler::new(
                        move |next: Vec<SharedString>| selected.set(next),
                    )))
                    .has_dividers(true)
                    .child(
                        checkbox_list_item()
                            .label(NodeContent::from("Email digest"))
                            .value("email")
                            .description(Some(NodeContent::from(
                                "Summary sent every Monday morning",
                            )))
                            .end_content(Some(NodeContent::new(|| {
                                badge()
                                    .label(NodeContent::from("Recommended"))
                                    .variant(BadgeVariant::Info)
                            })))
                            .align(ListItemAlign::Start),
                    )
                    .child(
                        checkbox_list_item()
                            .label(NodeContent::from("Push alerts"))
                            .value("push")
                            .description(Some(NodeContent::from(
                                "Real-time updates for mentions and replies",
                            ))),
                    )
                    .child(
                        checkbox_list_item()
                            .label(NodeContent::from("SMS fallback"))
                            .value("sms")
                            .description(Some(NodeContent::from(
                                "Requires a verified phone number",
                            )))
                            .is_disabled(true),
                    ),
            ),
    )
}
