use astryx_nsh::{
    CollapsibleGroupType, CollapsibleValue, TextColor, TextType, text, toggle_button,
    toggle_button_group, v_stack,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let view_mode = signal(Some(CollapsibleValue::Single("grid".into())));
    let filters = signal(Some(CollapsibleValue::Multiple(vec!["active".into()])));

    view().p(px(24.)).child(
        v_stack()
            .gap(4.0)
            .child(
                v_stack()
                    .gap(1.0)
                    .child(
                        text("Single select")
                            .text_type(TextType::Label)
                            .color(Some(TextColor::Secondary)),
                    )
                    .child(
                        toggle_button_group()
                            .label("View mode")
                            .value(view_mode)
                            .on_change(move |next: &Option<CollapsibleValue>| {
                                view_mode.set(next.clone())
                            })
                            .child(toggle_button().label("List").value(Some("list".into())))
                            .child(toggle_button().label("Grid").value(Some("grid".into())))
                            .child(toggle_button().label("Board").value(Some("board".into()))),
                    ),
            )
            .child(
                v_stack()
                    .gap(1.0)
                    .child(
                        text("Multi select")
                            .text_type(TextType::Label)
                            .color(Some(TextColor::Secondary)),
                    )
                    .child(
                        toggle_button_group()
                            .group_type(CollapsibleGroupType::Multiple)
                            .label("Status filters")
                            .value(filters)
                            .on_change(move |next: &Option<CollapsibleValue>| {
                                filters.set(next.clone())
                            })
                            .child(toggle_button().label("Active").value(Some("active".into())))
                            .child(
                                toggle_button()
                                    .label("Pending")
                                    .value(Some("pending".into())),
                            )
                            .child(toggle_button().label("Closed").value(Some("closed".into()))),
                    ),
            ),
    )
}
