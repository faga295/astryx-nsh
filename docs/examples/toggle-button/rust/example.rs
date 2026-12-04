use astryx_nsh::{ToggleChangeHandler, toggle_button};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let bold = signal(false);
    toggle_button()
        .label("Bold")
        .is_pressed(bold)
        .on_pressed_change(Some(ToggleChangeHandler::new(move |(next, _)| {
            bold.set(next)
        })))
}
