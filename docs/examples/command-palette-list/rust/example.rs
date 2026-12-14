use astryx_nsh::{
    NodeContent, TextColor, TextType, card, command_palette_item, command_palette_list, text,
    v_stack,
};
use nsh_core::prelude::*;

const ACTIONS: [(&str, &str); 5] = [
    ("dashboard", "Open Dashboard"),
    ("analytics", "View Analytics"),
    ("team", "Manage Team"),
    ("billing", "Billing & Invoices"),
    ("docs", "Read Documentation"),
];

pub fn scene() -> impl IntoElement {
    let active = signal(SharedString::from("dashboard"));

    let items: Vec<NodeContent> = ACTIONS
        .into_iter()
        .map(|(id, label)| {
            NodeContent::new(move || {
                command_palette_item()
                    .value(id)
                    .is_selected(move || Some(active.get() == id))
                    .on_select(move |val: &SharedString| active.set(val.clone()))
                    .children(NodeContent::from(label))
            })
        })
        .collect();

    view().p(px(24.0)).child(
        v_stack()
            .gap(3.0)
            .max_width(Some(DefiniteLength::from(px(480.0))))
            .child(
                card()
                    .padding(2.0)
                    .children(Some(NodeContent::new(move || {
                        command_palette_list()
                            .label(Some("Quick navigation".into()))
                            .children(NodeContent::List(items.clone()))
                    }))),
            )
            .child(
                text(move || format!("Active selection: {}", active.get()))
                    .text_type(TextType::Supporting)
                    .color(TextColor::Secondary),
            ),
    )
}
