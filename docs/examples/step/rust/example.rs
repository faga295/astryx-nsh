use astryx_nsh::{
    BadgeVariant, ButtonSize, ButtonVariant, NodeContent, StackDirection, StepIndicator,
    StepStatus, StepperOrientation, SyncCallbackProp, TextColor, TextType, badge, button, stack,
    step, stepper, text,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let active = signal(1i32);

    view().p(px(24.)).child(
        stack()
            .direction(StackDirection::Vertical)
            .gap(5.0)
            .child(
                view().w_full().max_w(px(480.0)).child(
                    stepper()
                        .active_step(active)
                        .orientation(StepperOrientation::Vertical)
                        .on_step_click(Some(SyncCallbackProp::new(move |idx| active.set(idx))))
                        .child(
                            step()
                                .step(0)
                                .label("Account details")
                                .description(Some(SharedString::from("Verified workspace profile")))
                                .status(Some(StepStatus::Success)),
                        )
                        .child(
                            step()
                                .step(1)
                                .label("Billing address")
                                .description(Some(SharedString::from(
                                    "Used for invoices and tax calculation",
                                )))
                                .end_content(Some(NodeContent::new(|| {
                                    badge().label("Required").variant(BadgeVariant::Info)
                                })))
                                .children(Some(NodeContent::new(|| {
                                    text("100 Main St, San Francisco, CA")
                                        .text_type(TextType::Supporting)
                                        .color(Some(TextColor::Secondary))
                                }))),
                        )
                        .child(
                            step()
                                .step(2)
                                .label("Tax exemption")
                                .description(Some(SharedString::from(
                                    "Upload resale certificate if applicable",
                                )))
                                .is_optional(true)
                                .indicator(StepIndicator::Number),
                        )
                        .child(
                            step()
                                .step(3)
                                .label("Confirm order")
                                .description(Some(SharedString::from(
                                    "Complete billing address before confirming",
                                )))
                                .is_disabled(true),
                        ),
                ),
            )
            .child(
                stack()
                    .direction(StackDirection::Horizontal)
                    .gap(2.0)
                    .child(
                        button("Previous")
                            .variant(ButtonVariant::Secondary)
                            .size(ButtonSize::Sm)
                            .is_disabled(move || active.get() <= 0)
                            .on_click(move || active.set((active.get_untracked() - 1).max(0))),
                    )
                    .child(
                        button("Next")
                            .variant(ButtonVariant::Primary)
                            .size(ButtonSize::Sm)
                            .is_disabled(move || active.get() >= 2)
                            .on_click(move || active.set((active.get_untracked() + 1).min(2))),
                    ),
            ),
    )
}
