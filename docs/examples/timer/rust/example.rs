use astryx_nsh::{
    StackAlignment, StackDirection, TextColor, TextSize, TextType, TextWeight, TimerFormat, stack,
    text, timer,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let started_at = nsh_core::time::unix_ms() - 3_753_000.0;

    view().p(px(24.)).child(
        stack()
            .direction(StackDirection::Vertical)
            .gap(4.0)
            .child(
                text("Processing")
                    .text_type(TextType::Large)
                    .color(Some(TextColor::Primary))
                    .weight(Some(TextWeight::Semibold)),
            )
            .child(
                stack()
                    .direction(StackDirection::Horizontal)
                    .gap(6.0)
                    .v_align(Some(StackAlignment::Center))
                    .child(
                        stack()
                            .direction(StackDirection::Vertical)
                            .gap(1.0)
                            .child(
                                text("Elapsed")
                                    .text_type(TextType::Supporting)
                                    .color(Some(TextColor::Secondary)),
                            )
                            .child(
                                timer()
                                    .start_time(Some(started_at))
                                    .text_type(TextType::Body)
                                    .size(Some(TextSize::XLarge))
                                    .color(TextColor::Primary)
                                    .weight(Some(TextWeight::Semibold)),
                            ),
                    )
                    .child(
                        stack()
                            .direction(StackDirection::Vertical)
                            .gap(1.0)
                            .child(
                                text("Clock")
                                    .text_type(TextType::Supporting)
                                    .color(Some(TextColor::Secondary)),
                            )
                            .child(
                                timer()
                                    .format(TimerFormat::Clock)
                                    .start_time(Some(started_at))
                                    .text_type(TextType::Body)
                                    .size(Some(TextSize::XLarge))
                                    .color(TextColor::Primary)
                                    .weight(Some(TextWeight::Semibold)),
                            ),
                    ),
            ),
    )
}
