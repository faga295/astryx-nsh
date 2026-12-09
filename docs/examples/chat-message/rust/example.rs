use astryx_nsh::{
    AvatarSize, ChatMessageSender, NodeContent, avatar, chat_message, chat_message_bubble, stack,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    view().p(px(24.0)).child(
        stack().width(DefiniteLength::from(px(480.0))).child(
            chat_message()
                .sender(ChatMessageSender::Assistant)
                .avatar(Some(NodeContent::new(|| {
                    avatar().name("Astra").size(AvatarSize::Sm)
                })))
                .child(
                    chat_message_bubble()
                        .children(NodeContent::from("Here is the summary you asked for.")),
                ),
        ),
    )
}
