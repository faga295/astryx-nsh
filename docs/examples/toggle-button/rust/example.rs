use astryx_nsh::{ToggleChangeHandler, toggle_button};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let pressed = signal(false);
    view().p(px(24.)).child(
        toggle_button()
            .label("Bold")
            .is_pressed(pressed)
            .on_pressed_change(Some(ToggleChangeHandler::new(move |(next, _)| {
                pressed.set(next)
            }))),
    )
}
