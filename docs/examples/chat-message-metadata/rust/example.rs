use astryx_nsh::{
    ButtonSize, ButtonVariant, ChatMessageSender, ChatMessageStatus, IconSize, NodeContent,
    StackCrossAlignment, TextColor, TextType, TimestampAbsoluteFormat, TimestampFormat,
    TimestampValue, ToastOptions, button, chat_message, chat_message_bubble, chat_message_list,
    chat_message_metadata, h_stack, icon, text, timestamp, toast_viewport, use_toast, v_stack,
};
use nsh_core::prelude::*;

const MESSAGE: &str =
    "The canary at 11:42 AM caused a memory spike. Rolled back at 11:58 AM.";

#[component]
fn ChatMessageMetadataDemo() -> impl IntoElement {
    let show_toast = use_toast();

    view().p(px(24.)).child(
        v_stack()
            .max_width(Some(DefiniteLength::from(px(600.))))
            .child(
                chat_message_list()
                    .child(
                        chat_message().sender(ChatMessageSender::Assistant).child(
                            chat_message_bubble()
                                .metadata(Some(NodeContent::new(move || {
                                    chat_message_metadata()
                                        .timestamp(Some(NodeContent::new(|| {
                                            timestamp()
                                                .value(TimestampValue::Iso(
                                                    "2026-03-15T14:30:00".into(),
                                                ))
                                                .format(TimestampFormat::Absolute(
                                                    TimestampAbsoluteFormat::Time,
                                                ))
                                        })))
                                        .status(Some(ChatMessageStatus::Error))
                                        .footer(Some(NodeContent::new(move || {
                                            h_stack().gap(1.0).child(
                                                button("Retry")
                                                    .variant(ButtonVariant::Ghost)
                                                    .size(ButtonSize::Sm)
                                                    .icon(Some(NodeContent::new(|| {
                                                        icon("redo").size(IconSize::Sm)
                                                    })))
                                                    .is_icon_only(true)
                                                    .on_click(move || {
                                                        let _ = show_toast.show(ToastOptions::new(
                                                            "Demo: the answer would be generated again here",
                                                        ));
                                                    }),
                                            )
                                        })))
                                })))
                                .children(NodeContent::from(
                                    "Sorry, something went wrong on my end.",
                                )),
                        ),
                    )
                    .child(
                        chat_message().sender(ChatMessageSender::User).child(
                            chat_message_bubble()
                                .metadata(Some(NodeContent::new(|| {
                                    chat_message_metadata()
                                        .timestamp(Some(NodeContent::new(|| {
                                            timestamp()
                                                .value(TimestampValue::Iso(
                                                    "2026-03-15T14:31:00".into(),
                                                ))
                                                .format(TimestampFormat::Absolute(
                                                    TimestampAbsoluteFormat::Time,
                                                ))
                                        })))
                                        .status(Some(ChatMessageStatus::Read))
                                })))
                                .children(NodeContent::from(
                                    "No worries — try again with just the last 24 hours of logs.",
                                )),
                        ),
                    )
                    .child(
                        chat_message().sender(ChatMessageSender::Assistant).child(
                            chat_message_bubble()
                                .metadata(Some(NodeContent::new(move || {
                                    chat_message_metadata()
                                        .timestamp(Some(NodeContent::new(|| {
                                            timestamp()
                                                .value(TimestampValue::Iso(
                                                    "2026-03-15T14:32:00".into(),
                                                ))
                                                .format(TimestampFormat::Absolute(
                                                    TimestampAbsoluteFormat::Time,
                                                ))
                                        })))
                                        .footer(Some(NodeContent::new(move || {
                                            h_stack()
                                                .gap(1.0)
                                                .v_align(Some(StackCrossAlignment::Center))
                                                .child(
                                                    button("Copy")
                                                        .variant(ButtonVariant::Ghost)
                                                        .size(ButtonSize::Sm)
                                                        .icon(Some(NodeContent::new(|| {
                                                            icon("copy").size(IconSize::Sm)
                                                        })))
                                                        .is_icon_only(true)
                                                        .on_click(move || {
                                                            let _ = show_toast
                                                                .show(ToastOptions::new("Copied"));
                                                        }),
                                                )
                                                .child(
                                                    button("Retry")
                                                        .variant(ButtonVariant::Ghost)
                                                        .size(ButtonSize::Sm)
                                                        .icon(Some(NodeContent::new(|| {
                                                            icon("redo").size(IconSize::Sm)
                                                        })))
                                                        .is_icon_only(true)
                                                        .on_click(move || {
                                                            let _ = show_toast.show(ToastOptions::new(
                                                                "Demo: the answer would be generated again here",
                                                            ));
                                                        }),
                                                )
                                                .child(
                                                    button("Good response")
                                                        .variant(ButtonVariant::Ghost)
                                                        .size(ButtonSize::Sm)
                                                        .icon(Some(NodeContent::new(|| {
                                                            icon("arrowUp").size(IconSize::Sm)
                                                        })))
                                                        .is_icon_only(true)
                                                        .on_click(move || {
                                                            let _ = show_toast.show(ToastOptions::new(
                                                                "Demo: your thumbs-up would be sent here",
                                                            ));
                                                        }),
                                                )
                                                .child(
                                                    button("Bad response")
                                                        .variant(ButtonVariant::Ghost)
                                                        .size(ButtonSize::Sm)
                                                        .icon(Some(NodeContent::new(|| {
                                                            icon("arrowDown").size(IconSize::Sm)
                                                        })))
                                                        .is_icon_only(true)
                                                        .on_click(move || {
                                                            let _ = show_toast.show(ToastOptions::new(
                                                                "Demo: your thumbs-down would be sent here",
                                                            ));
                                                        }),
                                                )
                                                .child(
                                                    text("Claude Opus 4.6")
                                                        .text_type(TextType::Supporting)
                                                        .color(Some(TextColor::Secondary)),
                                                )
                                        })))
                                })))
                                .children(NodeContent::from(MESSAGE)),
                        ),
                    ),
            ),
    )
}

pub fn scene() -> impl IntoElement {
    toast_viewport().child(chat_message_metadata_demo())
}
