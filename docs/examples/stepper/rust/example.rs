use astryx_nsh::{SyncCallbackProp, step, stepper};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let active = signal(1i32);
    view().w(px(380.)).child(
        stepper()
            .active_step(active)
            .on_step_click(Some(SyncCallbackProp::new(move |idx| active.set(idx))))
            .child(step().step(0).label("Account"))
            .child(
                step()
                    .step(1)
                    .label("Profile")
                    .description(Some("Basic details".into())),
            )
            .child(step().step(2).label("Review").is_optional(true)),
    )
}
