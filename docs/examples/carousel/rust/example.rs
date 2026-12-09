use astryx_nsh::{CodeBlockLength, NodeContent, card, carousel};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    view().w(px(384.)).p(px(24.)).child(
        carousel()
            .child(
                card()
                    .padding(4.)
                    .width(Some(CodeBlockLength::Points(160.)))
                    .children(Some(NodeContent::from("Slide 1"))),
            )
            .child(
                card()
                    .padding(4.)
                    .width(Some(CodeBlockLength::Points(160.)))
                    .children(Some(NodeContent::from("Slide 2"))),
            )
            .child(
                card()
                    .padding(4.)
                    .width(Some(CodeBlockLength::Points(160.)))
                    .children(Some(NodeContent::from("Slide 3"))),
            ),
    )
}
