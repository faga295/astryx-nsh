use astryx_nsh::{
    BadgeVariant, ButtonSize, ButtonVariant, ChatComposerToken, ChatComposerTokenBadge,
    ChatComposerTokenCustom, ChatMessageSender, ContentRenderer, IconSize, NodeContent,
    SpacingStep, StackWrap, TextColor, TextType, badge, button, chat_message, chat_message_bubble,
    chat_message_list, chat_tokenized_text, h_stack, icon, v_stack,
};
use nsh_core::prelude::*;

const INITIAL_MESSAGE: &str = "/review @alex please check #release-2.4 before we ship.";

pub fn scene() -> impl IntoElement {
    let message = signal(SharedString::new_static(INITIAL_MESSAGE));

    let tokens = vec![
        ChatComposerToken::Badge(ChatComposerTokenBadge {
            value: "@alex".into(),
            label: NodeContent::from("Alex Chen"),
            icon: Some(NodeContent::new(|| icon("user").size(IconSize::Xsm))),
            variant: Some("blue".into()),
        }),
        ChatComposerToken::Badge(ChatComposerTokenBadge {
            value: "/review".into(),
            label: NodeContent::from("/review"),
            icon: Some(NodeContent::new(|| icon("code").size(IconSize::Xsm))),
            variant: Some("purple".into()),
        }),
        ChatComposerToken::Custom(ChatComposerTokenCustom {
            value: "#release-2.4".into(),
            render: ContentRenderer::new(|_: &SharedString| {
                badge()
                    .label(NodeContent::from("Release 2.4"))
                    .variant(BadgeVariant::Teal)
            }),
        }),
    ];

    let append = move |snippet: &'static str| {
        message.update(|current| {
            if current.is_empty() {
                *current = SharedString::new_static(snippet);
            } else {
                *current = format!("{current} {snippet}").into();
            }
        });
    };

    view().p(px(24.)).child(
        v_stack()
            .gap(SpacingStep::from(3.))
            .width(DefiniteLength::from(px(520.)))
            .max_width(DefiniteLength::from(relative(1.)))
            .child(
                h_stack()
                    .gap(SpacingStep::from(2.))
                    .wrap(StackWrap::Wrap)
                    .child(
                        button("+ @alex")
                            .variant(ButtonVariant::Secondary)
                            .size(ButtonSize::Sm)
                            .on_click(move || append("@alex")),
                    )
                    .child(
                        button("+ /review")
                            .variant(ButtonVariant::Secondary)
                            .size(ButtonSize::Sm)
                            .on_click(move || append("/review")),
                    )
                    .child(
                        button("+ #release-2.4")
                            .variant(ButtonVariant::Secondary)
                            .size(ButtonSize::Sm)
                            .on_click(move || append("#release-2.4")),
                    )
                    .child(
                        button("Plain text")
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Sm)
                            .on_click(move || {
                                message.set(SharedString::new_static(
                                    "Plain message with no matching tokens renders as-is.",
                                ));
                            }),
                    )
                    .child(
                        button("Reset")
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Sm)
                            .on_click(move || {
                                message.set(SharedString::new_static(INITIAL_MESSAGE));
                            }),
                    ),
            )
            .child(
                chat_message_list().child(
                    chat_message().sender(ChatMessageSender::User).child(
                        chat_message_bubble()
                            .child(chat_tokenized_text().children(message).tokens(tokens)),
                    ),
                ),
            )
            .child(
                astryx_nsh::text(move || format!("Serialized text: {}", message.get()))
                    .text_type(TextType::Supporting)
                    .color(Some(TextColor::Secondary)),
            ),
    )
}
