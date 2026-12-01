use astryx_nsh::{
    ChatBubbleGroup, ChatMessageSender, ChatMessageStatus, NodeContent, button, chat_message,
    chat_message_bubble, chat_message_metadata,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let read = signal(false);
    view()
        .gap(px(12.))
        .child(
            chat_message()
                .sender(ChatMessageSender::User)
                .name(Some(NodeContent::from("Alex")))
                .avatar(Some(NodeContent::from("A")))
                .metadata(Some(NodeContent::new(move || {
                    chat_message_metadata()
                        .timestamp(Some(NodeContent::from("09:42")))
                        .status(move || {
                            Some(if read.get() {
                                ChatMessageStatus::Read
                            } else {
                                ChatMessageStatus::Delivered
                            })
                        })
                })))
                .child(
                    chat_message_bubble()
                        .group(Some(ChatBubbleGroup::First))
                        .children(NodeContent::from("Here is the report.")),
                )
                .child(
                    chat_message_bubble()
                        .group(Some(ChatBubbleGroup::Last))
                        .children(NodeContent::from("Can you review it?")),
                ),
        )
        .child(button("Mark as read").on_click(move || read.set(true)))
}
