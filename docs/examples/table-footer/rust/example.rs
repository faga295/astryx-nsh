use astryx_nsh::{
    ButtonSize, ButtonVariant, CodeBlockLength, NodeContent, StackDirection, TableDividers,
    TextWeight, button, card, stack, table, table_body, table_cell, table_footer, table_header,
    table_header_cell, table_row, text,
};
use nsh_core::prelude::*;

const BASE_ITEMS: &[(&str, u32, u32)] = &[("Core workspace", 12, 240), ("CI build minutes", 4, 80)];
const EXTRA_ITEM: (&str, u32, u32) = ("Audit log retention", 1, 60);

pub fn scene() -> impl IntoElement {
    let include_addon = signal(false);

    view().p(px(24.)).child(
        stack()
            .direction(StackDirection::Vertical)
            .gap(4.0)
            .child(
                stack()
                    .direction(StackDirection::Horizontal)
                    .gap(2.0)
                    .child(
                        button("Add add-on")
                            .size(ButtonSize::Sm)
                            .variant(ButtonVariant::Primary)
                            .is_disabled(include_addon)
                            .on_click(move || include_addon.set(true)),
                    )
                    .child(
                        button("Reset")
                            .size(ButtonSize::Sm)
                            .variant(ButtonVariant::Secondary)
                            .is_disabled(move || !include_addon.get())
                            .on_click(move || include_addon.set(false)),
                    ),
            )
            .child(
                card()
                    .width(Some(CodeBlockLength::Points(560.0)))
                    .max_width(Some(CodeBlockLength::Css("100%".into())))
                    .children(Some(NodeContent::new(move || {
                        table()
                            .label(Some(SharedString::from("Monthly invoice")))
                            .dividers(TableDividers::Rows)
                            .children(Some(NodeContent::List(vec![
                                NodeContent::new(|| {
                                    table_header().children(NodeContent::new(|| {
                                        table_row().is_header_row(true).children(NodeContent::List(
                                            vec![
                                                NodeContent::new(|| {
                                                    table_header_cell()
                                                        .children(Some(NodeContent::from("Item")))
                                                }),
                                                NodeContent::new(|| {
                                                    table_header_cell()
                                                        .children(Some(NodeContent::from("Units")))
                                                }),
                                                NodeContent::new(|| {
                                                    table_header_cell().children(Some(
                                                        NodeContent::from("Monthly"),
                                                    ))
                                                }),
                                            ],
                                        ))
                                    }))
                                }),
                                NodeContent::new(move || {
                                    table_body().children(move || {
                                        let mut rows = BASE_ITEMS.to_vec();
                                        if include_addon.get() {
                                            rows.push(EXTRA_ITEM);
                                        }
                                        NodeContent::List(
                                            rows.into_iter()
                                                .map(|(item, units, amount)| {
                                                    NodeContent::new(move || {
                                                        table_row().children(NodeContent::List(
                                                            vec![
                                                                NodeContent::new(move || {
                                                                    table_cell().children(Some(
                                                                        NodeContent::from(item),
                                                                    ))
                                                                }),
                                                                NodeContent::new(move || {
                                                                    table_cell().children(Some(
                                                                        NodeContent::from(
                                                                            units.to_string(),
                                                                        ),
                                                                    ))
                                                                }),
                                                                NodeContent::new(move || {
                                                                    table_cell().children(Some(
                                                                        NodeContent::from(format!(
                                                                            "${amount}"
                                                                        )),
                                                                    ))
                                                                }),
                                                            ],
                                                        ))
                                                    })
                                                })
                                                .collect(),
                                        )
                                    })
                                }),
                                NodeContent::new(move || {
                                    table_footer().children(move || {
                                        let addon = include_addon.get();
                                        let count = BASE_ITEMS.len() + usize::from(addon);
                                        let total_units: u32 = BASE_ITEMS
                                            .iter()
                                            .map(|(_, u, _)| *u)
                                            .sum::<u32>()
                                            + if addon { EXTRA_ITEM.1 } else { 0 };
                                        let total_amount: u32 = BASE_ITEMS
                                            .iter()
                                            .map(|(_, _, a)| *a)
                                            .sum::<u32>()
                                            + if addon { EXTRA_ITEM.2 } else { 0 };
                                        NodeContent::new(move || {
                                            table_row().is_header_row(true).children(
                                                NodeContent::List(vec![
                                                    NodeContent::new(move || {
                                                        table_cell().children(Some(
                                                            NodeContent::from(format!(
                                                                "Total ({count} items)"
                                                            )),
                                                        ))
                                                    }),
                                                    NodeContent::new(move || {
                                                        table_cell().children(Some(
                                                            NodeContent::from(
                                                                total_units.to_string(),
                                                            ),
                                                        ))
                                                    }),
                                                    NodeContent::new(move || {
                                                        table_cell().children(Some(
                                                            NodeContent::new(move || {
                                                                text(format!("${total_amount}"))
                                                                    .weight(Some(
                                                                        TextWeight::Semibold,
                                                                    ))
                                                            }),
                                                        ))
                                                    }),
                                                ]),
                                            )
                                        })
                                    })
                                }),
                            ])))
                    }))),
            ),
    )
}
