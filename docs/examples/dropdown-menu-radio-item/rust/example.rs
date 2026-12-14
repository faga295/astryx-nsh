use astryx_nsh::{
    DropdownMenuButtonProps, NodeContent, TextColor, TextType, dropdown_menu,
    dropdown_menu_radio_group, dropdown_menu_radio_item, text, v_stack,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let density = signal(Some(SharedString::from("comfortable")));

    view().p(px(24.0)).child(
        v_stack()
            .gap(3.0)
            .child(
                dropdown_menu()
                    .button(DropdownMenuButtonProps {
                        label: "Density".into(),
                        ..Default::default()
                    })
                    .menu_width(Some(DefiniteLength::from(px(260.0))))
                    .child(
                        dropdown_menu_radio_group()
                            .label("Row density")
                            .value(density)
                            .has_close_on_select(false)
                            .on_change(move |next: &SharedString| density.set(Some(next.clone())))
                            .child(
                                dropdown_menu_radio_item()
                                    .value("compact")
                                    .label(NodeContent::from("Compact"))
                                    .description(NodeContent::from("Tighter vertical spacing"))
                                    .end_content(NodeContent::from("32px")),
                            )
                            .child(
                                dropdown_menu_radio_item()
                                    .value("comfortable")
                                    .label(NodeContent::from("Comfortable"))
                                    .description(NodeContent::from("Balanced default row height"))
                                    .end_content(NodeContent::from("44px")),
                            )
                            .child(
                                dropdown_menu_radio_item()
                                    .value("spacious")
                                    .label(NodeContent::from("Spacious"))
                                    .description(NodeContent::from("Extra breathing room"))
                                    .end_content(NodeContent::from("56px")),
                            )
                            .child(
                                dropdown_menu_radio_item()
                                    .value("custom")
                                    .label(NodeContent::from("Custom"))
                                    .description(NodeContent::from("Managed by workspace policy"))
                                    .is_disabled(true),
                            ),
                    ),
            )
            .child(
                text(move || format!("Active density: {}", density.get().unwrap_or_default()))
                    .text_type(TextType::Supporting)
                    .color(TextColor::Secondary),
            ),
    )
}
