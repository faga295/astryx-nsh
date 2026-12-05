use astryx_nsh::{
    ButtonClickHandler, ContextMenuOption, ContextMenuTriggerAs, DropdownMenuItemVariant,
    NodeContent, context_menu, context_menu_checkbox_item, context_menu_divider, context_menu_item,
    theme,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let last_action = signal("None");
    let show_hidden = signal(false);
    let is_open = signal(false);

    view()
        .w(px(384.))
        .gap(px(16.))
        .child(
            context_menu()
                .label("File actions")
                .menu_width(DefiniteLength::from(px(200.)))
                .on_open_change(move |next: &bool| is_open.set(*next))
                .menu_content(NodeContent::new(move || {
                    view()
                        .child(
                            context_menu_item()
                                .label(NodeContent::from("Rename"))
                                .on_click(move || last_action.set("Rename")),
                        )
                        .child(
                            context_menu_item()
                                .label(NodeContent::from("Copy path"))
                                .on_click(move || last_action.set("Copy path")),
                        )
                        .child(context_menu_divider())
                        .child(
                            context_menu_checkbox_item()
                                .label(NodeContent::from("Show hidden files"))
                                .value(show_hidden)
                                .on_change(move |next: &bool| show_hidden.set(*next)),
                        )
                        .child(context_menu_divider())
                        .child(
                            context_menu_item()
                                .label(NodeContent::from("Delete"))
                                .variant(DropdownMenuItemVariant::Destructive)
                                .on_click(move || last_action.set("Delete")),
                        )
                }))
                .children(NodeContent::new(|| {
                    view()
                        .h(px(96.))
                        .items_center()
                        .justify_center()
                        .rounded(px(8.))
                        .border_1()
                        .border_color(theme::border)
                        .bg(theme::neutral)
                        .p(px(16.))
                        .child(text("Right-click or long-press this surface"))
                })),
        )
        .child(
            view()
                .flex_row()
                .items_center()
                .gap(px(8.))
                .child(text("Inline trigger:"))
                .child(
                    context_menu()
                        .label("Token actions")
                        .trigger_as(ContextMenuTriggerAs::Span)
                        .items(vec![
                            ContextMenuOption {
                                id: Some("inspect".into()),
                                label: NodeContent::from("Inspect token"),
                                on_click: Some(ButtonClickHandler::new(move |_| {
                                    last_action.set("Inspect token");
                                })),
                                ..Default::default()
                            },
                            ContextMenuOption {
                                id: Some("copy".into()),
                                label: NodeContent::from("Copy token"),
                                on_click: Some(ButtonClickHandler::new(move |_| {
                                    last_action.set("Copy token");
                                })),
                                ..Default::default()
                            },
                        ])
                        .children(NodeContent::new(|| {
                            view()
                                .rounded(px(6.))
                                .bg(theme::neutral)
                                .px(px(8.))
                                .py(px(4.))
                                .child(text("release-v2"))
                        })),
                ),
        )
        .child(text(move || format!("Last action: {}", last_action.get())))
        .child(text(move || {
            format!(
                "Hidden files: {} · Menu open: {}",
                if show_hidden.get() { "shown" } else { "hidden" },
                is_open.get()
            )
        }))
}
