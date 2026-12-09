use astryx_nsh::{ButtonVariant, NodeContent, TextType, button, popover, text};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let is_open = signal(false);
    view().p(px(24.0)).child(
        popover()
            .is_open(move || Some(is_open.get()))
            .on_open_change(move |next: &bool| is_open.set(*next))
            .content(NodeContent::element(
                text("Popover content goes here.").text_type(TextType::Body),
            ))
            .child(button("Open popover").variant(ButtonVariant::Secondary)),
    )
}
