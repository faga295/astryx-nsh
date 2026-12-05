use astryx_nsh::{
    NodeContent, TextColor, TextSize, rich_text_editor, rich_text_editor_auto_link_plugin, text,
    v_stack,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let detected = signal(Option::<SharedString>::None);
    v_stack()
        .gap(3.)
        .child(
            rich_text_editor()
                .label("Announcement")
                .placeholder("Type https://astryx.dev followed by a space…")
                .plugins(NodeContent::element(
                    rich_text_editor_auto_link_plugin()
                        .on_change(move |url: &Option<SharedString>| detected.set(url.clone())),
                )),
        )
        .child(
            text(move || {
                format!(
                    "Last auto-linked URL: {}",
                    detected.get().as_deref().unwrap_or("none")
                )
            })
            .size(TextSize::Small)
            .color(TextColor::Secondary),
        )
}
