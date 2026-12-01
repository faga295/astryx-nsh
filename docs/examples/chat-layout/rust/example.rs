use astryx_nsh::{
    ChatMessageSender, ChatToolCallItem, NodeContent, chat_composer, chat_layout, chat_message,
    chat_message_bubble, chat_message_list, chat_system_message, chat_tool_calls,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let messages = signal(Vec::<String>::new());
    chat_layout()
        .composer(NodeContent::new(move || {
            chat_composer().on_submit(move |value: &SharedString| {
                messages.update(|items| items.push(value.to_string()));
            })
        }))
        .child(
            chat_message_list()
                .empty_state(Some(NodeContent::from(
                    "Send a message to start the conversation",
                )))
                .children(move || {
                    NodeContent::List(
                        messages
                            .get()
                            .into_iter()
                            .map(|message| {
                                let mut call = ChatToolCallItem::new("Read file");
                                call.target = Some("README.md".into());
                                call.result_detail = Some("Found setup instructions.".into());
                                NodeContent::List(vec![
                                    NodeContent::element(
                                        chat_message().sender(ChatMessageSender::User).child(
                                            chat_message_bubble()
                                                .children(NodeContent::from(message)),
                                        ),
                                    ),
                                    NodeContent::element(
                                        chat_message()
                                            .sender(ChatMessageSender::Assistant)
                                            .name(Some(NodeContent::from("Assistant")))
                                            .child(
                                                chat_message_bubble().children(NodeContent::from(
                                                    "README reviewed.",
                                                )),
                                            )
                                            .child(chat_tool_calls(vec![call])),
                                    ),
                                    NodeContent::element(
                                        chat_system_message()
                                            .children(NodeContent::from("Turn complete")),
                                    ),
                                ])
                            })
                            .collect(),
                    )
                }),
        )
}
