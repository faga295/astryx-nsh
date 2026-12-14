use astryx_nsh::{
    BadgeVariant, ButtonSize, ButtonVariant, CodeBlockLength, NodeContent, StackCrossAlignment,
    StackItemSize, TextColor, TextType, badge, button, card, h_stack, heading, stack_item,
    text as astryx_text, v_stack,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    view().p(px(24.0)).child(
        card()
            .width(Some(CodeBlockLength::Points(440.0)))
            .max_width(Some(CodeBlockLength::Css("100%".into())))
            .children(Some(NodeContent::new(|| {
                h_stack()
                    .gap(3.0)
                    .v_align(Some(StackCrossAlignment::Start))
                    .child(badge().label("NEW").variant(BadgeVariant::Info))
                    .child(
                        stack_item().size(StackItemSize::Fill).child(
                            v_stack().gap(1.0).child(heading(4, "Release notes")).child(
                                astryx_text(
                                    "StackItem with size=\"fill\" expands into the remaining horizontal space while sibling items keep their intrinsic width.",
                                )
                                .text_type(TextType::Body)
                                .color(TextColor::Secondary),
                            ),
                        ),
                    )
                    .child(
                        stack_item()
                            .cross_align_self(Some(StackCrossAlignment::End))
                            .child(
                                button("Review")
                                    .size(Some(ButtonSize::Sm))
                                    .variant(ButtonVariant::Secondary),
                            ),
                    )
            }))),
    )
}
