use astryx_nsh::{
    BadgeVariant, ChatComposerToken, ChatComposerTokenBadge, ChatComposerTokenCustom,
    ContentRenderer, IconSize, NodeContent, SpacingStep, StackCrossAlignment, StackWrap, TextColor,
    TextSize, TextType, badge, chat_composer_token_element, h_stack, icon, segmented_control,
    segmented_control_item, v_stack,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let variant = signal(SharedString::new_static("blue"));

    let custom_token = ChatComposerToken::Custom(ChatComposerTokenCustom {
        value: "#pr-153".into(),
        render: ContentRenderer::new(|value: &SharedString| {
            badge()
                .label(NodeContent::from(format!("{value} · Ready")))
                .variant(BadgeVariant::Teal)
        }),
    });

    view().p(px(24.)).child(
        v_stack()
            .gap(SpacingStep::from(4.))
            .width(DefiniteLength::from(px(480.)))
            .max_width(DefiniteLength::from(relative(1.)))
            .child(
                v_stack()
                    .gap(SpacingStep::from(2.))
                    .child(astryx_nsh::text("Interactive badge variant").text_type(TextType::Label))
                    .child(
                        segmented_control()
                            .label("Token variant")
                            .value(variant)
                            .on_change(move |next: &SharedString| variant.set(next.clone()))
                            .child(segmented_control_item().value("neutral").label("Neutral"))
                            .child(segmented_control_item().value("blue").label("Blue"))
                            .child(segmented_control_item().value("purple").label("Purple"))
                            .child(segmented_control_item().value("green").label("Green"))
                            .child(segmented_control_item().value("warning").label("Warning"))
                            .child(segmented_control_item().value("error").label("Error")),
                    )
                    .child(
                        h_stack()
                            .gap(SpacingStep::from(2.))
                            .v_align(Some(StackCrossAlignment::Center))
                            .child(chat_composer_token_element().token(move || {
                                let current = variant.get();
                                ChatComposerToken::Badge(ChatComposerTokenBadge {
                                    value: "@astryx".into(),
                                    label: NodeContent::new(|| {
                                        astryx_nsh::text("@astryx").size(Some(TextSize::Small))
                                    }),
                                    icon: Some(NodeContent::new(|| {
                                        icon("tag").size(IconSize::Xsm)
                                    })),
                                    variant: (current.as_ref() != "neutral").then_some(current),
                                })
                            }))
                            .child(
                                astryx_nsh::text(move || {
                                    format!("value: \"@astryx\" · variant: {}", variant.get())
                                })
                                .text_type(TextType::Supporting)
                                .color(Some(TextColor::Secondary)),
                            ),
                    ),
            )
            .child(
                v_stack()
                    .gap(SpacingStep::from(2.))
                    .child(
                        astryx_nsh::text("Badge tokens and custom renderer")
                            .text_type(TextType::Label),
                    )
                    .child(
                        h_stack()
                            .gap(SpacingStep::from(2.))
                            .wrap(StackWrap::Wrap)
                            .v_align(Some(StackCrossAlignment::Center))
                            .child(chat_composer_token_element().token(ChatComposerToken::Badge(
                                ChatComposerTokenBadge {
                                    value: "@alex".into(),
                                    label: NodeContent::new(|| {
                                        astryx_nsh::text("Alex Chen").size(Some(TextSize::Small))
                                    }),
                                    icon: Some(NodeContent::new(|| {
                                        icon("user").size(IconSize::Xsm)
                                    })),
                                    variant: Some("blue".into()),
                                },
                            )))
                            .child(chat_composer_token_element().token(ChatComposerToken::Badge(
                                ChatComposerTokenBadge {
                                    value: "/review".into(),
                                    label: NodeContent::new(|| {
                                        astryx_nsh::text("/review").size(Some(TextSize::Small))
                                    }),
                                    icon: Some(NodeContent::new(|| {
                                        icon("code").size(IconSize::Xsm)
                                    })),
                                    variant: Some("purple".into()),
                                },
                            )))
                            .child(chat_composer_token_element().token(ChatComposerToken::Badge(
                                ChatComposerTokenBadge {
                                    value: "file:schema.json".into(),
                                    label: NodeContent::new(|| {
                                        astryx_nsh::text("schema.json")
                                            .size(Some(TextSize::Small))
                                    }),
                                    icon: Some(NodeContent::new(|| {
                                        icon("document").size(IconSize::Xsm)
                                    })),
                                    variant: Some("green".into()),
                                },
                            )))
                            .child(chat_composer_token_element().token(custom_token)),
                    ),
            ),
    )
}
