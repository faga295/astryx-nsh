use astryx_nsh::{
    ButtonSize, ButtonVariant, CallbackProp, ChatSendButtonSize, IconSize, NodeContent,
    SpacingStep, StackCrossAlignment, StackWrap, TextColor, TextType, button, chat_send_button,
    h_stack, icon, v_stack,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let streaming = signal(false);
    let disabled = signal(false);
    let sent_count = signal(0_u32);
    let last_event = signal(SharedString::new_static(
        "Ready — click Send to start streaming",
    ));

    let on_send = move || {
        Some(CallbackProp::sync(move |()| {
            let next = sent_count.get_untracked() + 1;
            sent_count.set(next);
            streaming.set(true);
            last_event.set(
                format!("Sent #{next} — streaming reply (Stop stays active)").into(),
            );
        }))
    };

    let on_stop = move || {
        Some(CallbackProp::sync(move |()| {
            streaming.set(false);
            last_event.set(SharedString::new_static("Stopped in-flight reply"));
        }))
    };

    view().p(px(24.)).child(
        v_stack()
            .gap(SpacingStep::from(4.))
            .width(DefiniteLength::from(px(440.)))
            .max_width(DefiniteLength::from(relative(1.)))
            .child(
                h_stack()
                    .gap(SpacingStep::from(2.))
                    .wrap(StackWrap::Wrap)
                    .child(
                        button(move || {
                            if streaming.get() {
                                SharedString::new_static("Switch to Send")
                            } else {
                                SharedString::new_static("Switch to Stop")
                            }
                        })
                        .variant(ButtonVariant::Secondary)
                        .size(ButtonSize::Sm)
                        .on_click(move || streaming.update(|value| *value = !*value)),
                    )
                    .child(
                        button(move || {
                            if disabled.get() {
                                SharedString::new_static("Enable send")
                            } else {
                                SharedString::new_static("Disable send")
                            }
                        })
                        .variant(ButtonVariant::Ghost)
                        .size(ButtonSize::Sm)
                        .on_click(move || disabled.update(|value| *value = !*value)),
                    ),
            )
            .child(
                h_stack()
                    .gap(SpacingStep::from(4.))
                    .v_align(Some(StackCrossAlignment::Center))
                    .child(
                        h_stack()
                            .gap(SpacingStep::from(2.))
                            .v_align(Some(StackCrossAlignment::Center))
                            .child(
                                chat_send_button()
                                    .size(ChatSendButtonSize::Md)
                                    .is_stop_shown(move || Some(streaming.get()))
                                    .is_disabled(move || Some(disabled.get()))
                                    .on_send(on_send())
                                    .on_stop(on_stop()),
                            )
                            .child(
                                astryx_nsh::text("md")
                                    .text_type(TextType::Supporting)
                                    .color(Some(TextColor::Secondary)),
                            ),
                    )
                    .child(
                        h_stack()
                            .gap(SpacingStep::from(2.))
                            .v_align(Some(StackCrossAlignment::Center))
                            .child(
                                chat_send_button()
                                    .size(ChatSendButtonSize::Sm)
                                    .is_stop_shown(move || Some(streaming.get()))
                                    .is_disabled(move || Some(disabled.get()))
                                    .on_send(on_send())
                                    .on_stop(on_stop()),
                            )
                            .child(
                                astryx_nsh::text("sm")
                                    .text_type(TextType::Supporting)
                                    .color(Some(TextColor::Secondary)),
                            ),
                    )
                    .child(
                        h_stack()
                            .gap(SpacingStep::from(2.))
                            .v_align(Some(StackCrossAlignment::Center))
                            .child(
                                chat_send_button()
                                    .size(ChatSendButtonSize::Md)
                                    .is_stop_shown(move || Some(streaming.get()))
                                    .is_disabled(move || Some(disabled.get()))
                                    .send_icon(Some(NodeContent::new(|| {
                                        icon("rocket").size(IconSize::Sm)
                                    })))
                                    .on_send(on_send())
                                    .on_stop(on_stop()),
                            )
                            .child(
                                astryx_nsh::text("custom icon")
                                    .text_type(TextType::Supporting)
                                    .color(Some(TextColor::Secondary)),
                            ),
                    ),
            )
            .child(
                astryx_nsh::text(last_event)
                    .text_type(TextType::Supporting)
                    .color(Some(TextColor::Secondary)),
            ),
    )
}
