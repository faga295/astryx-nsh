use astryx_nsh::{
    ButtonVariant, CodeBlockLength, NodeContent, StackCrossAlignment, TextColor, TextType, button,
    card, heading, segmented_control, segmented_control_item, text as astryx_text, v_stack,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let align = signal(SharedString::new_static("start"));
    let enabled = signal(false);

    view().p(px(24.0)).child(
        v_stack()
            .gap(4.0)
            .child(
                segmented_control()
                    .label("Horizontal alignment")
                    .value(align)
                    .on_change(move |next: &SharedString| align.set(next.clone()))
                    .child(segmented_control_item().value("start").label("Start"))
                    .child(segmented_control_item().value("center").label("Center"))
                    .child(segmented_control_item().value("end").label("End")),
            )
            .child(
                card()
                    .width(Some(CodeBlockLength::Points(360.0)))
                    .max_width(Some(CodeBlockLength::Css("100%".into())))
                    .children(Some(NodeContent::new(move || {
                        v_stack()
                            .gap(3.0)
                            .h_align(move || {
                                Some(match align.get().as_ref() {
                                    "center" => StackCrossAlignment::Center,
                                    "end" => StackCrossAlignment::End,
                                    _ => StackCrossAlignment::Start,
                                })
                            })
                            .child(heading(4, "Team updates"))
                            .child(
                                astryx_text(
                                    "Receive a weekly digest of active milestones and completed reviews.",
                                )
                                .text_type(TextType::Body)
                                .color(TextColor::Secondary),
                            )
                            .child(
                                button(move || {
                                    if enabled.get() {
                                        "Digest enabled"
                                    } else {
                                        "Enable digest"
                                    }
                                })
                                .variant(move || {
                                    if enabled.get() {
                                        ButtonVariant::Secondary
                                    } else {
                                        ButtonVariant::Primary
                                    }
                                })
                                .on_click(move || enabled.set(!enabled.get_untracked())),
                            )
                    }))),
            ),
    )
}
