use astryx_nsh::{
    ButtonSize, ButtonVariant, CallbackProp, ChatComposerInput, ChatComposerInputHandle,
    ChatComposerToken, ChatComposerTokenBadge, ChatComposerTrigger, ChatComposerTriggerItem,
    ChatSearchSource, ChatTriggerSelection, NodeContent, SpacingStep, StackWrap, TextColor,
    TextType, button, chat_composer, chat_composer_input, h_stack, v_stack,
};
use nsh_core::prelude::*;

fn build_triggers() -> Vec<ChatComposerTrigger> {
    let people = vec![
        ChatComposerTriggerItem {
            id: "alex".into(),
            label: "Alex Chen".into(),
            element: None,
            action: None,
            auxiliary_data: None,
        },
        ChatComposerTriggerItem {
            id: "maya".into(),
            label: "Maya Patel".into(),
            element: None,
            action: None,
            auxiliary_data: None,
        },
        ChatComposerTriggerItem {
            id: "sam".into(),
            label: "Sam Taylor".into(),
            element: None,
            action: None,
            auxiliary_data: None,
        },
    ];
    let people_search = people.clone();

    let commands = vec![
        ChatComposerTriggerItem {
            id: "review".into(),
            label: "/review".into(),
            element: None,
            action: None,
            auxiliary_data: None,
        },
        ChatComposerTriggerItem {
            id: "summarize".into(),
            label: "/summarize".into(),
            element: None,
            action: None,
            auxiliary_data: None,
        },
    ];
    let commands_search = commands.clone();

    vec![
        ChatComposerTrigger {
            character: "@".into(),
            search_source: ChatSearchSource {
                search: CallbackProp::sync(move |query: SharedString| {
                    let needle = query.to_lowercase();
                    people_search
                        .iter()
                        .filter(|item| item.label.to_lowercase().contains(&needle))
                        .cloned()
                        .collect()
                }),
                bootstrap: CallbackProp::sync(move |()| people.clone()),
                cancel: None,
            },
            render_item: None,
            on_select: CallbackProp::sync(|item: ChatComposerTriggerItem| {
                ChatTriggerSelection::Token(ChatComposerToken::Badge(ChatComposerTokenBadge {
                    value: format!("@{}", item.id).into(),
                    label: NodeContent::from(item.label),
                    icon: None,
                    variant: Some("blue".into()),
                }))
            }),
            deserialize: None,
            empty_search_text: Some(NodeContent::from("No matching teammates")),
            loading_text: None,
            menu_label: Some("People".into()),
            has_multi_word_query: Some(true),
        },
        ChatComposerTrigger {
            character: "/".into(),
            search_source: ChatSearchSource {
                search: CallbackProp::sync(move |query: SharedString| {
                    let needle = query.to_lowercase();
                    commands_search
                        .iter()
                        .filter(|item| item.label.to_lowercase().contains(&needle))
                        .cloned()
                        .collect()
                }),
                bootstrap: CallbackProp::sync(move |()| commands.clone()),
                cancel: None,
            },
            render_item: None,
            on_select: CallbackProp::sync(|item: ChatComposerTriggerItem| {
                ChatTriggerSelection::Token(ChatComposerToken::Badge(ChatComposerTokenBadge {
                    value: item.label.clone(),
                    label: NodeContent::from(item.label),
                    icon: None,
                    variant: Some("purple".into()),
                }))
            }),
            deserialize: None,
            empty_search_text: Some(NodeContent::from("No matching commands")),
            loading_text: None,
            menu_label: Some("Commands".into()),
            has_multi_word_query: None,
        },
    ]
}

pub fn scene() -> impl IntoElement {
    let draft = signal(SharedString::default());
    let last_sent = signal(SharedString::default());
    let editor_ref = component_ref::<ChatComposerInput>();
    let triggers = build_triggers();

    view().p(px(24.)).child(
        v_stack()
            .gap(SpacingStep::from(3.))
            .width(DefiniteLength::from(px(480.)))
            .max_width(DefiniteLength::from(relative(1.)))
            .child(
                h_stack()
                    .gap(SpacingStep::from(2.))
                    .wrap(StackWrap::Wrap)
                    .child(
                        button("Insert @alex")
                            .variant(ButtonVariant::Secondary)
                            .size(ButtonSize::Sm)
                            .on_click(move || {
                                if let Some(api) = editor_ref.api::<ChatComposerInputHandle>() {
                                    api.insert_token(ChatComposerToken::Badge(
                                        ChatComposerTokenBadge {
                                            value: "@alex".into(),
                                            label: NodeContent::from("Alex Chen"),
                                            icon: None,
                                            variant: Some("blue".into()),
                                        },
                                    ));
                                    api.focus();
                                }
                            }),
                    )
                    .child(
                        button("Insert /review")
                            .variant(ButtonVariant::Secondary)
                            .size(ButtonSize::Sm)
                            .on_click(move || {
                                if let Some(api) = editor_ref.api::<ChatComposerInputHandle>() {
                                    api.insert_token(ChatComposerToken::Badge(
                                        ChatComposerTokenBadge {
                                            value: "/review".into(),
                                            label: NodeContent::from("/review"),
                                            icon: None,
                                            variant: Some("purple".into()),
                                        },
                                    ));
                                    api.focus();
                                }
                            }),
                    ),
            )
            .child(
                chat_composer()
                    .value(move || Some(draft.get()))
                    .on_change(move |next: &SharedString| draft.set(next.clone()))
                    .on_submit(move |value: &SharedString| last_sent.set(value.clone()))
                    .input(Some(NodeContent::new(move || {
                        chat_composer_input()
                            .component_ref(&editor_ref)
                            .value(move || Some(draft.get()))
                            .on_change(move |next: &SharedString| draft.set(next.clone()))
                            .label("Message input")
                            .placeholder("Type @ for people or / for commands\u{2026}")
                            .max_rows(Some(4_u32))
                            .has_history(Some(true))
                            .debounce_ms(Some(0_u32))
                            .triggers(triggers.clone())
                    }))),
            )
            .child(
                astryx_nsh::text(move || {
                    let value = draft.get();
                    if value.is_empty() {
                        "Type @ or / to open a trigger menu, or press Enter then Up to recall history."
                            .to_string()
                    } else {
                        format!("Serialized draft: {value}")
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
