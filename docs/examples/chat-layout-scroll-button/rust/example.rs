use astryx_nsh::{
    ButtonSize, ButtonVariant, SpacingStep, StackWrap, TextColor, TextType, button,
    chat_layout_scroll_button, h_stack, theme, v_stack,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let visible = signal(true);
    let unread = signal(0_u32);
    let status = signal(SharedString::new_static(
        "Scrolled up — click the button to return to bottom",
    ));

    view().p(px(24.)).child(
        v_stack()
            .gap(SpacingStep::from(4.))
            .width(DefiniteLength::from(px(440.)))
            .max_width(DefiniteLength::from(relative(1.)))
            .child(
                h_stack()
                    .gap(SpacingStep::from(2.))
                    .wrap(StackWrap::Wrap)
                    .child(
                        button("Scroll up")
                            .variant(ButtonVariant::Secondary)
                            .size(ButtonSize::Sm)
                            .on_click(move || {
                                visible.set(true);
                                status.set(SharedString::new_static(
                                    "Scrolled up — compact icon button visible",
                                ));
                            }),
                    )
                    .child(
                        button("Add unread")
                            .variant(ButtonVariant::Secondary)
                            .size(ButtonSize::Sm)
                            .on_click(move || {
                                visible.set(true);
                                unread.update(|count| *count += 1);
                                status.set(SharedString::new_static(
                                    "New messages arrived below the fold",
                                ));
                            }),
                    )
                    .child(
                        button("Hide")
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Sm)
                            .on_click(move || {
                                visible.set(false);
                                unread.set(0);
                                status.set(SharedString::new_static(
                                    "At bottom — button hidden and out of tab order",
                                ));
                            }),
                    ),
            )
            .child(
                view()
                    .rounded(px(8.))
                    .border_1()
                    .border_color(theme::border)
                    .p(px(16.))
                    .child(
                        chat_layout_scroll_button()
                            .is_visible(visible)
                            .label(move || match unread.get() {
                                0 => None,
                                1 => Some(SharedString::new_static("1 new message")),
                                count => Some(SharedString::from(format!("{count} new messages"))),
                            })
                            .on_click(move || {
                                visible.set(false);
                                unread.set(0);
                                status.set(SharedString::new_static(
                                    "Jumped to the latest message",
                                ));
                            }),
                    ),
            )
            .child(
                astryx_nsh::text(status)
                    .text_type(TextType::Supporting)
                    .color(Some(TextColor::Secondary)),
            ),
    )
}
