use astryx_nsh::{
    BadgeVariant, ButtonSize, ButtonVariant, CodeBlockLength, NodeContent, StackCrossAlignment,
    StackMainAlignment, StackWrap, TextType, TokenColor, badge, button, card, h_stack,
    text as astryx_text, token, v_stack,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let index = signal(0_usize);
    let align_label = move || match index.get() {
        1 => "Align: center",
        2 => "Align: end",
        _ => "Align: start",
    };
    let align_value = move || match index.get() {
        1 => Some(StackMainAlignment::Center),
        2 => Some(StackMainAlignment::End),
        _ => Some(StackMainAlignment::Start),
    };

    view().p(px(24.0)).child(
        card()
            .width(Some(CodeBlockLength::Points(420.0)))
            .max_width(Some(CodeBlockLength::Css("100%".into())))
            .children(Some(NodeContent::new(move || {
                v_stack()
                    .gap(4.0)
                    .child(
                        h_stack()
                            .gap(2.0)
                            .v_align(Some(StackCrossAlignment::Center))
                            .h_align(Some(StackMainAlignment::Between))
                            .child(
                                h_stack()
                                    .gap(2.0)
                                    .v_align(Some(StackCrossAlignment::Center))
                                    .child(astryx_text("Release tags").text_type(TextType::Label))
                                    .child(badge().label("v2.4").variant(BadgeVariant::Info)),
                            )
                            .child(
                                button(align_label)
                                    .size(Some(ButtonSize::Sm))
                                    .variant(ButtonVariant::Secondary)
                                    .on_click(move || index.set((index.get_untracked() + 1) % 3)),
                            ),
                    )
                    .child(
                        h_stack()
                            .gap(2.0)
                            .v_align(Some(StackCrossAlignment::Center))
                            .h_align(align_value)
                            .wrap(StackWrap::Wrap)
                            .child(badge().label("Stable").variant(BadgeVariant::Success))
                            .child(token().label("Layout").color(TokenColor::Blue))
                            .child(token().label("Accessible").color(TokenColor::Green))
                            .child(token().label("Responsive").color(TokenColor::Purple))
                            .child(token().label("RTL ready").color(TokenColor::Teal))
                            .child(
                                button("Reset")
                                    .size(Some(ButtonSize::Sm))
                                    .variant(ButtonVariant::Ghost)
                                    .on_click(move || index.set(0)),
                            ),
                    )
            }))),
    )
}
