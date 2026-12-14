use astryx_nsh::{
    ButtonSize, ButtonVariant, CodeBlockLength, CollapsibleGroupType, CollapsibleValue,
    NodeContent, StackCrossAlignment, StackMainAlignment, TextColor, TextType, TextWeight, button,
    button_group, card, collapsible, collapsible_group, h_stack, text as astryx_text, v_stack,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let mode = signal(SharedString::new_static("single"));
    let open_items = signal(vec![SharedString::new_static("account")]);

    view().p(px(24.0)).child(
        v_stack()
            .gap(4.0)
            .child(
                h_stack()
                    .gap(3.0)
                    .v_align(Some(StackCrossAlignment::Center))
                    .h_align(Some(StackMainAlignment::Between))
                    .child(
                        button_group()
                            .label("Selection mode")
                            .child(
                                button("Single")
                                    .size(ButtonSize::Sm)
                                    .variant(move || {
                                        if mode.get().as_ref() == "single" {
                                            ButtonVariant::Primary
                                        } else {
                                            ButtonVariant::Secondary
                                        }
                                    })
                                    .on_click(move || {
                                        mode.set("single".into());
                                        let current = open_items.get_untracked();
                                        open_items.set(current.into_iter().take(1).collect());
                                    }),
                            )
                            .child(
                                button("Multiple")
                                    .size(ButtonSize::Sm)
                                    .variant(move || {
                                        if mode.get().as_ref() == "multiple" {
                                            ButtonVariant::Primary
                                        } else {
                                            ButtonVariant::Secondary
                                        }
                                    })
                                    .on_click(move || mode.set("multiple".into())),
                            ),
                    )
                    .child(
                        astryx_text(move || format!("{} open", open_items.get().len()))
                            .text_type(TextType::Supporting)
                            .color(TextColor::Secondary),
                    ),
            )
            .child(
                card()
                    .width(Some(CodeBlockLength::Points(420.0)))
                    .max_width(Some(CodeBlockLength::Css("100%".into())))
                    .children(Some(NodeContent::new(move || {
                        collapsible_group()
                            .group_type(move || {
                                if mode.get().as_ref() == "multiple" {
                                    CollapsibleGroupType::Multiple
                                } else {
                                    CollapsibleGroupType::Single
                                }
                            })
                            .has_dividers(true)
                            .value(move || {
                                let items = open_items.get();
                                if mode.get().as_ref() == "multiple" {
                                    Some(CollapsibleValue::Multiple(items))
                                } else {
                                    Some(CollapsibleValue::Single(
                                        items.into_iter().next().unwrap_or_default(),
                                    ))
                                }
                            })
                            .on_change(move |next: &CollapsibleValue| match next {
                                CollapsibleValue::Single(s) if s.is_empty() => {
                                    open_items.set(vec![])
                                }
                                CollapsibleValue::Single(s) => open_items.set(vec![s.clone()]),
                                CollapsibleValue::Multiple(v) => open_items.set(v.clone()),
                            })
                            .children(NodeContent::List(vec![
                                NodeContent::new(|| {
                                    collapsible()
                                        .value("account")
                                        .trigger(NodeContent::new(|| {
                                            astryx_text("Account")
                                                .text_type(TextType::Body)
                                                .weight(Some(TextWeight::Semibold))
                                        }))
                                        .children(Some(NodeContent::new(|| {
                                            astryx_text(
                                                "Update your profile name, email address, and default workspace locale.",
                                            )
                                            .text_type(TextType::Body)
                                            .color(TextColor::Secondary)
                                        })))
                                }),
                                NodeContent::new(|| {
                                    collapsible()
                                        .value("billing")
                                        .trigger(NodeContent::new(|| {
                                            astryx_text("Billing")
                                                .text_type(TextType::Body)
                                                .weight(Some(TextWeight::Semibold))
                                        }))
                                        .children(Some(NodeContent::new(|| {
                                            astryx_text(
                                                "Manage payment methods, download monthly invoices, and review seat usage.",
                                            )
                                            .text_type(TextType::Body)
                                            .color(TextColor::Secondary)
                                        })))
                                }),
                                NodeContent::new(|| {
                                    collapsible()
                                        .value("security")
                                        .trigger(NodeContent::new(|| {
                                            astryx_text("Security")
                                                .text_type(TextType::Body)
                                                .weight(Some(TextWeight::Semibold))
                                        }))
                                        .children(Some(NodeContent::new(|| {
                                            astryx_text(
                                                "Configure two-factor authentication, hardware keys, and active sign-in sessions.",
                                            )
                                            .text_type(TextType::Body)
                                            .color(TextColor::Secondary)
                                        })))
                                }),
                            ]))
                    }))),
            ),
    )
}
