use astryx_nsh::{
    CodeBlockLength, NodeContent, StackDirection, TextColor, TextType, TextWeight, heading,
    selectable_card, stack, text as astryx_text,
};
use nsh_core::prelude::*;

struct AddOn {
    id: &'static str,
    name: &'static str,
    price: &'static str,
    desc: &'static str,
}

const ADD_ONS: &[AddOn] = &[
    AddOn {
        id: "storage",
        name: "Extra storage",
        price: "+$5/mo",
        desc: "100 GB more space",
    },
    AddOn {
        id: "support",
        name: "Priority support",
        price: "+$15/mo",
        desc: "Replies within an hour",
    },
    AddOn {
        id: "backups",
        name: "Daily backups",
        price: "+$10/mo",
        desc: "Kept for 30 days",
    },
];

pub fn scene() -> impl IntoElement {
    let selected = signal(vec!["backups"]);
    let mut row = stack().direction(StackDirection::Horizontal).gap(3.0);

    for add_on in ADD_ONS {
        let id = add_on.id;
        row = row.child(
            selectable_card()
                .label(add_on.name)
                .is_selected(move || selected.with(|items| items.contains(&id)))
                .on_change(move |is_now: &bool| {
                    selected.update(|items| {
                        if *is_now {
                            if !items.contains(&id) {
                                items.push(id);
                            }
                        } else {
                            items.retain(|item| *item != id);
                        }
                    });
                })
                .width(Some(CodeBlockLength::Points(180.0)))
                .children(Some(NodeContent::element(
                    stack()
                        .direction(StackDirection::Vertical)
                        .gap(1.0)
                        .child(heading(4, add_on.name))
                        .child(
                            astryx_text(add_on.price)
                                .text_type(TextType::Large)
                                .weight(TextWeight::Bold),
                        )
                        .child(
                            astryx_text(add_on.desc)
                                .text_type(TextType::Supporting)
                                .color(TextColor::Secondary),
                        ),
                ))),
        );
    }

    view().p(px(24.0)).child(row)
}
