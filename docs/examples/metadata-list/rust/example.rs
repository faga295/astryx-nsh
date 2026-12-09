use astryx_nsh::{NodeContent, metadata_list, metadata_list_item};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    view().p(px(24.0)).child(
        metadata_list().children(NodeContent::List(vec![
            NodeContent::new(|| metadata_list_item().label("Name").children("MetadataList")),
            NodeContent::new(|| metadata_list_item().label("Status").children("Active")),
            NodeContent::new(|| metadata_list_item().label("Owner").children("Joey")),
        ])),
    )
}
