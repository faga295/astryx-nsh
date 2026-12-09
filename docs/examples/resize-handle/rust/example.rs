use astryx_nsh::{resize_handle, theme};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let width = signal(160.0_f32);

    view().p(px(24.0)).child(
        view()
            .flex_row()
            .h(px(140.0))
            .child(
                pane(astryx_nsh::text(move || {
                    format!("Sidebar: {}px", width.get().round())
                }))
                .flex_shrink_0()
                .w(move || px(width.get())),
            )
            .child(
                resize_handle("Sidebar width")
                    .size(width)
                    .min_size(100.0)
                    .max_size(260.0)
                    .has_divider(true)
                    .on_resize(move |size: &f32| width.set(*size)),
            )
            .child(pane(astryx_nsh::text("Workspace")).flex_1()),
    )
}

fn pane(content: impl IntoElement) -> View {
    view()
        .rounded(px(6.0))
        .px(px(12.0))
        .justify_center()
        .bg(theme::neutral)
        .child(content)
}
