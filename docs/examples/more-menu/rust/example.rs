use astryx_nsh::{ButtonClickHandler, DropdownMenuOption, more_menu};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let result = signal("No action selected");
    let actions = ["Rename", "Duplicate"].map(|label| DropdownMenuOption {
        label: label.into(),
        on_click: Some(ButtonClickHandler::new(move |_| result.set(label))),
        ..Default::default()
    });
    view()
        .items_start()
        .gap(px(8.))
        .child(more_menu().label("File actions").items(actions.to_vec()))
        .child(text(move || result.get()))
}
