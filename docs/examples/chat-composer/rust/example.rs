use astryx_nsh::{SpacingStep, TextColor, TextSize, chat_composer, v_stack};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let last_sent = signal(SharedString::default());

    view().p(px(24.)).child(
        v_stack()
            .gap(SpacingStep::from(2.))
            .width(DefiniteLength::from(px(450.)))
            .max_width(DefiniteLength::from(relative(1.)))
            .child(
                chat_composer()
                    .placeholder("Type a message\u{2026}")
                    .on_submit(move |value: &SharedString| last_sent.set(value.clone())),
            )
            .child(when(
                move || !last_sent.get().is_empty(),
                move || {
                    astryx_nsh::text(move || format!("Sent: {}", last_sent.get()))
                        .size(TextSize::Small)
                        .color(TextColor::Secondary)
                },
            )),
    )
}
