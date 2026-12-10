use astryx_nsh::{
    CodeBlockLength, NodeContent, SpacingStep, StackDirection, TextColor, TextType, card, carousel,
    heading, stack,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let step = |title: &'static str, body: &'static str| {
        card()
            .padding(3.)
            .width(Some(CodeBlockLength::Points(200.)))
            .children(Some(NodeContent::new(move || {
                stack()
                    .direction(StackDirection::Vertical)
                    .gap(SpacingStep::from(1.))
                    .child(heading(5, title))
                    .child(
                        astryx_nsh::text(body)
                            .text_type(TextType::Supporting)
                            .color(Some(TextColor::Secondary)),
                    )
            })))
    };

    view().p(px(24.)).child(
        view().max_w(px(500.)).child(
            carousel()
                .gap(SpacingStep::from(2.))
                .has_snap(true)
                .has_buttons(false)
                .label("Workflow steps")
                .child(step("Design", "Create wireframes and prototypes."))
                .child(step("Develop", "Build components and pages."))
                .child(step("Test", "Write tests and fix bugs."))
                .child(step("Deploy", "Ship to production."))
                .child(step("Monitor", "Track performance and errors.")),
        ),
    )
}
