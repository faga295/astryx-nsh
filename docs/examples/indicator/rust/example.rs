use astryx_nsh::{
    MultiSelectionIndicatorState, SingleSelectionIndicatorState, StackCrossAlignment,
    check_indicator, checkbox_indicator, h_stack, radio_indicator,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    view().p(px(24.)).child(
        h_stack()
            .gap(3.0)
            .align(StackCrossAlignment::Center)
            .child(checkbox_indicator().state(MultiSelectionIndicatorState::Checked))
            .child(radio_indicator().state(SingleSelectionIndicatorState::Checked))
            .child(check_indicator().state(SingleSelectionIndicatorState::Checked)),
    )
}
