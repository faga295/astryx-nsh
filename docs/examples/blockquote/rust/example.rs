use astryx_nsh::{NodeContent, blockquote};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    blockquote()
        .children(Some(NodeContent::Text(
            "Simplicity is prerequisite for reliability.".into(),
        )))
        .cite(Some(NodeContent::Text("Edsger W. Dijkstra".into())))
}
