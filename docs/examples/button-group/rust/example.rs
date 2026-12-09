use astryx_nsh::{ButtonVariant, button, button_group};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    view().p(px(24.)).child(
        button_group()
            .label("Actions")
            .child(button("Copy").variant(ButtonVariant::Secondary))
            .child(button("Paste").variant(ButtonVariant::Secondary))
            .child(button("Delete").variant(ButtonVariant::Secondary)),
    )
}
