use astryx_nsh::{
    IndicatorSize, SingleSelectionIndicatorState, StackCrossAlignment, TextColor, TextType, button,
    h_stack, radio_indicator, text as astryx_text, v_stack,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let checked = signal(true);

    view().p(px(24.0)).child(
        v_stack()
            .gap(4.0)
            .child(
                h_stack()
                    .gap(3.0)
                    .align(StackCrossAlignment::Center)
                    .child(
                        button(move || {
                            if checked.get() {
                                "Switch to unchecked"
                            } else {
                                "Switch to checked"
                            }
                        })
                        .on_click(move || checked.set(!checked.get_untracked())),
                    )
                    .child(radio_indicator().state(move || {
                        if checked.get() {
                            SingleSelectionIndicatorState::Checked
                        } else {
                            SingleSelectionIndicatorState::Unchecked
                        }
                    }))
                    .child(
                        astryx_text(move || if checked.get() { "checked" } else { "unchecked" })
                            .text_type(TextType::Body)
                            .color(Some(TextColor::Secondary)),
                    ),
            )
            .child(
                h_stack()
                    .gap(4.0)
                    .align(StackCrossAlignment::Center)
                    .child(
                        h_stack()
                            .gap(2.0)
                            .align(StackCrossAlignment::Center)
                            .child(
                                radio_indicator()
                                    .state(SingleSelectionIndicatorState::Unchecked)
                                    .size(IndicatorSize::Sm),
                            )
                            .child(
                                radio_indicator()
                                    .state(SingleSelectionIndicatorState::Checked)
                                    .size(IndicatorSize::Sm),
                            )
                            .child(astryx_text("sm").text_type(TextType::Supporting)),
                    )
                    .child(
                        h_stack()
                            .gap(2.0)
                            .align(StackCrossAlignment::Center)
                            .child(
                                radio_indicator()
                                    .state(SingleSelectionIndicatorState::Unchecked)
                                    .size(IndicatorSize::Md),
                            )
                            .child(
                                radio_indicator()
                                    .state(SingleSelectionIndicatorState::Checked)
                                    .size(IndicatorSize::Md),
                            )
                            .child(astryx_text("md").text_type(TextType::Supporting)),
                    )
                    .child(
                        h_stack()
                            .gap(2.0)
                            .align(StackCrossAlignment::Center)
                            .child(
                                radio_indicator()
                                    .state(SingleSelectionIndicatorState::Unchecked)
                                    .is_disabled(true),
                            )
                            .child(
                                radio_indicator()
                                    .state(SingleSelectionIndicatorState::Checked)
                                    .is_disabled(true),
                            )
                            .child(astryx_text("disabled").text_type(TextType::Supporting)),
                    ),
            ),
    )
}
