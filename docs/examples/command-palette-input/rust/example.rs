use astryx_nsh::{
    ButtonSize, ButtonVariant, NodeContent, SyncCallbackProp, TextColor, TextType, button, card,
    command_palette_empty, command_palette_input, command_palette_item, command_palette_list,
    divider, kbd, text, v_stack,
};
use nsh_core::prelude::*;

const COMMANDS: [(&str, &str); 4] = [
    ("new-project", "New project"),
    ("switch-branch", "Switch branch"),
    ("open-terminal", "Open terminal"),
    ("toggle-theme", "Toggle theme"),
];

pub fn scene() -> impl IntoElement {
    let query = signal(SharedString::default());
    let selected = signal(SharedString::default());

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
                                    .label(Some("Filter commands".into()))
                                    .placeholder(Some("Type to filter commands...".into()))
                                    .has_auto_focus(false)
                                    .end_content(Some(NodeContent::new(move || {
                                        dynamic(move || {
                                            if query.get().is_empty() {
                                                kbd().keys("mod+k").into_element()
                                            } else {
                                                button("Clear")
                                                    .variant(ButtonVariant::Ghost)
                                                    .size(ButtonSize::Sm)
                                                    .on_click(move || {
                                                        query.set(SharedString::default())
                                                    })
                                                    .into_element()
                                            }
                                        })
                                    }))),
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
                                        .children(NodeContent::new(|| {
                                            text("No matching commands")
                                                .text_type(TextType::Supporting)
                                                .color(TextColor::Secondary)
                                        }))
                                        .into_element()
                                } else {
                                    let items = matches
                                        .into_iter()
                                        .map(|(id, label)| {
                                            NodeContent::new(move || {
                                                command_palette_item()
                                                    .value(id)
                                                    .is_selected(move || Some(selected.get() == id))
                                                    .on_select(move |val: &SharedString| {
                                                        selected.set(val.clone())
                                                    })
                                                    .children(NodeContent::from(label))
                                            })
                                        })
                                        .collect();
                                    command_palette_list()
                                        .label(Some("Filtered commands".into()))
                                        .children(NodeContent::List(items))
                                        .into_element()
                                }
                            }))
                    }))),
            )
            .child(
                text(move || {
                    let chosen = selected.get();
                    if !chosen.is_empty() {
                        format!("Selected: {chosen}")
                    } else {
                        let q = query.get();
                        let q_lower = q.trim().to_lowercase();
                        let count = COMMANDS
                            .iter()
                            .filter(|(_, label)| {
                                q_lower.is_empty() || label.to_lowercase().contains(&q_lower)
                            })
                            .count();
                        format!("Query: \"{q}\" ({count} matches)")
                    }
                })
                .text_type(TextType::Supporting)
                .color(TextColor::Secondary),
            ),
    )
}
