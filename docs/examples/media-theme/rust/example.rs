use astryx_nsh::{
    ButtonSize, ButtonVariant, IconSize, MediaThemeMode, NodeContent, SectionVariant, SpacingStep,
    StackAlignment, StackDirection, StackWrap, TextColor, TextType, TextWeight, ToastOptions,
    badge, button, icon, media_theme, section, stack, text as astryx_text, toast_viewport,
    use_toast,
};
use nsh_core::prelude::*;

#[component]
fn MediaThemeDemo() -> impl IntoElement {
    let show_toast = use_toast();
    view().p(px(24.0)).child(
        view()
            .w(px(360.0))
            .max_w(relative(1.0))
            .min_h(px(230.0))
            .justify_end()
            .rounded(px(12.0))
            .bg(AdaptiveColor::rgb(0x0a1317, 0x0a1317))
            .child(
                section()
                    .variant(SectionVariant::Transparent)
                    .padding(Some(SpacingStep::from(4.0)))
                    .children(Some(NodeContent::new(move || {
                        media_theme().mode(MediaThemeMode::Dark).child(
                            stack()
                                .direction(StackDirection::Vertical)
                                .gap(3.0)
                                .child(
                                    stack()
                                        .direction(StackDirection::Horizontal)
                                        .gap(2.0)
                                        .v_align(Some(StackAlignment::Center))
                                        .child(icon("info").size(IconSize::Md))
                                        .child(
                                            astryx_text("Media overlay")
                                                .text_type(TextType::Body)
                                                .weight(Some(TextWeight::Bold)),
                                        )
                                        .child(badge().label(NodeContent::from("Live"))),
                                )
                                .child(
                                    astryx_text(
                                        "Text, icons, badges, and button variants inherit legible colors on top of the dark image treatment.",
                                    )
                                    .text_type(TextType::Supporting)
                                    .color(TextColor::Secondary),
                                )
                                .child(
                                    stack()
                                        .direction(StackDirection::Horizontal)
                                        .gap(2.0)
                                        .wrap(StackWrap::Wrap)
                                        .child(
                                            button("Primary")
                                                .variant(ButtonVariant::Primary)
                                                .size(ButtonSize::Sm)
                                                .on_click(move || {
                                                    let _ = show_toast.show(ToastOptions::new(
                                                        "Demo: the primary action would run here",
                                                    ));
                                                }),
                                        )
                                        .child(
                                            button("Secondary")
                                                .variant(ButtonVariant::Secondary)
                                                .size(ButtonSize::Sm)
                                                .on_click(move || {
                                                    let _ = show_toast.show(ToastOptions::new(
                                                        "Demo: the secondary action would run here",
                                                    ));
                                                }),
                                        )
                                        .child(
                                            button("Ghost")
                                                .variant(ButtonVariant::Ghost)
                                                .size(ButtonSize::Sm)
                                                .on_click(move || {
                                                    let _ = show_toast.show(ToastOptions::new(
                                                        "Demo: the ghost action would run here",
                                                    ));
                                                }),
                                        ),
                                ),
                        )
                    }))),
            ),
    )
}

pub fn scene() -> impl IntoElement {
    toast_viewport().child(media_theme_demo())
}
