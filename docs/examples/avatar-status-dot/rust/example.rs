use astryx_nsh::{
    AvatarSize, IconSize, NodeContent, StackAlignment, StackDirection, StackWrap, StatusDotVariant,
    TextColor, TextType, TextWeight, avatar, avatar_status_dot, icon, segmented_control,
    segmented_control_item, stack, text,
};
use nsh_core::prelude::*;

fn status_label(key: &str) -> &'static str {
    match key {
        "warning" => "Away",
        "error" => "Busy",
        "neutral" => "Offline",
        "accent" => "Presenting",
        _ => "Online",
    }
}

fn status_variant(key: &str) -> StatusDotVariant {
    match key {
        "warning" => StatusDotVariant::Warning,
        "error" => StatusDotVariant::Error,
        "neutral" => StatusDotVariant::Neutral,
        "accent" => StatusDotVariant::Accent,
        _ => StatusDotVariant::Success,
    }
}

pub fn scene() -> impl IntoElement {
    let selected = signal(SharedString::new_static("success"));

    view().p(px(24.)).child(
        stack()
            .direction(StackDirection::Vertical)
            .gap(6.0)
            .child(
                segmented_control()
                    .label("Presence")
                    .value(selected)
                    .on_change(move |next: &SharedString| selected.set(next.clone()))
                    .child(segmented_control_item().value("success").label("Online"))
                    .child(segmented_control_item().value("warning").label("Away"))
                    .child(segmented_control_item().value("error").label("Busy"))
                    .child(segmented_control_item().value("neutral").label("Offline"))
                    .child(segmented_control_item().value("accent").label("Presenting")),
            )
            .child(
                stack()
                    .direction(StackDirection::Horizontal)
                    .gap(4.0)
                    .v_align(Some(StackAlignment::Center))
                    .wrap(StackWrap::Wrap)
                    .child(
                        avatar()
                            .name("Ana Thomas")
                            .size(AvatarSize::Lg)
                            .status(Some(NodeContent::new(move || {
                                avatar_status_dot()
                                    .variant(move || status_variant(selected.get().as_ref()))
                                    .label(move || {
                                        Some(SharedString::from(status_label(
                                            selected.get().as_ref(),
                                        )))
                                    })
                            }))),
                    )
                    .child(
                        stack()
                            .direction(StackDirection::Vertical)
                            .gap(0.5)
                            .child(text("Ana Thomas").weight(Some(TextWeight::Semibold)))
                            .child(
                                text(move || SharedString::from(status_label(selected.get().as_ref())))
                                    .text_type(TextType::Supporting)
                                    .color(Some(TextColor::Secondary)),
                            ),
                    ),
            )
            .child(
                stack()
                    .direction(StackDirection::Horizontal)
                    .gap(4.0)
                    .v_align(Some(StackAlignment::Center))
                    .wrap(StackWrap::Wrap)
                    .child(
                        avatar()
                            .name("Drew Young")
                            .size(AvatarSize::Md)
                            .status(Some(NodeContent::new(|| {
                                avatar_status_dot()
                                    .variant(StatusDotVariant::Success)
                                    .label(Some(SharedString::from("Verified online")))
                                    .icon(Some(NodeContent::new(|| {
                                        icon("check").size(IconSize::Xsm)
                                    })))
                            }))),
                    )
                    .child(
                        avatar()
                            .name("Jihoo Song")
                            .size(AvatarSize::Md)
                            .status(Some(NodeContent::new(|| {
                                avatar_status_dot()
                                    .variant(StatusDotVariant::Warning)
                                    .label(Some(SharedString::from("Away")))
                            }))),
                    )
                    .child(
                        avatar()
                            .name("Nam Tran")
                            .size(AvatarSize::Md)
                            .status(Some(NodeContent::new(|| {
                                avatar_status_dot()
                                    .variant(StatusDotVariant::Error)
                                    .label(Some(SharedString::from("Do not disturb")))
                            }))),
                    )
                    .child(
                        avatar()
                            .name("Maya Patel")
                            .size(AvatarSize::Md)
                            .status(Some(NodeContent::new(|| {
                                avatar_status_dot()
                                    .variant(StatusDotVariant::Neutral)
                                    .label(Some(SharedString::from("Offline")))
                            }))),
                    ),
            ),
    )
}
