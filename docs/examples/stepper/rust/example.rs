use astryx_nsh::{SyncCallbackProp, step, stepper};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let active_step = signal(1i32);
    view().w(px(440.0)).p(px(24.0)).child(
        stepper()
            .active_step(active_step)
            .on_step_click(Some(SyncCallbackProp::new(move |step| {
                active_step.set(step)
            })))
            .child(step().step(0).label("Cart"))
            .child(step().step(1).label("Shipping"))
            .child(step().step(2).label("Payment")),
    )
}
