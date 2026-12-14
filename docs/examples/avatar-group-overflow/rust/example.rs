use astryx_nsh::{
    AvatarShape, AvatarSize, ButtonClickHandler, ButtonSize, ButtonVariant, NodeContent,
    StackAlignment, StackDirection, StackWrap, TextColor, TextSize, TextType, TextWeight, avatar,
    avatar_group, avatar_group_overflow, button, button_group, stack, text,
};
use nsh_core::prelude::*;

const MEMBERS: &[&str] = &[
    "Alex Daniels",
    "Ann Smith",
    "Carol Davis",
    "Gina Wilson",
    "Eve Park",
    "Liam Chen",
];

pub fn scene() -> impl IntoElement {
    let size_key = signal(SharedString::new_static("lg"));
    let expanded = signal(false);
    let resolved_size = computed(move || match size_key.get().as_ref() {
        "sm" => AvatarSize::Sm,
        "md" => AvatarSize::Md,
        _ => AvatarSize::Lg,
    });

    view().p(px(24.)).child(
        stack()
            .direction(StackDirection::Vertical)
            .gap(6.0)
            .child(
                button_group()
                    .label("Avatar size")
                    .child(
                        button("Small")
                            .size(ButtonSize::Sm)
                            .variant(move || {
                                if size_key.get().as_ref() == "sm" {
                                    ButtonVariant::Primary
                                } else {
                                    ButtonVariant::Secondary
                                }
                            })
                            .on_click(move || size_key.set("sm".into())),
                    )
                    .child(
                        button("Medium")
                            .size(ButtonSize::Sm)
                            .variant(move || {
                                if size_key.get().as_ref() == "md" {
                                    ButtonVariant::Primary
                                } else {
                                    ButtonVariant::Secondary
                                }
                            })
                            .on_click(move || size_key.set("md".into())),
                    )
                    .child(
                        button("Large")
                            .size(ButtonSize::Sm)
                            .variant(move || {
                                if size_key.get().as_ref() == "lg" {
                                    ButtonVariant::Primary
                                } else {
                                    ButtonVariant::Secondary
                                }
                            })
                            .on_click(move || size_key.set("lg".into())),
                    ),
            )
            .child(
                stack()
                    .direction(StackDirection::Vertical)
                    .gap(2.0)
                    .child(
                        text("Interactive overflow button")
                            .text_type(TextType::Supporting)
                            .color(Some(TextColor::Secondary)),
                    )
                    .child(dynamic(move || {
                        let is_expanded = expanded.get();
                        let mut group = avatar_group().size(resolved_size);
                        let visible = if is_expanded { MEMBERS } else { &MEMBERS[..3] };
                        for name in visible {
                            group = group.child(avatar().name(*name));
                        }
                        if !is_expanded {
                            group = group.child(
                                avatar_group_overflow()
                                    .count((MEMBERS.len() - 3) as i32)
                                    .click_handler(Some(ButtonClickHandler::new(move |_| {
                                        expanded.set(true);
                                    }))),
                            );
                        }
                        let mut row = stack()
                            .direction(StackDirection::Horizontal)
                            .gap(3.0)
                            .v_align(Some(StackAlignment::Center))
                            .wrap(StackWrap::Wrap)
                            .child(group);
                        if is_expanded {
                            row = row.child(
                                button("Collapse")
                                    .size(ButtonSize::Sm)
                                    .variant(ButtonVariant::Ghost)
                                    .on_click(move || expanded.set(false)),
                            );
                        }
                        row
                    })),
            )
            .child(
                stack()
                    .direction(StackDirection::Vertical)
                    .gap(2.0)
                    .child(
                        text("Custom overflow label")
                            .text_type(TextType::Supporting)
                            .color(Some(TextColor::Secondary)),
                    )
                    .child(
                        avatar_group()
                            .size(resolved_size)
                            .shape(AvatarShape::Rounded)
                            .child(avatar().name(MEMBERS[0]))
                            .child(avatar().name(MEMBERS[1]))
                            .child(avatar().name(MEMBERS[2]))
                            .child(
                                avatar_group_overflow()
                                    .count(12)
                                    .label(Some(SharedString::from("12 more reviewers")))
                                    .children(Some(NodeContent::new(|| {
                                        text("12+")
                                            .size(Some(TextSize::Small))
                                            .weight(Some(TextWeight::Medium))
                                    }))),
                            ),
                    ),
            ),
    )
}
