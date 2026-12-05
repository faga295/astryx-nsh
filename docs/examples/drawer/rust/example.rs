use astryx_nsh::{button, drawer, drawer_header};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let open = signal(false);
    view()
        .child(button("Open details").on_click(move || open.set(true)))
        .child(
            drawer()
                .label("Details")
                .is_open(open)
                .on_open_change(move |next: &bool| open.set(*next))
                .child(drawer_header().title("Project details"))
                .child(button("Close").on_click(move || open.set(false))),
        )
}
