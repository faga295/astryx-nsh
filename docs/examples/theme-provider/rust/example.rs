use astryx_nsh::{
    ButtonSize, ButtonVariant, NodeContent, SpacingStep, StackDirection, TextType, TextWeight,
    button, card, stack, text, theme_provider, theme_tokens, ThemeMode,
};
use nsh_core::prelude::*;

fn preview(mode: ThemeMode, title: &'static str) -> impl IntoElement {
    let tokens = theme_tokens([
        ("--color-accent", "#0077B6", "#48CAE4"),
        ("--color-background-surface", "#F0F8FF", "#0A1628"),
        ("--color-background-card", "#FFFFFF", "#10233B"),
        ("--color-text-primary", "#0A1317", "#FFFFFF"),
        ("--radius-container", "16px", "16px"),
    ]);
    theme_provider()
        .mode(mode)
        .tokens(tokens)
        .child(
            card()
                .padding(Some(SpacingStep::from(4.0)))
                .width(Some(astryx_nsh::CodeBlockLength::Points(220.0)))
                .children(Some(NodeContent::element(
                    stack()
                        .direction(StackDirection::Vertical)
                        .gap(3.0)
                        .child(
                            text(title)
                                .text_type(TextType::Body)
                                .weight(Some(TextWeight::Semibold)),
                        )
                        .child(
                            button("Primary action")
                                .variant(ButtonVariant::Primary)
                                .size(ButtonSize::Sm),
                        ),
                ))),
        )
}

pub fn scene() -> impl IntoElement {
    view()
        .p(px(24.0))
        .gap(px(12.0))
        .child(
            stack()
                .direction(StackDirection::Horizontal)
                .gap(4.0)
                .child(preview(ThemeMode::Light, "Light scope"))
                .child(preview(ThemeMode::Dark, "Dark scope"))
                .child(preview(ThemeMode::System, "System scope")),
        )
        .child(
            button("Accent")
                .variant(ButtonVariant::Secondary)
                .size(ButtonSize::Sm),
        )
}
