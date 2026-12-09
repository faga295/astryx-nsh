use astryx_nsh::{
    ChatMessageSender, ChatMessageStatus, NodeContent, TimestampAbsoluteFormat, TimestampFormat,
    TimestampValue, chat_message, chat_message_bubble, chat_message_list, chat_message_metadata,
    timestamp,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    view().w(px(384.)).p(px(24.)).child(
        chat_message_list().child(
            chat_message().sender(ChatMessageSender::User).child(
                chat_message_bubble()
                    .metadata(Some(NodeContent::new(|| {
                        chat_message_metadata()
                            .timestamp(Some(NodeContent::new(|| {
                                timestamp()
                                    .value(TimestampValue::Iso("2026-03-15T14:31:00".into()))
                                    .format(TimestampFormat::Absolute(
                                        TimestampAbsoluteFormat::Time,
                                    ))
                            })))
                            .status(Some(ChatMessageStatus::Read))
                    })))
                    .children(NodeContent::from(
                        "Try again with just the last 24 hours of logs.",
                    )),
            ),
        ),
    )
}
