use astryx_nsh::{
    ChatSystemMessageVariant, NodeContent, chat_message_list, chat_system_message,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    view().p(px(24.0)).child(
        chat_message_list()
            .child(
                chat_system_message()
                    .variant(ChatSystemMessageVariant::Divider)
                    .children(NodeContent::from("March 15, 2026")),
            )
            .child(
                chat_system_message()
                    .children(NodeContent::from("Alex joined the conversation")),
            ),
    )
}
