use astryx_nsh::{
    ChatMessageBubbleVariant, ChatMessageSender, NodeContent, chat_composer, chat_layout,
    chat_message, chat_message_bubble, chat_message_list,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let messages = signal(vec![
        (ChatMessageSender::User, "Review the changes in this file".to_string()),
        (ChatMessageSender::Assistant, "Reading the file now...".to_string()),
    ]);

    view()
        .h(px(320.))
        .w_full()
        .max_w(px(450.))
        .p(px(24.))
        .child(
            chat_layout()
                .composer(NodeContent::new(move || {
                    chat_composer()
                        .placeholder("Ask something...")
                        .on_submit(move |value: &SharedString| {
                            messages.update(|items| {
                                items.push((ChatMessageSender::User, value.to_string()));
                            });
                        })
                }))
                .child(chat_message_list().children(move || {
                    NodeContent::List(
                        messages
                            .get()
                            .into_iter()
                            .map(|(sender, body)| {
                                let variant = if sender == ChatMessageSender::Assistant {
                                    ChatMessageBubbleVariant::Ghost
                                } else {
                                    ChatMessageBubbleVariant::Filled
                                };
                                NodeContent::element(
                                    chat_message().sender(sender).child(
                                        chat_message_bubble()
                                            .variant(variant)
                                            .children(NodeContent::from(body)),
                                    ),
                                )
                            })
                            .collect(),
                    )
                })),
        )
}
