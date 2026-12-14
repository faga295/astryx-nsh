use astryx_nsh::{
    ButtonSize, ButtonVariant, NodeContent, StackCrossAlignment, TextColor, TextType, button, card,
    command_palette_footer, command_palette_item, command_palette_list, divider, h_stack, kbd,
    text, v_stack,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let show_custom = signal(false);
    let last_action = signal(SharedString::from("Ready"));

    view().p(px(24.0)).child(
        v_stack()
            .gap(4.0)
            .max_width(Some(DefiniteLength::from(px(480.0))))
            .child(
                card()
                    .padding(2.0)
                    .children(Some(NodeContent::new(move || {
                        view()
                            .child(
                                command_palette_list()
                                    .label(Some("Quick actions".into()))
                                    .children(NodeContent::List(vec![
                                        NodeContent::new(move || {
                                            command_palette_item()
                                                .value("new-doc")
                                                .on_select(move |_: &SharedString| {
                                                    last_action.set("Created new document".into())
                                                })
                                                .children(NodeContent::from("New document"))
                                        }),
                                        NodeContent::new(move || {
                                            command_palette_item()
                                                .value("open-settings")
                                                .on_select(move |_: &SharedString| {
                                                    last_action.set("Opened settings".into())
                                                })
                                                .children(NodeContent::from("Open settings"))
                                        }),
                                    ])),
                            )
                            .child(divider())
                            .child(dynamic(move || {
                                if show_custom.get() {
                                    command_palette_footer()
                                        .children(Some(NodeContent::new(move || {
                                            h_stack()
                                                .gap(2.0)
                                                .v_align(Some(StackCrossAlignment::Center))
                                                .child(kbd().keys("mod+k"))
                                                .child(
                                                    text(move || last_action.get())
                                                        .text_type(TextType::Supporting)
                                                        .color(TextColor::Secondary),
                                                )
                                                .child(
                                                    button("Reset")
                                                        .variant(ButtonVariant::Ghost)
                                                        .size(ButtonSize::Sm)
                                                        .on_click(move || {
                                                            last_action.set("Ready".into())
                                                        }),
                                                )
                                        })))
                                        .into_element()
                                } else {
                                    command_palette_footer().into_element()
                                }
                            }))
                    }))),
            )
            .child(
                h_stack()
                    .gap(2.0)
                    .v_align(Some(StackCrossAlignment::Center))
                    .child(
                        button(move || {
                            if show_custom.get() {
                                "Show default hints"
                            } else {
                                "Show custom footer"
                            }
                        })
                        .variant(ButtonVariant::Secondary)
                        .size(ButtonSize::Sm)
                        .on_click(move || show_custom.update(|v| *v = !*v)),
                    )
                    .child(
                        text(move || last_action.get())
                            .text_type(TextType::Supporting)
                            .color(TextColor::Secondary),
                    ),
            ),
    )
}
