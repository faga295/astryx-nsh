use astryx_nsh::{NodeContent, SpacingStep, StackDirection, blockquote, stack};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    view().p(px(24.)).child(
        stack()
            .direction(StackDirection::Vertical)
            .gap(SpacingStep::from(4.))
            .width(DefiniteLength::from(px(500.)))
            .max_width(DefiniteLength::from(relative(1.)))
            .child(blockquote().children(Some(NodeContent::from(
                "Design is not just what it looks like and feels like. Design is how it works.",
            ))))
            .child(
                blockquote()
                    .cite(Some(NodeContent::from("Steve Jobs")))
                    .children(Some(NodeContent::from(
                        "The people who are crazy enough to think they can change the world are the ones who do.",
                    ))),
            ),
    )
}
