use astryx_nsh::{ButtonVariant, NodeContent, OverflowBehavior, button, overflow_list};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    view().p(px(24.0)).child(
        overflow_list()
            .behavior(OverflowBehavior::ObserveParent)
            .children(NodeContent::List(
                ["Overview", "Activity", "Settings", "Members", "Billing"]
                    .map(|label| {
                        NodeContent::new(move || button(label).variant(ButtonVariant::Secondary))
                    })
                    .to_vec(),
            )),
    )
}
