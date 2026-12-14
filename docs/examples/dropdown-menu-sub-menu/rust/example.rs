use astryx_nsh::{
    DropdownMenuButtonProps, DropdownMenuItemVariant, DropdownMenuSubMenuPresentation, NodeContent,
    TextColor, TextType, dropdown_menu, dropdown_menu_divider, dropdown_menu_item,
    dropdown_menu_sub_menu, text, v_stack,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let last_action = signal(SharedString::from(
        "Open Document to explore nested submenus",
    ));

    view().p(px(24.0)).child(
        v_stack()
            .gap(3.0)
            .child(
                dropdown_menu()
                    .button(DropdownMenuButtonProps {
                        label: "Document".into(),
                        ..Default::default()
                    })
                    .menu_width(Some(DefiniteLength::from(px(220.0))))
                    .child(
                        dropdown_menu_item()
                            .label(NodeContent::from("Rename"))
                            .icon(NodeContent::from("edit"))
                            .on_click(move || last_action.set("Selected: Rename".into())),
                    )
                    .child(
                        dropdown_menu_sub_menu()
                            .label(NodeContent::from("Share"))
                            .description(NodeContent::from("Collaborators and links"))
                            .icon(NodeContent::from("share"))
                            .presentation(DropdownMenuSubMenuPresentation::Adaptive)
                            .child(
                                dropdown_menu_item()
                                    .label(NodeContent::from("Copy link"))
                                    .icon(NodeContent::from("copy"))
                                    .on_click(move || {
                                        last_action.set("Selected: Share > Copy link".into())
                                    }),
                            )
                            .child(
                                dropdown_menu_item()
                                    .label(NodeContent::from("Invite people"))
                                    .icon(NodeContent::from("users"))
                                    .on_click(move || {
                                        last_action.set("Selected: Share > Invite people".into())
                                    }),
                            ),
                    )
                    .child(
                        dropdown_menu_sub_menu()
                            .label(NodeContent::from("Export as"))
                            .icon(NodeContent::from("download"))
                            .presentation(DropdownMenuSubMenuPresentation::Adaptive)
                            .child(
                                dropdown_menu_item()
                                    .label(NodeContent::from("Markdown (.md)"))
                                    .icon(NodeContent::from("document"))
                                    .on_click(move || {
                                        last_action.set("Selected: Export as > Markdown".into())
                                    }),
                            )
                            .child(
                                dropdown_menu_item()
                                    .label(NodeContent::from("JSON (.json)"))
                                    .icon(NodeContent::from("code"))
                                    .on_click(move || {
                                        last_action.set("Selected: Export as > JSON".into())
                                    }),
                            ),
                    )
                    .child(dropdown_menu_divider())
                    .child(
                        dropdown_menu_item()
                            .label(NodeContent::from("Delete"))
                            .icon(NodeContent::from("delete"))
                            .variant(DropdownMenuItemVariant::Destructive)
                            .on_click(move || last_action.set("Selected: Delete".into())),
                    ),
            )
            .child(
                text(move || last_action.get())
                    .text_type(TextType::Supporting)
                    .color(TextColor::Secondary),
            ),
    )
}
