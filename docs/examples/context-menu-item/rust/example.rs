use astryx_nsh::{
    DropdownMenuItemVariant, DropdownMenuPresentation, NodeContent, TextColor, TextType, card,
    center, context_menu, context_menu_divider, context_menu_item, kbd, text, v_stack,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let last_action = signal(SharedString::from(
        "Right-click the card to choose an action",
    ));

    view().p(px(24.0)).child(
        v_stack()
            .gap(3.0)
            .max_width(Some(DefiniteLength::from(px(420.0))))
            .child(
                context_menu()
                    .presentation(DropdownMenuPresentation::Adaptive)
                    .menu_width(Some(DefiniteLength::from(px(220.0))))
                    .menu_content(Some(NodeContent::List(vec![
                        NodeContent::new(move || {
                            context_menu_item()
                                .label(NodeContent::from("Edit"))
                                .description(NodeContent::from("Modify item details"))
                                .icon(NodeContent::from("edit"))
                                .end_content(NodeContent::new(|| kbd().keys("mod+e")))
                                .on_click(move || last_action.set("Last action: Edit".into()))
                        }),
                        NodeContent::new(move || {
                            context_menu_item()
                                .label(NodeContent::from("Duplicate"))
                                .icon(NodeContent::from("copy"))
                                .end_content(NodeContent::new(|| kbd().keys("mod+d")))
                                .on_click(move || last_action.set("Last action: Duplicate".into()))
                        }),
                        NodeContent::new(move || {
                            context_menu_item()
                                .label(NodeContent::from("Archive"))
                                .icon(NodeContent::from("archive"))
                                .is_disabled(Some(true))
                                .on_click(move || last_action.set("Last action: Archive".into()))
                        }),
                        NodeContent::new(context_menu_divider),
                        NodeContent::new(move || {
                            context_menu_item()
                                .label(NodeContent::from("Delete"))
                                .icon(NodeContent::from("delete"))
                                .variant(DropdownMenuItemVariant::Destructive)
                                .on_click(move || last_action.set("Last action: Delete".into()))
                        }),
                    ])))
                    .children(NodeContent::element(
                        card().padding(10.0).children(Some(NodeContent::element(
                            center().children(NodeContent::element(
                                text("Long-press or right-click this area")
                                    .color(TextColor::Secondary),
                            )),
                        ))),
                    )),
            )
            .child(
                text(move || last_action.get())
                    .text_type(TextType::Supporting)
                    .color(TextColor::Secondary),
            ),
    )
}
