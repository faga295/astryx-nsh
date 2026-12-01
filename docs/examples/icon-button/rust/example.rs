use astryx_nsh::{IconSize, NodeContent, icon, icon_button};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let copies = signal(0);
    let glyph = |name| NodeContent::new(move || icon(name).size(IconSize::Sm));
    view()
        .flex_row()
        .items_center()
        .gap(px(12.))
        .child(
            icon_button("Copy", glyph("copy"))
                .tooltip("Copy to clipboard")
                .on_click(move || copies.update(|n| *n += 1)),
        )
        .child(icon_button("Unavailable", glyph("close")).is_disabled(true))
        .child(text(move || format!("Copies: {}", copies.get())))
}
