use astryx_nsh::{
    NodeContent, StackAlignment, StackDirection, ToggleChangeHandler, icon, stack, toggle_button,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let is_favorited = signal(false);
    let is_bookmarked = signal(true);
    let is_muted = signal(false);

    view().p(px(24.)).child(
        stack()
            .direction(StackDirection::Horizontal)
            .gap(3.0)
            .v_align(Some(StackAlignment::Center))
            .child(
                toggle_button()
                    .label("Favorite")
                    .icon(Some(NodeContent::new(|| icon("star"))))
                    .is_pressed(is_favorited)
                    .on_pressed_change(Some(ToggleChangeHandler::new(move |(next, _)| {
                        is_favorited.set(next)
                    })))
                    .is_icon_only(true),
            )
            .child(
                toggle_button()
                    .label("Bookmark")
                    .icon(Some(NodeContent::new(|| icon("bookmark"))))
                    .is_pressed(is_bookmarked)
                    .on_pressed_change(Some(ToggleChangeHandler::new(move |(next, _)| {
                        is_bookmarked.set(next)
                    })))
                    .is_icon_only(true),
            )
            .child(
                toggle_button()
                    .label("Notifications")
                    .icon(Some(NodeContent::new(|| icon("notification"))))
                    .is_pressed(is_muted)
                    .on_pressed_change(Some(ToggleChangeHandler::new(move |(next, _)| {
                        is_muted.set(next)
                    })))
                    .children(Some(NodeContent::from("Notifications"))),
            ),
    )
}
