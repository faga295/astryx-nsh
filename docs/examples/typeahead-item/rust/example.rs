use astryx_nsh::{AvatarSize, NodeContent, SearchableItem, avatar, typeahead_item};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    view().p(px(24.)).child(
        typeahead_item()
            .item(SearchableItem {
                id: "1".into(),
                label: "Alice Johnson".into(),
                ..Default::default()
            })
            .icon(Some(NodeContent::new(|| {
                avatar().name("Alice Johnson").size(AvatarSize::Md)
            })))
            .description("Engineer"),
    )
}
