use astryx_nsh::{
    NodeContent, TextColor, TextType, card, command_palette_group, command_palette_item,
    command_palette_list, text, v_stack,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let selected = signal(SharedString::from("home"));

    let item = move |id: &'static str, label: &'static str| {
        NodeContent::new(move || {
            command_palette_item()
                .value(id)
                .is_selected(move || Some(selected.get() == id))
                .on_select(move |val: &SharedString| selected.set(val.clone()))
                .children(NodeContent::from(label))
        })
    };

    view().p(px(24.0)).child(
        v_stack()
            .gap(3.0)
            .max_width(Some(DefiniteLength::from(px(480.0))))
            .child(
                card()
                    .padding(2.0)
                    .children(Some(NodeContent::new(move || {
                        command_palette_list()
                            .label(Some("Workspace commands".into()))
                            .children(NodeContent::List(vec![
                                NodeContent::new(move || {
                                    command_palette_group().heading("Navigation").children(
                                        NodeContent::List(vec![
                                            item("home", "Go to Home"),
                                            item("settings", "Open Settings"),
                                        ]),
                                    )
                                }),
                                NodeContent::new(move || {
                                    command_palette_group().heading("Actions").children(
                                        NodeContent::List(vec![
                                            item("new-file", "Create New File"),
                                            item("export", "Export Report"),
                                        ]),
                                    )
                                }),
                            ]))
                    }))),
            )
            .child(
                text(move || format!("Selected command: {}", selected.get()))
                    .text_type(TextType::Supporting)
                    .color(TextColor::Secondary),
            ),
    )
}
