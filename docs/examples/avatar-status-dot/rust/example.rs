use astryx_nsh::{
    AvatarSize, ButtonSize, ButtonVariant, IconSize, NodeContent, StackAlignment, StackDirection,
    StackWrap, StatusDotVariant, TextColor, TextType, TextWeight, avatar, avatar_status_dot,
    button, button_group, icon, stack, text,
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
    let mut group = button_group().label("Presence");
    for (key, label) in [
        ("success", "Online"),
        ("warning", "Away"),
        ("error", "Busy"),
        ("neutral", "Offline"),
        ("accent", "Presenting"),
    ] {
        group = group.child(
            button(label)
                .size(ButtonSize::Sm)
                .variant(move || {
                    if selected.get().as_ref() == key {
                        ButtonVariant::Primary
                    } else {
                        ButtonVariant::Secondary
                    }
                })
                .on_click(move || selected.set(key.into())),
        );
    }

    view().p(px(24.)).child(
        stack()
            .direction(StackDirection::Vertical)
            .gap(6.0)
            .child(group)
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
                            .size(AvatarSize::Lg)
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
                            .size(AvatarSize::Lg)
                            .status(Some(NodeContent::new(|| {
                                avatar_status_dot()
                                    .variant(StatusDotVariant::Warning)
                                    .label(Some(SharedString::from("Away")))
                            }))),
                    )
                    .child(
                        avatar()
                            .name("Nam Tran")
                            .size(AvatarSize::Lg)
                            .status(Some(NodeContent::new(|| {
                                avatar_status_dot()
                                    .variant(StatusDotVariant::Error)
                                    .label(Some(SharedString::from("Do not disturb")))
                            }))),
                    )
                    .child(
                        avatar()
                            .name("Maya Patel")
                            .size(AvatarSize::Lg)
                            .status(Some(NodeContent::new(|| {
                                avatar_status_dot()
                                    .variant(StatusDotVariant::Neutral)
                                    .label(Some(SharedString::from("Offline")))
                            }))),
                    ),
            ),
    )
}
