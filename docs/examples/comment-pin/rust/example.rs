use astryx_nsh::{
    ButtonClickHandler, ButtonSize, CommentPinSize, CommentUser, StackCrossAlignment, StackDirection,
    StackWrap, TextColor, TextType, button, comment_pin, h_stack, stack, text,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let highlighted = signal(false);
    let ada = CommentUser::new("ada", "Ada Lovelace");
    let lin = CommentUser::new("lin", "Lin Chen");
    let mira = CommentUser::new("mira", "Mira Patel");
    let noah = CommentUser::new("noah", "Noah Kim");
    let sam = CommentUser::new("sam", "Sam Ortiz");

    view().p(px(24.0)).child(
        stack()
            .direction(StackDirection::Vertical)
            .gap(5.0)
            .child(
                stack()
                    .direction(StackDirection::Vertical)
                    .gap(2.0)
                    .child(
                        text("Single sizes")
                            .text_type(TextType::Supporting)
                            .color(Some(TextColor::Secondary)),
                    )
                    .child(
                        h_stack()
                            .gap(3.0)
                            .v_align(Some(StackCrossAlignment::Center))
                            .wrap(StackWrap::Wrap)
                            .child(
                                comment_pin()
                                    .label("Open comment from Ada Lovelace")
                                    .participants(vec![ada.clone()])
                                    .size(CommentPinSize::Sm)
                                    .is_highlighted(move || highlighted.get())
                                    .click_handler(Some(ButtonClickHandler::new(move |_| {
                                        highlighted.update(|value| *value = !*value);
                                    }))),
                            )
                            .child(
                                comment_pin()
                                    .label("Open comment from Ada Lovelace")
                                    .participants(vec![ada.clone()])
                                    .size(CommentPinSize::Md),
                            )
                            .child(
                                comment_pin()
                                    .label("Open comment from Ada Lovelace")
                                    .participants(vec![ada.clone()])
                                    .size(CommentPinSize::Lg)
                                    .unread_count(1.0),
                            )
                            .child(
                                comment_pin()
                                    .label("Pending comment anchor")
                                    .participants(vec![ada.clone()])
                                    .is_disabled(true),
                            ),
                    ),
            )
            .child(
                stack()
                    .direction(StackDirection::Vertical)
                    .gap(2.0)
                    .child(
                        text("Grouped threads with unread activity")
                            .text_type(TextType::Supporting)
                            .color(Some(TextColor::Secondary)),
                    )
                    .child(
                        h_stack()
                            .gap(3.0)
                            .v_align(Some(StackCrossAlignment::Center))
                            .wrap(StackWrap::Wrap)
                            .child(
                                comment_pin()
                                    .label("Open 4 grouped annotations from Ada and Lin, 2 unread")
                                    .participants(vec![ada.clone(), lin.clone()])
                                    .thread_count(4.0)
                                    .unread_count(2.0),
                            )
                            .child(
                                comment_pin()
                                    .label("Open 6 grouped annotations from Ada, Lin, and others")
                                    .participants(vec![ada, lin, mira, noah, sam])
                                    .thread_count(6.0)
                                    .unread_count(0.0)
                                    .size(CommentPinSize::Md),
                            ),
                    ),
            )
            .child(
                h_stack()
                    .gap(2.0)
                    .v_align(Some(StackCrossAlignment::Center))
                    .child(
                        button("Highlight pin")
                            .size(ButtonSize::Sm)
                            .on_click(move || highlighted.update(|value| *value = !*value)),
                    )
                    .child(text(move || {
                        format!("Highlighted: {}", highlighted.get())
                    })),
            ),
    )
}
