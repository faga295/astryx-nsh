use astryx_nsh::{
    ButtonSize, IndicatorSize, MultiSelectionIndicatorState, SingleSelectionIndicatorState, button,
    check_indicator, checkbox_indicator, radio_indicator, theme,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let checkbox_state = signal(MultiSelectionIndicatorState::Checked);
    let radio_state = signal(SingleSelectionIndicatorState::Checked);
    let check_state = signal(SingleSelectionIndicatorState::Checked);
    let size = signal(IndicatorSize::Md);
    let is_disabled = signal(false);

    let toggle_single = |state: SingleSelectionIndicatorState| match state {
        SingleSelectionIndicatorState::Checked => SingleSelectionIndicatorState::Unchecked,
        SingleSelectionIndicatorState::Unchecked => SingleSelectionIndicatorState::Checked,
    };

    view()
        .w(px(320.))
        .gap(px(16.))
        .child(
            view()
                .flex_row()
                .flex_wrap()
                .gap(px(8.))
                .child(
                    button("Cycle checkbox")
                        .size(ButtonSize::Sm)
                        .on_click(move || {
                            checkbox_state.update(|state| {
                                *state = match *state {
                                    MultiSelectionIndicatorState::Unchecked => {
                                        MultiSelectionIndicatorState::Indeterminate
                                    }
                                    MultiSelectionIndicatorState::Indeterminate => {
                                        MultiSelectionIndicatorState::Checked
                                    }
                                    MultiSelectionIndicatorState::Checked => {
                                        MultiSelectionIndicatorState::Unchecked
                                    }
                                };
                            });
                        }),
                )
                .child(
                    button("Toggle radio")
                        .size(ButtonSize::Sm)
                        .on_click(move || radio_state.update(|s| *s = toggle_single(*s))),
                )
                .child(
                    button("Toggle check")
                        .size(ButtonSize::Sm)
                        .on_click(move || check_state.update(|s| *s = toggle_single(*s))),
                )
                .child(
                    button(move || match size.get() {
                        IndicatorSize::Sm => SharedString::new_static("Size: sm"),
                        IndicatorSize::Md => SharedString::new_static("Size: md"),
                    })
                    .size(ButtonSize::Sm)
                    .on_click(move || {
                        size.update(|s| {
                            *s = match *s {
                                IndicatorSize::Sm => IndicatorSize::Md,
                                IndicatorSize::Md => IndicatorSize::Sm,
                            };
                        });
                    }),
                )
                .child(
                    button(move || {
                        if is_disabled.get() {
                            SharedString::new_static("Enable")
                        } else {
                            SharedString::new_static("Disable")
                        }
                    })
                    .size(ButtonSize::Sm)
                    .on_click(move || is_disabled.update(|d| *d = !*d)),
                ),
        )
        .child(
            view()
                .gap(px(12.))
                .p(px(16.))
                .rounded(px(8.))
                .border_1()
                .border_color(theme::border)
                .child(
                    view()
                        .flex_row()
                        .items_center()
                        .gap(px(12.))
                        .child(
                            checkbox_indicator()
                                .state(checkbox_state)
                                .size(size)
                                .is_disabled(is_disabled),
                        )
                        .child(text(move || match checkbox_state.get() {
                            MultiSelectionIndicatorState::Unchecked => {
                                "CheckboxIndicator (unchecked)"
                            }
                            MultiSelectionIndicatorState::Indeterminate => {
                                "CheckboxIndicator (indeterminate)"
                            }
                            MultiSelectionIndicatorState::Checked => "CheckboxIndicator (checked)",
                        })),
                )
                .child(
                    view()
                        .flex_row()
                        .items_center()
                        .gap(px(12.))
                        .child(
                            radio_indicator()
                                .state(radio_state)
                                .size(size)
                                .is_disabled(is_disabled),
                        )
                        .child(text(move || match radio_state.get() {
                            SingleSelectionIndicatorState::Unchecked => {
                                "RadioIndicator (unchecked)"
                            }
                            SingleSelectionIndicatorState::Checked => "RadioIndicator (checked)",
                        })),
                )
                .child(
                    view()
                        .flex_row()
                        .items_center()
                        .gap(px(12.))
                        .child(
                            view()
                                .size(px(24.))
                                .items_center()
                                .justify_center()
                                .child(
                                    check_indicator()
                                        .state(check_state)
                                        .size(size)
                                        .is_disabled(is_disabled),
                                ),
                        )
                        .child(text(move || match check_state.get() {
                            SingleSelectionIndicatorState::Unchecked => {
                                "CheckIndicator (unchecked)"
                            }
                            SingleSelectionIndicatorState::Checked => "CheckIndicator (checked)",
                        })),
                ),
        )
}
