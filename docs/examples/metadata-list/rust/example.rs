use astryx_nsh::{NodeContent, metadata_list, metadata_list_item};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    view().gap(px(12.)).child(
        metadata_list()
            .title(Some("Build".into()))
            .max_num_of_items(Some(1u32))
            .children(NodeContent::List(vec![
                NodeContent::new(|| metadata_list_item().label("Version").children("1.0")),
                NodeContent::new(|| metadata_list_item().label("Channel").children("Stable")),
            ])),
    )
}
