use astryx_nsh::{NodeContent, link};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let status = signal("Ready");
    view()
        .gap(px(12.))
        .child(
            link(NodeContent::from("Guide"))
                .href("/guide")
                .has_underline(true)
                .on_click(move |e| {
                    e.prevent_default();
                    status.set("Opened guide");
                }),
        )
        .child(
            link(NodeContent::from("Show details")).on_click(move |_| status.set("Details shown")),
        )
        .child(
            link(NodeContent::from("Website"))
                .href("https://example.com/")
                .is_external_link(true),
        )
        .child(
            link(NodeContent::from("Archive"))
                .href("/archive")
                .is_disabled(true),
        )
        .child(text(move || status.get()))
}
