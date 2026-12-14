use astryx_nsh::{
    DropdownMenuButtonProps, DropdownMenuItemVariant, NodeContent, TextColor, TextType,
    dropdown_menu, dropdown_menu_divider, dropdown_menu_item, kbd, text, v_stack,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let last_action = signal(SharedString::from("Open Actions to trigger an item"));
    let pins = signal(0_u32);

    view().p(px(24.0)).child(
        v_stack()
            .gap(3.0)
            .child(
                dropdown_menu()
                    .button(DropdownMenuButtonProps {
                        label: "Actions".into(),
                        ..Default::default()
                    })
                    .menu_width(Some(DefiniteLength::from(px(240.0))))
                    .child(
                        dropdown_menu_item()
                            .label(NodeContent::from("Edit"))
                            .description(NodeContent::from("Open the inline editor"))
                            .icon(NodeContent::from("edit"))
                            .end_content(NodeContent::new(|| kbd().keys("mod+e")))
                            .on_click(move || last_action.set("Triggered: Edit".into())),
                    )
                    .child(
                        dropdown_menu_item()
                            .label(NodeContent::from("Pin to top"))
                            .description(NodeContent::from("Keeps menu open on click"))
                            .icon(NodeContent::from("bookmark"))
                            .has_close_on_select(Some(false))
                            .on_click(move || {
                                let count = pins.get_untracked() + 1;
                                pins.set(count);
                                last_action.set(format!("Pinned ({count}x)").into());
                            }),
                    )
                    .child(
                        dropdown_menu_item()
                            .label(NodeContent::from("Archive"))
                            .icon(NodeContent::from("archive"))
                            .is_disabled(Some(true))
                            .on_click(move || last_action.set("Triggered: Archive".into())),
                    )
                    .child(dropdown_menu_divider())
                    .child(
                        dropdown_menu_item()
                            .label(NodeContent::from("Delete"))
                            .icon(NodeContent::from("delete"))
                            .variant(DropdownMenuItemVariant::Destructive)
                            .on_click(move || last_action.set("Triggered: Delete".into())),
                    ),
            )
            .child(
                text(move || last_action.get())
                    .text_type(TextType::Supporting)
                    .color(TextColor::Secondary),
            ),
    )
}
