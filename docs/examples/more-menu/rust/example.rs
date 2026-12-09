use astryx_nsh::{ButtonClickHandler, DropdownMenuOption, more_menu};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let items = ["Edit", "Duplicate", "Delete"]
        .map(|label| DropdownMenuOption {
            label: label.into(),
            on_click: Some(ButtonClickHandler::new(|_| {})),
            ..Default::default()
        })
        .to_vec();

    view().p(px(24.0)).child(more_menu().items(items))
}
