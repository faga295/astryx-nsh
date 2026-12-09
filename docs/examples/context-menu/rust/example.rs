use astryx_nsh::{ContextMenuOption, NodeContent, TextColor, card, context_menu};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    view().p(px(24.0)).child(
        context_menu()
            .items(vec![
                ContextMenuOption {
                    label: NodeContent::from("Edit"),
                    ..Default::default()
                },
                ContextMenuOption {
                    label: NodeContent::from("Duplicate"),
                    ..Default::default()
                },
                ContextMenuOption {
                    kind: Some("divider".into()),
                    ..Default::default()
                },
                ContextMenuOption {
                    label: NodeContent::from("Delete"),
                    ..Default::default()
                },
            ])
            .children(NodeContent::element(
                card().padding(6.0).children(Some(NodeContent::element(
                    astryx_nsh::text("Right-click this area").color(TextColor::Secondary),
                ))),
            )),
    )
}
