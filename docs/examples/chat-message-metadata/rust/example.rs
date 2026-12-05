use astryx_nsh::{ChatMessageStatus, chat_message_metadata};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    view()
        .gap(px(12.))
        .child(
            chat_message_metadata()
                .timestamp(Some("09:41".into()))
                .status(Some(ChatMessageStatus::Sent)),
        )
        .child(
            chat_message_metadata()
                .footer(Some("Edited".into()))
                .status(Some(ChatMessageStatus::Read)),
        )
}
