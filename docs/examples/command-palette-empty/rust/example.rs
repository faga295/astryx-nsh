use astryx_nsh::{
    ButtonSize, ButtonVariant, NodeContent, StackCrossAlignment, SyncCallbackProp, TextColor,
    TextType, button, card, command_palette_empty, command_palette_input, command_palette_item,
    command_palette_list, divider, text, v_stack,
};
use nsh_core::prelude::*;

const COMMANDS: [(&str, &str); 3] = [
    ("deploy", "Deploy preview"),
    ("logs", "View deployment logs"),
    ("rollback", "Rollback release"),
];

pub fn scene() -> impl IntoElement {
    let query = signal(SharedString::from("deploy-v9"));
    let chosen = signal(SharedString::default());

    view().p(px(24.0)).child(
        v_stack()
            .gap(3.0)
            .max_width(Some(DefiniteLength::from(px(480.0))))
            .child(
                card()
                    .padding(2.0)
                    .children(Some(NodeContent::new(move || {
                        view()
                            .child(
                                command_palette_input()
                                    .value(move || Some(query.get()))
                                    .on_value_change(Some(SyncCallbackProp::new(
                                        move |next: SharedString| query.set(next),
                                    )))
                                    .label(Some("Search commands".into()))
                                    .placeholder(Some("Search commands...".into()))
                                    .has_auto_focus(false),
                            )
                            .child(divider())
                            .child(dynamic(move || {
                                let q = query.get().trim().to_lowercase();
                                let matches: Vec<_> = COMMANDS
                                    .iter()
                                    .copied()
                                    .filter(|(_, label)| {
                                        q.is_empty() || label.to_lowercase().contains(&q)
                                    })
                                    .collect();
                                if matches.is_empty() {
                                    command_palette_empty()
                                        .children(NodeContent::new(move || {
                                            v_stack()
                                                .gap(2.0)
                                                .align(Some(StackCrossAlignment::Center))
                                                .child(
                                                    text(move || {
                                                        format!(
                                                            "No commands match \"{}\"",
                                                            query.get()
                                                        )
                                                    })
                                                    .text_type(TextType::Supporting)
                                                    .color(TextColor::Secondary),
                                                )
                                                .child(
                                                    button("Clear search")
                                                        .variant(ButtonVariant::Secondary)
                                                        .size(ButtonSize::Sm)
                                                        .on_click(move || {
                                                            query.set(SharedString::default())
                                                        }),
                                                )
                                        }))
                                        .into_element()
                                } else {
                                    let items = matches
                                        .into_iter()
                                        .map(|(id, label)| {
                                            NodeContent::new(move || {
                                                command_palette_item()
                                                    .value(id)
                                                    .is_selected(move || Some(chosen.get() == id))
                                                    .on_select(move |val: &SharedString| {
                                                        chosen.set(val.clone())
                                                    })
                                                    .children(NodeContent::from(label))
                                            })
                                        })
                                        .collect();
                                    command_palette_list()
                                        .label(Some("Matching commands".into()))
                                        .children(NodeContent::List(items))
                                        .into_element()
                                }
                            }))
                    }))),
            )
            .child(when(
                move || !chosen.get().is_empty(),
                move || {
                    text(move || format!("Selected: {}", chosen.get()))
                        .text_type(TextType::Supporting)
                        .color(TextColor::Secondary)
                },
            )),
    )
}
