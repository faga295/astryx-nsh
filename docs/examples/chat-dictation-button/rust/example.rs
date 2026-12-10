use astryx_nsh::{
    ChatDictationState, NodeContent, SpacingStep, StackCrossAlignment, TextColor, TextType,
    chat_composer, chat_dictation_button, h_stack, theme, v_stack,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let listening = signal(false);

    view().p(px(24.)).child(
        v_stack()
            .gap(SpacingStep::from(4.))
            .width(DefiniteLength::from(px(450.)))
            .max_width(DefiniteLength::from(relative(1.)))
            .child(
                astryx_nsh::text(
                    "Click the microphone to start dictating. Speech is transcribed into the input.",
                )
                .text_type(TextType::Supporting)
                .color(Some(TextColor::Secondary)),
            )
            .child(
                chat_composer()
                    .on_submit(|_| {})
                    .send_actions(Some(NodeContent::new(move || {
                        chat_dictation_button()
                            .dictation(move || {
                                let active = listening.get();
                                Some(ChatDictationState {
                                    is_supported: true,
                                    is_listening: active,
                                    is_speaking: Some(active),
                                    volume: Some(if active { 0.14 } else { 0.0 }),
                                    bands: Some(if active {
                                        vec![0.06, 0.12, 0.16, 0.1, 0.05]
                                    } else {
                                        vec![0.0; 5]
                                    }),
                                    raw_bands: None,
                                    interim_transcript: None,
                                })
                            })
                            .on_toggle(move || listening.update(|v| *v = !*v))
                    }))),
            )
            .child(when(listening, || {
                h_stack()
                    .gap(SpacingStep::from(2.))
                    .v_align(Some(StackCrossAlignment::Center))
                    .child(
                        astryx_nsh::text("Speaking detected")
                            .text_type(TextType::Supporting)
                            .color(Some(TextColor::Secondary)),
                    )
                    .child(
                        view()
                            .w(px(80.))
                            .h(px(6.))
                            .rounded(px(3.))
                            .overflow_hidden()
                            .bg(theme::neutral)
                            .child(
                                view()
                                    .w(px(80. * (0.14_f32 * 2.).min(1.)))
                                    .h(px(6.))
                                    .rounded(px(3.))
                                    .bg(theme::accent),
                            ),
                    )
            })),
    )
}
