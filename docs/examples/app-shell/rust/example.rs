use astryx_nsh::{AppShellVariant, NodeContent, SpacingStep, app_shell, button};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let page = signal("Overview");
    app_shell()
        .variant(AppShellVariant::Section)
        .content_padding(SpacingStep::from(4.))
        .banner(NodeContent::from("Project workspace"))
        .top_nav(NodeContent::from("Astryx Studio"))
        .side_nav(NodeContent::new(move || {
            view()
                .gap(px(8.))
                .p(px(8.))
                .child(button("Overview").on_click(move || page.set("Overview")))
                .child(button("Activity").on_click(move || page.set("Activity")))
        }))
        .child(text(move || page.get()))
}
