use astryx_nsh::{
    ChatBubbleGroup, ChatMessageBubbleVariant, ChatMessageSender, ChatMessageStatus, NodeContent,
    SpacingStep, TextColor, TextType, TimestampAbsoluteFormat, TimestampFormat, TimestampValue,
    card, chat_message, chat_message_bubble, chat_message_list, chat_message_metadata,
    segmented_control, segmented_control_item, timestamp, v_stack,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let variant = signal(SharedString::new_static("filled"));

    view().p(px(24.)).child(
        v_stack()
            .gap(SpacingStep::from(4.))
            .width(DefiniteLength::from(px(540.)))
            .max_width(DefiniteLength::from(relative(1.)))
            .child(
                segmented_control()
                    .label("Assistant bubble variant")
                    .value(variant)
                    .on_change(move |next: &SharedString| variant.set(next.clone()))
                    .child(segmented_control_item().value("filled").label("Filled"))
                    .child(segmented_control_item().value("ghost").label("Ghost")),
            )
            .child(
                chat_message_list()
                    .child(
                        chat_message()
                            .sender(ChatMessageSender::User)
                            .child(
                                chat_message_bubble()
                                    .group(Some(ChatBubbleGroup::First))
                                    .name(Some(NodeContent::new(|| {
                                        astryx_nsh::text("Alex")
                                            .text_type(TextType::Supporting)
                                            .color(Some(TextColor::Secondary))
                                    })))
                                    .children(NodeContent::from(
                                        "I grouped these three follow-up messages into a single turn.",
                                    )),
                            )
                            .child(
                                chat_message_bubble()
                                    .group(Some(ChatBubbleGroup::Middle))
                                    .children(NodeContent::from(
                                        "Middle bubbles tighten both corners on the sender edge.",
                                    )),
                            )
                            .child(
                                chat_message_bubble()
                                    .group(Some(ChatBubbleGroup::Last))
                                    .metadata(Some(NodeContent::new(|| {
                                        chat_message_metadata()
                                            .timestamp(Some(NodeContent::new(|| {
                                                timestamp()
                                                    .value(TimestampValue::Iso(
                                                        "2026-04-28T14:30:00".into(),
                                                    ))
                                                    .format(TimestampFormat::Absolute(
                                                        TimestampAbsoluteFormat::Time,
                                                    ))
                                            })))
                                            .status(Some(ChatMessageStatus::Read))
                                    })))
                                    .children(NodeContent::from(
                                        "Metadata aligns cleanly beneath the last bubble.",
                                    )),
                            ),
                    )
                    .child(
                        chat_message()
                            .sender(ChatMessageSender::Assistant)
                            .child(
                                chat_message_bubble()
                                    .variant(move || {
                                        if variant.get().as_ref() == "ghost" {
                                            ChatMessageBubbleVariant::Ghost
                                        } else {
                                            ChatMessageBubbleVariant::Filled
                                        }
                                    })
                                    .name(Some(NodeContent::new(|| {
                                        astryx_nsh::text("Assistant")
                                            .text_type(TextType::Supporting)
                                            .color(Some(TextColor::Secondary))
                                    })))
                                    .metadata(Some(NodeContent::new(|| {
                                        chat_message_metadata().timestamp(Some(NodeContent::new(
                                            || {
                                                timestamp()
                                                    .value(TimestampValue::Iso(
                                                        "2026-04-28T14:31:00".into(),
                                                    ))
                                                    .format(TimestampFormat::Absolute(
                                                        TimestampAbsoluteFormat::Time,
                                                    ))
                                            },
                                        )))
                                    })))
                                    .children(NodeContent::from(
                                        "Toggle between filled and ghost above. Ghost removes the surface fill while keeping horizontal padding aligned.",
                                    )),
                            )
                            .child(
                                chat_message_bubble()
                                    .variant(ChatMessageBubbleVariant::Ghost)
                                    .width(Some(DefiniteLength::from(relative(1.))))
                                    .child(card().children(Some(NodeContent::element(
                                        v_stack()
                                            .gap(SpacingStep::from(1.))
                                            .child(
                                                astryx_nsh::text("Full-width ghost bubble")
                                                    .text_type(TextType::Label),
                                            )
                                            .child(
                                                astryx_nsh::text(
                                                    "Setting width=\"100%\" replaces the default 80% / 280px cap so rich cards can span the full message column.",
                                                )
                                                .text_type(TextType::Supporting)
                                                .color(Some(TextColor::Secondary)),
                                            ),
                                    )))),
                            ),
                    ),
            ),
    )
}
