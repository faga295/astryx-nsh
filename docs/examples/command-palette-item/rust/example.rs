use astryx_nsh::{
    IconColor, IconSize, NodeContent, StackCrossAlignment, StackMainAlignment, TextColor, TextType,
    card, command_palette_item, command_palette_list, h_stack, icon, kbd, text, v_stack,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let selected = signal(SharedString::from("open-file"));

    view().p(px(24.0)).child(
        v_stack()
            .gap(3.0)
            .max_width(Some(DefiniteLength::from(px(480.0))))
            .child(
                card()
                    .padding(2.0)
                    .children(Some(NodeContent::new(move || {
                        command_palette_list()
                            .label(Some("Command options".into()))
                            .children(NodeContent::List(vec![
                                NodeContent::new(move || {
                                    command_palette_item()
                                        .value("open-file")
                                        .is_selected(move || Some(selected.get() == "open-file"))
                                        .on_select(move |val: &SharedString| {
                                            selected.set(val.clone())
                                        })
                                        .children(NodeContent::new(|| {
                                            h_stack()
                                                .gap(2.0)
                                                .v_align(Some(StackCrossAlignment::Center))
                                                .justify(Some(StackMainAlignment::Between))
                                                .width(Some(DefiniteLength::from(relative(1.0))))
                                                .child(
                                                    h_stack()
                                                        .gap(2.0)
                                                        .v_align(Some(StackCrossAlignment::Center))
                                                        .child(
                                                            icon("document")
                                                                .size(IconSize::Sm)
                                                                .color(IconColor::Secondary),
                                                        )
                                                        .child(text("Open file")),
                                                )
                                                .child(kbd().keys("mod+p"))
                                        }))
                                }),
                                NodeContent::new(move || {
                                    command_palette_item()
                                        .value("search-repo")
                                        .is_highlighted(move || {
                                            Some(selected.get() != "search-repo")
                                        })
                                        .is_selected(move || Some(selected.get() == "search-repo"))
                                        .on_select(move |val: &SharedString| {
                                            selected.set(val.clone())
                                        })
                                        .children(NodeContent::new(|| {
                                            h_stack()
                                                .gap(2.0)
                                                .v_align(Some(StackCrossAlignment::Center))
                                                .justify(Some(StackMainAlignment::Between))
                                                .width(Some(DefiniteLength::from(relative(1.0))))
                                                .child(
                                                    h_stack()
                                                        .gap(2.0)
                                                        .v_align(Some(StackCrossAlignment::Center))
                                                        .child(
                                                            icon("search")
                                                                .size(IconSize::Sm)
                                                                .color(IconColor::Secondary),
                                                        )
                                                        .child(text("Search repository")),
                                                )
                                                .child(kbd().keys("mod+shift+f"))
                                        }))
                                }),
                                NodeContent::new(move || {
                                    command_palette_item()
                                        .value("deploy-prod")
                                        .is_disabled(true)
                                        .on_select(move |val: &SharedString| {
                                            selected.set(val.clone())
                                        })
                                        .children(NodeContent::new(|| {
                                            h_stack()
                                                .gap(2.0)
                                                .v_align(Some(StackCrossAlignment::Center))
                                                .width(Some(DefiniteLength::from(relative(1.0))))
                                                .child(
                                                    icon("rocket")
                                                        .size(IconSize::Sm)
                                                        .color(IconColor::Secondary),
                                                )
                                                .child(text("Deploy to production (locked)"))
                                        }))
                                }),
                            ]))
                    }))),
            )
            .child(
                text(move || format!("Selected item: {}", selected.get()))
                    .text_type(TextType::Supporting)
                    .color(TextColor::Secondary),
            ),
    )
}
