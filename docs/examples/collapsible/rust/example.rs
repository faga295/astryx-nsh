use astryx_nsh::{NodeContent, TextType, collapsible};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    view().p(px(24.0)).child(
        collapsible()
            .trigger("Click to expand")
            .children(Some(NodeContent::element(
                astryx_nsh::text(
                    "This content is revealed when the collapsible is expanded. It can contain any components.",
                )
                .text_type(TextType::Body),
            ))),
    )
}
