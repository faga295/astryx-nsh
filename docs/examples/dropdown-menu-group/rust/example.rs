use astryx_nsh::{
    DropdownMenuButtonProps, NodeContent, TextColor, TextType, dropdown_menu,
    dropdown_menu_divider, dropdown_menu_group, dropdown_menu_item, text, v_stack,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let selected = signal(SharedString::from(
        "Open Workspace to browse grouped actions",
    ));

    view().p(px(24.0)).child(
        v_stack()
            .gap(3.0)
            .child(
                dropdown_menu()
                    .button(DropdownMenuButtonProps {
                        label: "Workspace".into(),
                        ..Default::default()
                    })
                    .menu_width(Some(DefiniteLength::from(px(220.0))))
                    .child(
                        dropdown_menu_group()
                            .title(NodeContent::from("Navigation"))
                            .child(
                                dropdown_menu_item()
                                    .label(NodeContent::from("Dashboard"))
                                    .icon(NodeContent::from("home"))
                                    .on_click(move || selected.set("Selected: Dashboard".into())),
                            )
                            .child(
                                dropdown_menu_item()
                                    .label(NodeContent::from("Analytics"))
                                    .icon(NodeContent::from("chart"))
                                    .on_click(move || selected.set("Selected: Analytics".into())),
                            ),
                    )
                    .child(dropdown_menu_divider())
                    .child(
                        dropdown_menu_group()
                            .title(NodeContent::from("Settings"))
                            .child(
                                dropdown_menu_item()
                                    .label(NodeContent::from("Members"))
                                    .icon(NodeContent::from("users"))
                                    .on_click(move || selected.set("Selected: Members".into())),
                            )
                            .child(
                                dropdown_menu_item()
                                    .label(NodeContent::from("Preferences"))
                                    .icon(NodeContent::from("settings"))
                                    .on_click(move || selected.set("Selected: Preferences".into())),
                            ),
                    ),
            )
            .child(
                text(move || selected.get())
                    .text_type(TextType::Supporting)
                    .color(TextColor::Secondary),
            ),
    )
}
