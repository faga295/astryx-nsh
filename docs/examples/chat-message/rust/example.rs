use astryx_nsh::{
    ChatBubbleGroup, ChatMessageBubbleVariant, ChatMessageSender, ChatMessageStatus, NodeContent,
    TextColor, TextType, TimestampAbsoluteFormat, TimestampFormat, TimestampValue, chat_message,
    chat_message_bubble, chat_message_list, chat_message_metadata, text, timestamp, v_stack,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    view().p(px(24.)).child(
        v_stack()
            .max_width(Some(DefiniteLength::from(px(600.))))
            .child(
                chat_message_list()
                    .child(
                        chat_message()
                            .sender(ChatMessageSender::User)
                            .child(
                                chat_message_bubble()
                                    .group(Some(ChatBubbleGroup::First))
                                    .children(NodeContent::from(
                                        "I just pushed the refactored auth module.",
                                    )),
                            )
                            .child(
                                chat_message_bubble()
                                    .group(Some(ChatBubbleGroup::Last))
                                    .metadata(Some(NodeContent::new(|| {
                                        chat_message_metadata()
                                            .timestamp(Some(NodeContent::new(|| {
                                                timestamp()
                                                    .value(TimestampValue::Iso(
                                                        "2026-04-28T14:30:00".into(),
                                                    ))
                                                    .format(TimestampFormat::Absolute(
                                                        TimestampAbsoluteFormat::Time,
                                                    ))
                                            })))
                                            .status(Some(ChatMessageStatus::Read))
                                    })))
                                    .children(NodeContent::from(
                                        "Can you review the token validation changes?",
                                    )),
                            ),
                    )
                    .child(
                        chat_message().sender(ChatMessageSender::Assistant).child(
                            chat_message_bubble()
                                .variant(ChatMessageBubbleVariant::Ghost)
                                .metadata(Some(NodeContent::new(|| {
                                    chat_message_metadata()
                                        .timestamp(Some(NodeContent::new(|| {
                                            timestamp()
                                                .value(TimestampValue::Iso(
                                                    "2026-04-28T14:31:00".into(),
                                                ))
                                                .format(TimestampFormat::Absolute(
                                                    TimestampAbsoluteFormat::Time,
                                                ))
                                        })))
                                        .footer(Some(NodeContent::new(|| {
                                            text("Claude Opus 4.6")
                                                .text_type(TextType::Supporting)
                                                .color(Some(TextColor::Secondary))
                                        })))
                                })))
                                .children(NodeContent::from(
                                    "Looks good — the refresh token rotation is solid and the error handling covers all the edge cases. Ship it.",
                                )),
                        ),
                    ),
            ),
    )
}
