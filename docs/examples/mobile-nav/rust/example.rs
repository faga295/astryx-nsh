use astryx_nsh::{ButtonVariant, MobileNavSide, NodeContent, button, mobile_nav};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let open = signal(false);
    let side = signal(MobileNavSide::Start);
    let section = signal("Overview");

    view()
        .gap(px(16.))
        .child(
            view()
                .flex_row()
                .gap(px(8.))
                .child(
                    button("Open navigation")
                        .variant(ButtonVariant::Primary)
                        .on_click(move || open.set(true)),
                )
                .child(
                    button(move || match side.get() {
                        MobileNavSide::End => "Side: End",
                        _ => "Side: Start",
                    })
                    .on_click(move || {
                        let next = match side.get_untracked() {
                            MobileNavSide::End => MobileNavSide::Start,
                            _ => MobileNavSide::End,
                        };
                        side.set(next);
                    }),
                ),
        )
        .child(text(move || format!("Section: {}", section.get())))
        .child(
            mobile_nav()
                .is_open(move || Some(open.get()))
                .on_open_change(move |next: &bool| open.set(*next))
                .header(Some(NodeContent::from("Workspace")))
                .side(move || side.get())
                .width(300.)
                .children(NodeContent::new(move || {
                    view()
                        .gap(px(8.))
                        .child(nav_item("Overview", section, open))
                        .child(nav_item("Deployments", section, open))
                        .child(nav_item("Settings", section, open))
                })),
        )
}

fn nav_item(
    name: &'static str,
    section: Signal<&'static str>,
    open: Signal<bool>,
) -> impl IntoElement {
    button(name)
        .variant(move || {
            if section.get() == name {
                ButtonVariant::Primary
            } else {
                ButtonVariant::Ghost
            }
        })
        .on_click(move || {
            section.set(name);
            open.set(false);
        })
}
