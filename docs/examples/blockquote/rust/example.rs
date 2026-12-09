use astryx_nsh::{NodeContent, blockquote};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    view().p(px(24.)).child(
        blockquote()
            .cite(Some(NodeContent::from("Steve Jobs")))
            .children(Some(NodeContent::from(
                "Design is not just what it looks like and feels like. Design is how it works.",
            ))),
    )
}
