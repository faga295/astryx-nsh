use astryx_nsh::{
    ButtonVariant, IconSize, NodeContent, TextColor, TextJustify, TextType, button, empty_state,
    icon, text as astryx_text,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let cleared = signal(false);
    view()
        .gap(px(12.))
        .p(px(24.))
        .child(
            empty_state("No results found")
                .icon(NodeContent::new(|| icon("search").size(IconSize::Lg)))
                .description("Try adjusting your search or filter criteria.")
                .actions(NodeContent::new(move || {
                    button("Clear filters")
                        .variant(ButtonVariant::Secondary)
                        .on_click(move || cleared.set(true))
                })),
        )
        .child(when(
            move || cleared.get(),
            || {
                astryx_text("Filters cleared")
                    .text_type(TextType::Supporting)
                    .color(Some(TextColor::Secondary))
                    .justify(TextJustify::Center)
            },
        ))
}
