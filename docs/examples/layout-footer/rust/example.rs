use astryx_nsh::{
    ButtonVariant, CodeBlockLength, LayoutHeight, NodeContent, SpacingStep, StackCrossAlignment,
    StackMainAlignment, TextColor, TextType, button, h_stack, heading, layout, layout_content,
    layout_footer, section, text as astryx_text, v_stack,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let saved = signal(false);

    view().p(px(24.0)).child(
        section()
            .padding(Some(SpacingStep::from(4.0)))
            .height(Some(CodeBlockLength::Points(240.0)))
            .children(Some(NodeContent::new(move || {
                layout()
                    .height(LayoutHeight::Fill)
                    .content(Some(NodeContent::new(move || {
                        layout_content().children(Some(NodeContent::new(move || {
                            v_stack().gap(2.0).child(heading(4, "Publish changes")).child(
                                astryx_text(move || {
                                    if saved.get() {
                                        "All workspace configuration changes have been saved."
                                    } else {
                                        "2 unsaved edits are ready to publish from the pinned footer bar."
                                    }
                                })
                                .text_type(TextType::Body)
                                .color(TextColor::Secondary),
                            )
                        })))
                    })))
                    .footer(Some(NodeContent::new(move || {
                        layout_footer()
                            .has_divider(Some(true))
                            .padding(Some(SpacingStep::from(3.0)))
                            .label("Form actions")
                            .children(Some(NodeContent::new(move || {
                                h_stack()
                                    .gap(2.0)
                                    .v_align(Some(StackCrossAlignment::Center))
                                    .h_align(Some(StackMainAlignment::Between))
                                    .child(
                                        astryx_text(move || {
                                            if saved.get() { "Saved" } else { "Draft" }
                                        })
                                        .text_type(TextType::Supporting)
                                        .color(TextColor::Secondary),
                                    )
                                    .child(
                                        h_stack()
                                            .gap(2.0)
                                            .child(
                                                button("Reset")
                                                    .variant(ButtonVariant::Ghost)
                                                    .on_click(move || saved.set(false)),
                                            )
                                            .child(
                                                button("Save changes")
                                                    .variant(ButtonVariant::Primary)
                                                    .on_click(move || saved.set(true)),
                                            ),
                                    )
                            })))
                    })))
            }))),
    )
}
