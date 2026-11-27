use astryx_nsh::{
    DropdownMenuEvent, DropdownMenuItemVariant, button, dropdown_menu, dropdown_menu_divider,
    dropdown_menu_item, dropdown_menu_sub_menu,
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
                        .label("Project actions")
                        .open(move || Some(open.get()))
                        .on_open_change(move |event: &DropdownMenuEvent| {
                            let DropdownMenuEvent::OpenChange(next, _) = event;
                            open.set(*next);
                        })
                        .child(
                            dropdown_menu_item()
                                .label("Rename")
                                .on_select(move || select("Rename")),
                        )
                        .child(
                            dropdown_menu_item()
                                .label("Duplicate")
                                .disabled(true)
                                .on_select(move || select("Duplicate")),
                        )
                        .child(
                            dropdown_menu_sub_menu().label("Share").child(
                                dropdown_menu_item()
                                    .label("Copy link")
                                    .on_select(move || select("Copy link")),
                            ),
                        )
                        .child(dropdown_menu_divider())
                        .child(
                            dropdown_menu_item()
                                .label("Show archived")
                                .checked(move || Some(show_archived.get()))
                                .close_on_select(false)
                                .on_select(move || show_archived.update(|value| *value = !*value)),
                        )
                        .child(
                            dropdown_menu_item()
                                .label("Archive")
                                .variant(DropdownMenuItemVariant::Destructive)
                                .on_select(move || select("Archive")),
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
                    .align(Align::End)
                    .label("More actions")
                    .child(
                        dropdown_menu_item()
                            .label("Export")
                            .on_select(move || select("Export")),
                    ),
            ),
        )
}
