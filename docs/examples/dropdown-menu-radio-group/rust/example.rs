use astryx_nsh::{
    DropdownMenuButtonProps, NodeContent, TextColor, TextType, dropdown_menu,
    dropdown_menu_radio_group, dropdown_menu_radio_item, text, v_stack,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let sort = signal(Some(SharedString::from("updated")));

    view().p(px(24.0)).child(
        v_stack()
            .gap(3.0)
            .child(
                dropdown_menu()
                    .button(DropdownMenuButtonProps {
                        label: "Sort by".into(),
                        ..Default::default()
                    })
                    .menu_width(Some(DefiniteLength::from(px(220.0))))
                    .child(
                        dropdown_menu_radio_group()
                            .label("Sort order")
                            .value(sort)
                            .on_change(move |next: &SharedString| sort.set(Some(next.clone())))
                            .child(
                                dropdown_menu_radio_item()
                                    .value("name")
                                    .label(NodeContent::from("Name (A–Z)")),
                            )
                            .child(
                                dropdown_menu_radio_item()
                                    .value("updated")
                                    .label(NodeContent::from("Last updated")),
                            )
                            .child(
                                dropdown_menu_radio_item()
                                    .value("size")
                                    .label(NodeContent::from("File size")),
                            ),
                    ),
            )
            .child(
                text(move || format!("Sorted by: {}", sort.get().unwrap_or_default()))
                    .text_type(TextType::Supporting)
                    .color(TextColor::Secondary),
            ),
    )
}
