use astryx_nsh::{
    IconColor, IconSize, IndicatorSize, NodeContent, SingleSelectionIndicatorState,
    StackCrossAlignment, TextColor, TextType, button, check_indicator, h_stack, icon,
    text as astryx_text, v_stack,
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
                                "Mark unchecked"
                            } else {
                                "Mark checked"
                            }
                        })
                        .on_click(move || checked.set(!checked.get_untracked())),
                    )
                    .child(check_indicator().state(move || {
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
                                check_indicator()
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
                                check_indicator()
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
                                check_indicator()
                                    .state(SingleSelectionIndicatorState::Checked)
                                    .is_disabled(true),
                            )
                            .child(astryx_text("disabled").text_type(TextType::Supporting)),
                    )
                    .child(
                        h_stack()
                            .gap(2.0)
                            .align(StackCrossAlignment::Center)
                            .child(
                                check_indicator()
                                    .state(SingleSelectionIndicatorState::Unchecked)
                                    .children(Some(NodeContent::new(|| {
                                        icon("star")
                                            .size(IconSize::Sm)
                                            .color(Some(IconColor::Accent))
                                    }))),
                            )
                            .child(astryx_text("custom child").text_type(TextType::Supporting)),
                    ),
            ),
    )
}
