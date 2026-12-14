use astryx_nsh::{
    DropdownMenuButtonProps, NodeContent, TextColor, TextType, dropdown_menu,
    dropdown_menu_checkbox_item, text, v_stack,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let line_numbers = signal(true);
    let word_wrap = signal(false);
    let minimap = signal(false);
    let auto_save = signal(true);

    view().p(px(24.0)).child(
        v_stack()
            .gap(3.0)
            .child(
                dropdown_menu()
                    .button(DropdownMenuButtonProps {
                        label: "View options".into(),
                        ..Default::default()
                    })
                    .menu_width(Some(DefiniteLength::from(px(240.0))))
                    .child(
                        dropdown_menu_checkbox_item()
                            .label(NodeContent::from("Line numbers"))
                            .description(NodeContent::from("Display gutter line counts"))
                            .value(line_numbers)
                            .on_change(move |next: &bool| line_numbers.set(*next)),
                    )
                    .child(
                        dropdown_menu_checkbox_item()
                            .label(NodeContent::from("Word wrap"))
                            .value(word_wrap)
                            .on_change(move |next: &bool| word_wrap.set(*next)),
                    )
                    .child(
                        dropdown_menu_checkbox_item()
                            .label(NodeContent::from("Minimap"))
                            .value(minimap)
                            .is_disabled(true)
                            .on_change(move |next: &bool| minimap.set(*next)),
                    )
                    .child(
                        dropdown_menu_checkbox_item()
                            .label(NodeContent::from("Auto-save (closes menu)"))
                            .value(auto_save)
                            .has_close_on_select(true)
                            .on_change(move |next: &bool| auto_save.set(*next)),
                    ),
            )
            .child(
                text(move || {
                    let mut enabled = Vec::new();
                    if line_numbers.get() {
                        enabled.push("Line numbers");
                    }
                    if word_wrap.get() {
                        enabled.push("Word wrap");
                    }
                    if auto_save.get() {
                        enabled.push("Auto-save");
                    }
                    if enabled.is_empty() {
                        "Enabled: none".to_string()
                    } else {
                        format!("Enabled: {}", enabled.join(", "))
                    }
                })
                .text_type(TextType::Supporting)
                .color(TextColor::Secondary),
            ),
    )
}
