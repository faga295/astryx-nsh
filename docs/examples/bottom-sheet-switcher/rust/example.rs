use astryx_nsh::{
    BottomSheetHeight, DialogPurpose, NodeContent, SpacingStep, SyncCallbackProp, bottom_sheet,
    bottom_sheet_switcher, button, divider, heading, section, text, v_stack,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let active = signal(Some(SharedString::from("details")));
    let details_next = active;
    let preferences_back = active;
    let preferences_next = active;
    let confirm_done = active;
    view()
        .p(px(24.))
        .child(button("Start setup").on_click(move || {
            active.set(Some(SharedString::from("details")));
        }))
        .child(text(move || {
            active
                .get()
                .map(|value| value.to_string())
                .unwrap_or_else(|| "closed".to_owned())
        }))
        .child(
            bottom_sheet_switcher()
                .active_sheet(active)
                .on_active_sheet_change(Some(SyncCallbackProp::new(
                    move |next: Option<SharedString>| active.set(next),
                )))
                .has_scrim(true)
                .child(
                    bottom_sheet()
                        .sheet_id("details")
                        .label("Setup details")
                        .height(BottomSheetHeight::Hug)
                        .purpose(DialogPurpose::Info)
                        .child(section().padding(4.0).children(Some(NodeContent::new(
                            move || {
                                v_stack()
                                    .gap(SpacingStep::from(3.))
                                    .child(heading(3, "Setup details"))
                                    .child(divider())
                                    .child(text("Add the essential information for this setup."))
                                    .child(button("Continue").on_click(move || {
                                        details_next.set(Some(SharedString::from("preferences")));
                                    }))
                            },
                        )))),
                )
                .child(
                    bottom_sheet()
                        .sheet_id("preferences")
                        .label("Choose preferences")
                        .height(BottomSheetHeight::Hug)
                        .purpose(DialogPurpose::Info)
                        .child(section().padding(4.0).children(Some(NodeContent::new(
                            move || {
                                v_stack()
                                    .gap(SpacingStep::from(3.))
                                    .child(heading(3, "Choose preferences"))
                                    .child(divider())
                                    .child(text("Select how this setup should behave."))
                                    .child(button("Back").on_click(move || {
                                        preferences_back.set(Some(SharedString::from("details")));
                                    }))
                                    .child(button("Continue").on_click(move || {
                                        preferences_next
                                            .set(Some(SharedString::from("confirm")));
                                    }))
                            },
                        )))),
                )
                .child(
                    bottom_sheet()
                        .sheet_id("confirm")
                        .label("Confirm setup")
                        .height(BottomSheetHeight::Hug)
                        .purpose(DialogPurpose::Info)
                        .child(section().padding(4.0).children(Some(NodeContent::new(
                            move || {
                                v_stack()
                                    .gap(SpacingStep::from(3.))
                                    .child(heading(3, "Confirm setup"))
                                    .child(divider())
                                    .child(text("Everything is ready to save."))
                                    .child(button("Done").on_click(move || {
                                        confirm_done.set(None);
                                    }))
                            },
                        )))),
                ),
        )
}
