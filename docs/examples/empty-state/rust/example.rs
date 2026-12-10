use astryx_nsh::{
    ButtonVariant, IconSize, NodeContent, ToastOptions, button, empty_state, icon, toast_viewport,
    use_toast,
};
use nsh_core::prelude::*;

#[component]
fn EmptyStateDemo() -> impl IntoElement {
    let show_toast = use_toast();
    view().p(px(24.)).child(
        empty_state("No results found")
            .icon(NodeContent::new(|| icon("search").size(IconSize::Lg)))
            .description("Try adjusting your search or filters to find what you need.")
            .actions(NodeContent::new(move || {
                button("Clear filters")
                    .variant(ButtonVariant::Secondary)
                    .on_click(move || {
                        let _ = show_toast.show(ToastOptions::new(
                            "Demo: your filters would be cleared here",
                        ));
                    })
            })),
    )
}

pub fn scene() -> impl IntoElement {
    toast_viewport().child(empty_state_demo())
}
