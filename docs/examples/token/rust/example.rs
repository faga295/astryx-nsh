use astryx_nsh::{
    ButtonClickHandler, IconColor, IconSize, NodeContent, StackAlignment, StackDirection,
    TokenColor, icon, stack, token,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    view().p(px(24.)).child(
        stack()
            .direction(StackDirection::Horizontal)
            .gap(2.0)
            .v_align(Some(StackAlignment::Center))
            .child(token().label("Default"))
            .child(
                token()
                    .label("Removable")
                    .color(TokenColor::Blue)
                    .remove_handler(Some(ButtonClickHandler::new(|_| {}))),
            )
            .child(
                token()
                    .label("Design")
                    .color(TokenColor::Purple)
                    .icon(Some(NodeContent::new(|| {
                        icon("tag").size(IconSize::Sm).color(IconColor::Inherit)
                    }))),
            ),
    )
}
