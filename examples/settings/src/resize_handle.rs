use astryx_nsh::{resize_handle, theme};
use nsh_core::{geometry::Axis, prelude::*};

pub fn split_panes() -> impl IntoElement {
    let width = signal(120.);
    let height = signal(64.);
    view()
        .gap(px(16.))
        .child(
            view()
                .flex_row()
                .h(px(80.))
                .child(
                    pane(text(move || format!("Sidebar: {}", width.get())))
                        .flex_shrink_0()
                        .w(move || px(width.get())),
                )
                .child(
                    resize_handle("Sidebar width")
                        .size(width)
                        .min_size(80.)
                        .max_size(180.)
                        .has_divider(true)
                        .on_resize(move |size: &f32| width.set(*size)),
                )
                .child(pane(text("Workspace")).flex_1()),
        )
        .child(
            view()
                .h(px(136.))
                .child(pane(text("Editor")).flex_1())
                .child(
                    resize_handle("Console height")
                        .axis(Axis::Vertical)
                        .is_reversed(true)
                        .size(height)
                        .min_size(40.)
                        .max_size(96.)
                        .is_always_visible(false)
                        .has_divider(true)
                        .on_resize(move |size: &f32| height.set(*size)),
                )
                .child(
                    pane(text(move || format!("Console: {}", height.get())))
                        .flex_shrink_0()
                        .h(move || px(height.get())),
                ),
        )
}

fn pane(content: impl IntoElement) -> View {
    view()
        .rounded(px(6.))
        .px(px(8.))
        .justify_center()
        .bg(theme::neutral)
        .child(content)
}
