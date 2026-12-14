use astryx_nsh::{
    IndicatorSize, MultiSelectionIndicatorState, StackCrossAlignment, TextColor, TextType, button,
    checkbox_indicator, h_stack, text as astryx_text, v_stack,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let step = signal(1usize);
    let current = move || match step.get() % 3 {
        0 => MultiSelectionIndicatorState::Unchecked,
        1 => MultiSelectionIndicatorState::Checked,
        _ => MultiSelectionIndicatorState::Indeterminate,
    };

    view().p(px(24.0)).child(
        v_stack()
            .gap(4.0)
            .child(
                h_stack()
                    .gap(3.0)
                    .align(StackCrossAlignment::Center)
                    .child(
                        button("Cycle state")
                            .on_click(move || step.set((step.get_untracked() + 1) % 3)),
                    )
                    .child(checkbox_indicator().state(current))
                    .child(
                        astryx_text(move || match current() {
                            MultiSelectionIndicatorState::Unchecked => "unchecked",
                            MultiSelectionIndicatorState::Checked => "checked",
                            MultiSelectionIndicatorState::Indeterminate => "indeterminate",
                        })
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
                                checkbox_indicator()
                                    .state(MultiSelectionIndicatorState::Unchecked)
                                    .size(IndicatorSize::Sm),
                            )
                            .child(
                                checkbox_indicator()
                                    .state(MultiSelectionIndicatorState::Checked)
                                    .size(IndicatorSize::Sm),
                            )
                            .child(
                                checkbox_indicator()
                                    .state(MultiSelectionIndicatorState::Indeterminate)
                                    .size(IndicatorSize::Sm),
                            )
                            .child(astryx_text("sm").text_type(TextType::Supporting)),
                    )
                    .child(
                        h_stack()
                            .gap(2.0)
                            .align(StackCrossAlignment::Center)
                            .child(
                                checkbox_indicator()
                                    .state(MultiSelectionIndicatorState::Unchecked)
                                    .size(IndicatorSize::Md),
                            )
                            .child(
                                checkbox_indicator()
                                    .state(MultiSelectionIndicatorState::Checked)
                                    .size(IndicatorSize::Md),
                            )
                            .child(
                                checkbox_indicator()
                                    .state(MultiSelectionIndicatorState::Indeterminate)
                                    .size(IndicatorSize::Md),
                            )
                            .child(astryx_text("md").text_type(TextType::Supporting)),
                    )
                    .child(
                        h_stack()
                            .gap(2.0)
                            .align(StackCrossAlignment::Center)
                            .child(
                                checkbox_indicator()
                                    .state(MultiSelectionIndicatorState::Unchecked)
                                    .is_disabled(true),
                            )
                            .child(
                                checkbox_indicator()
                                    .state(MultiSelectionIndicatorState::Checked)
                                    .is_disabled(true),
                            )
                            .child(
                                checkbox_indicator()
                                    .state(MultiSelectionIndicatorState::Indeterminate)
                                    .is_disabled(true),
                            )
                            .child(astryx_text("disabled").text_type(TextType::Supporting)),
                    ),
            ),
    )
}
