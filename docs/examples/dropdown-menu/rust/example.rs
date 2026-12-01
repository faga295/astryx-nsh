use astryx_nsh::{
    ButtonClickHandler, DropdownMenuButtonProps, DropdownMenuItemVariant, DropdownMenuOption,
    DropdownMenuTriggerProps, NodeContent, button, dropdown_menu, dropdown_menu_checkbox_item,
    dropdown_menu_divider, dropdown_menu_item, dropdown_menu_sub_menu,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let open = signal(false);
    let show_archived = signal(false);
    let result = signal("No action selected");
    let selections = signal(0);
    let select = move |label| {
        result.set(label);
        selections.update(|count| *count += 1);
    };

    view()
        .flex_1()
        .gap(px(16.0))
        .child(
            view()
                .flex_row()
                .gap(px(16.0))
                .child(button("Back").on_click(move || select("Back")))
                .child(
                    dropdown_menu()
                        .button(DropdownMenuButtonProps {
                            label: "Project actions".into(),
                            ..Default::default()
                        })
                        .is_menu_open(move || Some(open.get()))
                        .on_open_change(move |next: &bool| open.set(*next))
                        .child(
                            dropdown_menu_item()
                                .label(NodeContent::from("Rename"))
                                .on_click(move || select("Rename")),
                        )
                        .child(
                            dropdown_menu_item()
                                .label(NodeContent::from("Duplicate"))
                                .is_disabled(true)
                                .on_click(move || select("Duplicate")),
                        )
                        .child(
                            dropdown_menu_sub_menu()
                                .menu_data_test_id("share-menu")
                                .label(NodeContent::from("Share"))
                                .child(
                                    dropdown_menu_item()
                                        .label(NodeContent::from("Copy link"))
                                        .on_click(move || select("Copy link")),
                                ),
                        )
                        .child(dropdown_menu_divider())
                        .child(
                            dropdown_menu_checkbox_item()
                                .label(NodeContent::from("Show archived"))
                                .value(show_archived)
                                .on_change(move |next: &bool| show_archived.set(*next)),
                        )
                        .child(
                            dropdown_menu_item()
                                .label(NodeContent::from("Archive"))
                                .variant(DropdownMenuItemVariant::Destructive)
                                .on_click(move || select("Archive")),
                        ),
                )
                .child(button("Refresh").on_click(move || select("Refresh"))),
        )
        .child(text(move || result.get()))
        .child(text(move || format!("Actions: {}", selections.get())))
        .child(text(move || {
            if show_archived.get() {
                "Showing all projects"
            } else {
                "Showing active projects"
            }
        }))
        .child(view().flex_1())
        .child(
            view().w(relative(1.0)).flex_row().justify_end().child(
                dropdown_menu()
                    .alignment(Align::End)
                    .render_trigger(|props: &DropdownMenuTriggerProps| {
                        let on_click = props.on_click.clone();
                        let control = element_ref();
                        props.trigger_ref.attach(control);
                        button("More actions")
                            .element_ref(&control)
                            .on_click(move || on_click.call())
                    })
                    .items(vec![DropdownMenuOption {
                        id: Some("export".into()),
                        label: NodeContent::new(|| text("Export")),
                        icon: Some(NodeContent::new(|| text("↓"))),
                        on_click: Some(ButtonClickHandler::new(move |_| select("Export"))),
                        ..Default::default()
                    }]),
            ),
        )
}
