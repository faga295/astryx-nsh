use astryx_nsh::{ChatSystemMessageVariant, NodeContent, chat_system_message, icon};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    view()
        .gap(px(12.))
        .child(
            chat_system_message()
                .variant(ChatSystemMessageVariant::Divider)
                .children(NodeContent::from("Today")),
        )
        .child(
            chat_system_message()
                .icon(Some(NodeContent::new(|| icon("check"))))
                .children(NodeContent::from("Alex joined the conversation")),
        )
}
