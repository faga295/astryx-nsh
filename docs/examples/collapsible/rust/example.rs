use astryx_nsh::{
    CodeBlockLength, CollapsibleGroupType, CollapsibleValue, NodeContent, TextColor, TextType,
    TextWeight, card, collapsible, collapsible_group, stack, text,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    view().p(px(24.0)).child(
        card()
            .width(Some(CodeBlockLength::Points(420.0)))
            .max_width(Some(CodeBlockLength::Css("100%".into())))
            .children(Some(NodeContent::element(
                collapsible_group()
                    .group_type(CollapsibleGroupType::Single)
                    .default_value(Some(CollapsibleValue::Single("notifications".into())))
                    .children(NodeContent::element(
                        stack()
                            .gap(4.0)
                            .child(
                                collapsible()
                                    .trigger(NodeContent::element(
                                        text("General")
                                            .text_type(TextType::Body)
                                            .weight(Some(TextWeight::Semibold)),
                                    ))
                                    .value("general")
                                    .children(Some(NodeContent::element(
                                        text(
                                            "Display name, language, and time zone. Time zone drives every date shown in the product, including scheduled reports.",
                                        )
                                        .text_type(TextType::Body)
                                        .color(Some(TextColor::Secondary)),
                                    ))),
                            )
                            .child(
                                collapsible()
                                    .trigger(NodeContent::element(
                                        text("Notifications")
                                            .text_type(TextType::Body)
                                            .weight(Some(TextWeight::Semibold)),
                                    ))
                                    .value("notifications")
                                    .children(Some(NodeContent::element(
                                        stack()
                                            .gap(2.0)
                                            .child(
                                                text(
                                                    "Choose which email and push notifications you receive. Mentions and direct messages are always delivered — everything else can be turned off or batched into a daily digest.",
                                                )
                                                .text_type(TextType::Body)
                                                .color(Some(TextColor::Secondary)),
                                            )
                                            .child(
                                                text(
                                                    "Quiet hours pause push notifications overnight in your local time zone without affecting email.",
                                                )
                                                .text_type(TextType::Body)
                                                .color(Some(TextColor::Secondary)),
                                            ),
                                    ))),
                            )
                            .child(
                                collapsible()
                                    .trigger(NodeContent::element(
                                        text("Privacy")
                                            .text_type(TextType::Body)
                                            .weight(Some(TextWeight::Semibold)),
                                    ))
                                    .value("privacy")
                                    .children(Some(NodeContent::element(
                                        text(
                                            "Control who can see your profile and activity, and whether your workspace appears in search for people outside your organization.",
                                        )
                                        .text_type(TextType::Body)
                                        .color(Some(TextColor::Secondary)),
                                    ))),
                            ),
                    )),
            ))),
    )
}
