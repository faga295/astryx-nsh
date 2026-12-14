use astryx_nsh::{
    ButtonClickHandler, ButtonSize, ButtonVariant, IconColor, IconSize, NodeContent, SpacingStep,
    StackWrap, TextColor, TextType, button, chat_composer, chat_composer_drawer, h_stack, icon,
    token, v_stack,
};
use nsh_core::prelude::*;

fn initial_files() -> Vec<SharedString> {
    vec![
        SharedString::new_static("design-spec.pdf"),
        SharedString::new_static("api-schema.json"),
        SharedString::new_static("screenshot.png"),
    ]
}

pub fn scene() -> impl IntoElement {
    let files = signal(initial_files());
    let collapsed = signal(false);
    let last_sent = signal(SharedString::default());

    view().p(px(24.)).child(
        v_stack()
            .gap(SpacingStep::from(3.))
            .width(DefiniteLength::from(px(480.)))
            .max_width(DefiniteLength::from(relative(1.)))
            .child(
                chat_composer()
                    .placeholder("Ask about these attachments\u{2026}")
                    .on_submit(move |value: &SharedString| last_sent.set(value.clone()))
                    .drawer(Some(NodeContent::new(move || {
                        chat_composer_drawer()
                            .count(move || {
                                let len = files.get().len();
                                (len > 0).then_some(len as u32)
                            })
                            .label("Attachments")
                            .is_collapsed(move || Some(collapsed.get()))
                            .on_collapsed_change(move |next: &bool| collapsed.set(*next))
                            .child(
                                h_stack()
                                    .gap(SpacingStep::from(1.))
                                    .wrap(StackWrap::Wrap)
                                    .children(move || {
                                        let current = files.get();
                                        if current.is_empty() {
                                            NodeContent::element(
                                                button("Restore attachments")
                                                    .variant(ButtonVariant::Ghost)
                                                    .size(ButtonSize::Sm)
                                                    .on_click(move || {
                                                        files.set(initial_files());
                                                        collapsed.set(false);
                                                    }),
                                            )
                                        } else {
                                            NodeContent::List(
                                                current
                                                    .into_iter()
                                                    .map(|name| {
                                                        let removed = name.clone();
                                                        NodeContent::element(
                                                            token()
                                                                .label(name)
                                                                .icon(Some(NodeContent::new(|| {
                                                                    icon("document")
                                                                        .size(IconSize::Sm)
                                                                        .color(IconColor::Inherit)
                                                                })))
                                                                .remove_handler(Some(
                                                                    ButtonClickHandler::new(
                                                                        move |_| {
                                                                            files.update(|items| {
                                                                                items.retain(|item| {
                                                                                    item != &removed
                                                                                });
                                                                            });
                                                                        },
                                                                    ),
                                                                )),
                                                        )
                                                    })
                                                    .collect(),
                                            )
                                        }
                                    }),
                            )
                    })))
                    .footer_actions(Some(NodeContent::new(move || {
                        button(move || {
                            if collapsed.get() {
                                SharedString::new_static("Expand drawer")
                            } else {
                                SharedString::new_static("Collapse drawer")
                            }
                        })
                        .variant(ButtonVariant::Ghost)
                        .size(ButtonSize::Sm)
                        .is_disabled(move || files.get().is_empty())
                        .on_click(move || collapsed.update(|value| *value = !*value))
                    }))),
            )
            .child(
                astryx_nsh::text(move || {
                    let count = files.get().len();
                    if count == 0 {
                        "No attachments remaining".to_string()
                    } else {
                        let state = if collapsed.get() {
                            "Collapsed"
                        } else {
                            "Expanded"
                        };
                        format!("{count} attachments · {state}")
                    }
                })
                .text_type(TextType::Supporting)
                .color(Some(TextColor::Secondary)),
            )
            .child(when(
                move || !last_sent.get().is_empty(),
                move || {
                    astryx_nsh::text(move || format!("Sent: {}", last_sent.get()))
                        .text_type(TextType::Supporting)
                        .color(Some(TextColor::Secondary))
                },
            )),
    )
}
