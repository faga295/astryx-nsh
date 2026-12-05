use astryx_nsh::{
    ButtonSize, ChatDictationSize, ChatDictationState, button, chat_dictation_button, theme,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let listening = signal(false);
    let loud = signal(false);
    let size = signal(ChatDictationSize::Md);

    view()
        .w(px(384.))
        .gap(px(16.))
        .child(
            view()
                .flex_row()
                .items_center()
                .gap(px(12.))
                .child(
                    chat_dictation_button()
                        .size(size)
                        .dictation(move || {
                            let active = listening.get();
                            let clipping = loud.get();
                            Some(ChatDictationState {
                                is_supported: true,
                                is_listening: active,
                                is_speaking: Some(active),
                                volume: Some(if active {
                                    if clipping { 0.28 } else { 0.14 }
                                } else {
                                    0.0
                                }),
                                bands: Some(if active {
                                    if clipping {
                                        vec![0.18, 0.24, 0.28, 0.2, 0.14]
                                    } else {
                                        vec![0.06, 0.12, 0.16, 0.1, 0.05]
                                    }
                                } else {
                                    vec![0.0; 5]
                                }),
                                raw_bands: None,
                                interim_transcript: active.then(|| {
                                    SharedString::new_static("Draft release notes for v2")
                                }),
                            })
                        })
                        .on_toggle(move || listening.update(|v| *v = !*v)),
                )
                .child(text(move || {
                    if listening.get() {
                        "Listening..."
                    } else {
                        "Click mic to start dictation"
                    }
                })),
        )
        .child(
            view()
                .flex_row()
                .gap(px(8.))
                .child(
                    button(move || match size.get() {
                        ChatDictationSize::Sm => SharedString::new_static("Size: sm"),
                        ChatDictationSize::Md => SharedString::new_static("Size: md"),
                    })
                    .size(ButtonSize::Sm)
                    .on_click(move || {
                        size.update(|current| {
                            *current = match *current {
                                ChatDictationSize::Sm => ChatDictationSize::Md,
                                ChatDictationSize::Md => ChatDictationSize::Sm,
                            };
                        });
                    }),
                )
                .child(
                    button(move || {
                        if loud.get() {
                            SharedString::new_static("Level: clipping")
                        } else {
                            SharedString::new_static("Level: normal")
                        }
                    })
                    .size(ButtonSize::Sm)
                    .on_click(move || loud.update(|v| *v = !*v)),
                ),
        )
        .child(
            view()
                .flex_row()
                .items_center()
                .gap(px(12.))
                .p(px(12.))
                .rounded(px(8.))
                .border_1()
                .border_color(theme::border)
                .child(
                    chat_dictation_button()
                        .size(size)
                        .is_hidden_when_unsupported(false)
                        .label("Runtime speech recognition")
                        .dictation(Some(ChatDictationState {
                            is_supported: false,
                            is_listening: false,
                            ..Default::default()
                        })),
                )
                .child(text("Unsupported runtime (renders disabled when visible)")),
        )
}
