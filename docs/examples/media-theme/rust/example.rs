use astryx_nsh::{
    ButtonSize, ButtonVariant, MediaThemeMode, StackCrossAlignment, TextColor, TextType,
    TextWeight, button, media_theme, text, v_stack,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    view().p(px(24.0)).child(
        media_theme().mode(MediaThemeMode::Auto).child(
            view()
                .max_w(px(360.0))
                .rounded(px(12.0))
                .p(px(16.0))
                .bg(AdaptiveColor::rgb(0x18181b, 0x18181b))
                .child(
                    v_stack()
                        .gap(2.0)
                        .h_align(Some(StackCrossAlignment::Start))
                        .child(
                            text("Media overlay")
                                .text_type(TextType::Body)
                                .weight(Some(TextWeight::Bold)),
                        )
                        .child(
                            text("Text and actions adapt to the dark media surface.")
                                .text_type(TextType::Supporting)
                                .color(TextColor::Secondary),
                        )
                        .child(
                            button("Watch now")
                                .variant(ButtonVariant::Secondary)
                                .size(ButtonSize::Sm),
                        ),
                ),
        ),
    )
}
