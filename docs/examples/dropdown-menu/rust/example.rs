use astryx_nsh::{
    ButtonClickHandler, DropdownMenuButtonProps, DropdownMenuOption, NodeContent, dropdown_menu,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    view().p(px(24.0)).child(
        dropdown_menu()
            .button(DropdownMenuButtonProps {
                label: "Actions".into(),
                ..Default::default()
            })
            .items(vec![
                DropdownMenuOption {
                    label: NodeContent::from("Edit"),
                    on_click: Some(ButtonClickHandler::new(|_| {})),
                    ..Default::default()
                },
                DropdownMenuOption {
                    label: NodeContent::from("Duplicate"),
                    on_click: Some(ButtonClickHandler::new(|_| {})),
                    ..Default::default()
                },
                DropdownMenuOption {
                    label: NodeContent::from("Delete"),
                    on_click: Some(ButtonClickHandler::new(|_| {})),
                    ..Default::default()
                },
            ]),
    )
}
