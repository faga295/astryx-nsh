use astryx_nsh::{ContentRenderer, NodeContent, OverflowItem, overflow_list};
use nsh_core::prelude::*;
pub fn scene() -> impl IntoElement {
    overflow_list()
        .max_visible_items(Some(2u32))
        .children(NodeContent::List(
            ["Design", "Development", "Sales"]
                .map(NodeContent::from)
                .to_vec(),
        ))
        .overflow_renderer(Some(ContentRenderer::new(|items: &Vec<OverflowItem>| {
            text(format!("+{}", items.len()))
        })))
}
