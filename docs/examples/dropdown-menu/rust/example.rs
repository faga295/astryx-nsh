use astryx_nsh::{
    DropdownMenuButtonProps, DropdownMenuOption, DropdownMenuPresentation, NodeContent,
    dropdown_menu,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    view().p(px(24.0)).child(
        dropdown_menu()
            .button(DropdownMenuButtonProps {
                label: "Actions".into(),
                ..Default::default()
            })
            .presentation(DropdownMenuPresentation::Popover)
            .items(vec![
                DropdownMenuOption {
                    label: NodeContent::from("Edit project"),
                    icon: Some(NodeContent::from("wrench")),
                    ..Default::default()
                },
                DropdownMenuOption {
                    label: NodeContent::from("Duplicate project"),
                    icon: Some(NodeContent::from("copy")),
                    ..Default::default()
                },
                DropdownMenuOption {
                    label: NodeContent::from("Share project"),
                    icon: Some(NodeContent::from("externalLink")),
                    ..Default::default()
                },
                DropdownMenuOption {
                    label: NodeContent::from("Archive project"),
                    icon: Some(NodeContent::from("stop")),
                    ..Default::default()
                },
            ]),
    )
}
