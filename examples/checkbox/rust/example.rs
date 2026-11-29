use std::time::Duration;

use astryx_nsh::{
    CheckboxChangeAction, CheckboxChangeHandler, CheckboxFocusHandler, CheckboxInputSize,
    CheckboxValue, InputStatus, InputStatusType, button, checkbox_input,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let enabled = signal(false);
    let all_selected = signal(CheckboxValue::Indeterminate);
    let saved = signal(false);
    let fail_next = signal(false);
    let attempts = signal(0);
    let cancelled = signal(0);
    let cancelled_actions = signal(0);
    let action_state = signal(String::from("Ready to save"));
    let focus_state = signal("Not focused");
    view()
        .gap(px(12.))
        .child(
            checkbox_input("Notifications")
                .value(move || enabled.get())
                .on_change(Some(CheckboxChangeHandler::new(move |checked, _| {
                    enabled.set(checked)
                })))
                .on_focus(Some(CheckboxFocusHandler::new(move |_| {
                    focus_state.set("Notifications focused")
                })))
                .on_blur(Some(CheckboxFocusHandler::new(move |_| {
                    focus_state.set("Notifications blurred")
                }))),
        )
        .child(text(move || if enabled.get() { "On" } else { "Off" }))
        .child(text(move || focus_state.get()))
        .child(
            checkbox_input("Select all files")
                .size(CheckboxInputSize::Sm)
                .value(all_selected)
                .on_change(Some(CheckboxChangeHandler::new(move |checked, _| {
                    all_selected.set(checked.into())
                }))),
        )
        .child(
            checkbox_input("Required by your organization")
                .value(CheckboxValue::Checked)
                .is_disabled(true)
                .disabled_message(Some("Managed by your administrator".into())),
        )
        .child(
            checkbox_input("Read-only preference")
                .value(CheckboxValue::Checked)
                .is_read_only(true),
        )
        .child(
            checkbox_input("Loading preference")
                .value(CheckboxValue::Unchecked)
                .is_loading(true),
        )
        .child(
            checkbox_input("Cancelled update")
                .value(CheckboxValue::Unchecked)
                .on_change(Some(CheckboxChangeHandler::new(move |_, event| {
                    event.prevent_default();
                    cancelled.update(|count| *count += 1);
                })))
                .change_action(Some(CheckboxChangeAction::new(move |_, _| async move {
                    cancelled_actions.update(|count| *count += 1);
                    Ok(())
                }))),
        )
        .child(text(move || {
            format!(
                "Cancelled: {}; actions: {}",
                cancelled.get(),
                cancelled_actions.get()
            )
        }))
        .child(
            checkbox_input("Save preference")
                .html_name(Some("preference".into()))
                .width(Some(relative(1.)))
                .label_icon(astryx_nsh::NodeContent::from("check"))
                .value(move || saved.get())
                .description(Some(
                    "The optimistic value is shown until saving finishes.".into(),
                ))
                .on_change(Some(CheckboxChangeHandler::new(move |checked, _| {
                    action_state.set(format!("Requested {checked}; field preference"));
                })))
                .change_action(Some(CheckboxChangeAction::new(
                    move |checked, _| async move {
                        attempts.update(|count| *count += 1);
                        action_state.set(format!("Saving {checked}; attempt {}", attempts.get()));
                        timer(Duration::from_millis(1000)).await;
                        if fail_next.get() {
                            fail_next.set(false);
                            action_state.set("Save failed; try again".into());
                            return Err("Example save failed".into());
                        }
                        saved.set(checked);
                        action_state.set(
                            if checked {
                                "Preference saved: on"
                            } else {
                                "Preference saved: off"
                            }
                            .into(),
                        );
                        Ok(())
                    },
                ))),
        )
        .child(text(move || action_state.get()))
        .child(button("Fail next save").on_click(move || fail_next.set(true)))
        .child(
            checkbox_input("Hidden option")
                .value(CheckboxValue::Checked)
                .is_label_hidden(true)
                .description(Some("The label and description remain accessible.".into()))
                .is_optional(true)
                .is_required(true)
                .status(Some(InputStatus {
                    r#type: InputStatusType::Success,
                    message: Some("Selection confirmed".into()),
                })),
        )
}
