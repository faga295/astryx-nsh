use astryx_nsh::{ScrollableAreaAxis, SpacingStep, scrollable_area, text, v_stack};
use nsh_core::prelude::*;

const ITEMS: &[&str] = &[
    "Q3 launch brief",
    "Pricing rework",
    "Onboarding flow",
    "Support macros",
    "Brand refresh",
    "Checkout audit",
    "Partner deck",
    "Research synthesis",
];

pub fn scene() -> impl IntoElement {
    let mut list = v_stack().gap(2.);
    for item in ITEMS {
        list = list.child(text(*item));
    }
    view().p(px(24.0)).child(
        scrollable_area("Scrollable example")
            .axis(ScrollableAreaAxis::Block)
            .height(Some(DefiniteLength::from(px(180.0))))
            .padding(SpacingStep::from(3.))
            .child(list),
    )
}
