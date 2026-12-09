use astryx_nsh::{
    ChatDictationState, NodeContent, SpacingStep, TextColor, TextType, chat_composer,
    chat_dictation_button, v_stack,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let listening = signal(false);

    view().p(px(24.)).child(
        v_stack()
            .gap(SpacingStep::from(2.))
            .width(DefiniteLength::from(px(450.)))
            .max_width(DefiniteLength::from(relative(1.)))
            .child(
                chat_composer()
                    .placeholder("Type or dictate a message\u{2026}")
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
                astryx_nsh::text("Listening\u{2026}")
                    .text_type(TextType::Supporting)
                    .color(TextColor::Secondary)
            })),
    )
}
