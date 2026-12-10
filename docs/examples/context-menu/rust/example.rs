use astryx_nsh::{
    ContextMenuOption, DropdownMenuPresentation, NodeContent, TextColor, card, center,
    context_menu, text,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    view().p(px(24.0)).child(
        context_menu()
            .presentation(DropdownMenuPresentation::Adaptive)
            .items(vec![
                ContextMenuOption {
                    label: NodeContent::from("Cut"),
                    ..Default::default()
                },
                ContextMenuOption {
                    label: NodeContent::from("Copy"),
                    ..Default::default()
                },
                ContextMenuOption {
                    label: NodeContent::from("Paste"),
                    ..Default::default()
                },
            ])
            .children(NodeContent::element(
                card().padding(10.0).children(Some(NodeContent::element(
                    center().children(NodeContent::element(
                        text("Long-press or right-click this area").color(TextColor::Secondary),
                    )),
                ))),
            )),
    )
}
