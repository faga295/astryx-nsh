use astryx_nsh::{StepperOrientation, SyncCallbackProp, step, stepper};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let active = signal(2i32);
    view().p(px(24.0)).child(
        view().w_full().max_w(px(640.0)).child(
            stepper()
                .active_step(active)
                .orientation(StepperOrientation::Horizontal)
                .on_step_click(Some(SyncCallbackProp::new(move |step| active.set(step))))
                .child(step().step(0).label("Cart"))
                .child(step().step(1).label("Shipping"))
                .child(step().step(2).label("Payment"))
                .child(step().step(3).label("Review"))
                .child(step().step(4).label("Confirm")),
        ),
    )
}
