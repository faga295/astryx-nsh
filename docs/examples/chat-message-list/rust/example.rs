use astryx_nsh::{
    ButtonSize, ButtonVariant, ChatDensity, ChatListAlign, ChatMessageBubbleVariant,
    ChatMessageSender, NodeContent, SpacingStep, StackCrossAlignment, StackWrap, TextColor,
    TextType, button, chat_message, chat_message_bubble, chat_message_list, empty_state, h_stack,
    segmented_control, segmented_control_item, theme, v_stack,
};
use nsh_core::prelude::*;

fn initial_turns() -> Vec<(ChatMessageSender, &'static str)> {
    vec![
        (ChatMessageSender::User, "Can you summarize the Q2 report?"),
        (
            ChatMessageSender::Assistant,
            "Revenue grew 12% quarter over quarter while churn stayed flat.",
        ),
    ]
}

pub fn scene() -> impl IntoElement {
    let density = signal(SharedString::new_static("balanced"));
    let align = signal(SharedString::new_static("bottom"));
    let streaming = signal(false);
    let turns = signal(initial_turns());

    view().p(px(24.)).child(
        v_stack()
            .gap(SpacingStep::from(3.))
            .width(DefiniteLength::from(px(520.)))
            .max_width(DefiniteLength::from(relative(1.)))
            .child(
                h_stack()
                    .gap(SpacingStep::from(2.))
                    .wrap(StackWrap::Wrap)
                    .v_align(Some(StackCrossAlignment::Center))
                    .child(
                        segmented_control()
                            .label("List density")
                            .value(density)
                            .on_change(move |next: &SharedString| density.set(next.clone()))
                            .child(segmented_control_item().value("compact").label("Compact"))
                            .child(segmented_control_item().value("balanced").label("Balanced"))
                            .child(segmented_control_item().value("spacious").label("Spacious")),
                    )
                    .child(
                        segmented_control()
                            .label("Vertical alignment")
                            .value(align)
                            .on_change(move |next: &SharedString| align.set(next.clone()))
                            .child(segmented_control_item().value("bottom").label("Bottom"))
                            .child(segmented_control_item().value("top").label("Top")),
                    ),
            )
            .child(
                h_stack()
                    .gap(SpacingStep::from(2.))
                    .wrap(StackWrap::Wrap)
                    .child(
                        button(move || {
                            if turns.get().is_empty() {
                                SharedString::new_static("Restore messages")
                            } else {
                                SharedString::new_static("Clear list")
                            }
                        })
                        .variant(ButtonVariant::Secondary)
                        .size(ButtonSize::Sm)
                        .on_click(move || {
                            if turns.get_untracked().is_empty() {
                                turns.set(initial_turns());
                            } else {
                                turns.set(Vec::new());
                            }
                        }),
                    )
                    .child(
                        button(move || {
                            if streaming.get() {
                                SharedString::new_static("Stop streaming")
                            } else {
                                SharedString::new_static("Simulate streaming")
                            }
                        })
                        .variant(ButtonVariant::Ghost)
                        .size(ButtonSize::Sm)
                        .on_click(move || streaming.update(|value| *value = !*value)),
                    ),
            )
            .child(
                view()
                    .h(px(256.))
                    .rounded(px(8.))
                    .border_1()
                    .border_color(theme::border)
                    .overflow_hidden()
                    .child(
                        chat_message_list()
                            .density(move || match density.get().as_ref() {
                                "compact" => ChatDensity::Compact,
                                "spacious" => ChatDensity::Spacious,
                                _ => ChatDensity::Balanced,
                            })
                            .align(move || {
                                if align.get().as_ref() == "top" {
                                    ChatListAlign::Top
                                } else {
                                    ChatListAlign::Bottom
                                }
                            })
                            .is_streaming(streaming)
                            .empty_state(Some(NodeContent::new(|| {
                                empty_state("No messages yet")
                                    .description("Restore messages to preview density and alignment.")
                                    .is_compact(true)
                            })))
                            .children(move || {
                                NodeContent::List(
                                    turns
                                        .get()
                                        .into_iter()
                                        .map(|(sender, body)| {
                                            let variant = if sender == ChatMessageSender::Assistant
                                            {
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
                            }),
                    ),
            )
            .child(
                astryx_nsh::text(move || {
                    let state = if streaming.get() {
                        "busy (streaming)"
                    } else {
                        "idle"
                    };
                    format!("density: {} · align: {} · {state}", density.get(), align.get())
                })
                .text_type(TextType::Supporting)
                .color(Some(TextColor::Secondary)),
            ),
    )
}
