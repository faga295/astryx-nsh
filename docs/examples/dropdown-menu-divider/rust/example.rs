use astryx_nsh::{
    DropdownMenuButtonProps, DropdownMenuItemVariant, NodeContent, TextColor, TextType,
    dropdown_menu, dropdown_menu_divider, dropdown_menu_item, text, v_stack,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let last_action = signal(SharedString::from("Select an action from the File menu"));

    view().p(px(24.0)).child(
        v_stack()
            .gap(3.0)
            .child(
                dropdown_menu()
                    .button(DropdownMenuButtonProps {
                        label: "File".into(),
                        ..Default::default()
                    })
                    .menu_width(Some(DefiniteLength::from(px(200.0))))
                    .child(
                        dropdown_menu_item()
                            .label(NodeContent::from("New file"))
                            .icon(NodeContent::from("document"))
                            .on_click(move || last_action.set("Last action: New file".into())),
                    )
                    .child(
                        dropdown_menu_item()
                            .label(NodeContent::from("Open..."))
                            .icon(NodeContent::from("folder"))
                            .on_click(move || last_action.set("Last action: Open".into())),
                    )
                    .child(dropdown_menu_divider())
                    .child(
                        dropdown_menu_item()
                            .label(NodeContent::from("Export"))
                            .icon(NodeContent::from("download"))
                            .on_click(move || last_action.set("Last action: Export".into())),
                    )
                    .child(
                        dropdown_menu_item()
                            .label(NodeContent::from("Share"))
                            .icon(NodeContent::from("share"))
                            .on_click(move || last_action.set("Last action: Share".into())),
                    )
                    .child(dropdown_menu_divider())
                    .child(
                        dropdown_menu_item()
                            .label(NodeContent::from("Delete"))
                            .icon(NodeContent::from("delete"))
                            .variant(DropdownMenuItemVariant::Destructive)
                            .on_click(move || last_action.set("Last action: Delete".into())),
                    ),
            )
            .child(
                text(move || last_action.get())
                    .text_type(TextType::Supporting)
                    .color(TextColor::Secondary),
            ),
    )
}
