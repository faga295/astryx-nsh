use astryx_nsh::{
    BadgeVariant, CodeBlockLength, NodeContent, StackDirection, TableDividers, TableVerticalAlign,
    TextColor, TextType, TextWeight, badge, card, segmented_control, segmented_control_item, stack,
    table, table_body, table_cell, table_footer, table_header, table_header_cell, table_row, text,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let align_key = signal(SharedString::new_static("middle"));

    view().p(px(24.)).child(
        stack()
            .direction(StackDirection::Vertical)
            .gap(4.0)
            .child(
                segmented_control()
                    .label("Vertical alignment")
                    .value(align_key)
                    .on_change(move |next: &SharedString| align_key.set(next.clone()))
                    .child(segmented_control_item().value("top").label("Top"))
                    .child(segmented_control_item().value("middle").label("Middle"))
                    .child(segmented_control_item().value("bottom").label("Bottom")),
            )
            .child(
                card()
                    .width(Some(CodeBlockLength::Points(580.0)))
                    .max_width(Some(CodeBlockLength::Css("100%".into())))
                    .children(Some(NodeContent::new(move || {
                        table()
                            .label(Some(SharedString::from("Plan comparison")))
                            .dividers(TableDividers::Grid)
                            .vertical_align(move || match align_key.get().as_ref() {
                                "top" => TableVerticalAlign::Top,
                                "bottom" => TableVerticalAlign::Bottom,
                                _ => TableVerticalAlign::Middle,
                            })
                            .children(Some(NodeContent::List(vec![
                                NodeContent::new(|| {
                                    table_header().children(NodeContent::new(|| {
                                        table_row().is_header_row(true).children(NodeContent::List(
                                            vec![
                                                NodeContent::new(|| {
                                                    table_header_cell().children(Some(
                                                        NodeContent::from("Component"),
                                                    ))
                                                }),
                                                NodeContent::new(|| {
                                                    table_header_cell()
                                                        .children(Some(NodeContent::from("Notes")))
                                                }),
                                                NodeContent::new(|| {
                                                    table_header_cell()
                                                        .children(Some(NodeContent::from("Status")))
                                                }),
                                            ],
                                        ))
                                    }))
                                }),
                                NodeContent::new(|| {
                                    table_body().children(NodeContent::List(vec![
                                        NodeContent::new(|| {
                                            table_row().children(NodeContent::List(vec![
                                                NodeContent::new(|| {
                                                    table_cell().children(Some(NodeContent::new(
                                                        || {
                                                            stack()
                                                                .direction(StackDirection::Vertical)
                                                                .gap(0.5)
                                                                .child(
                                                                    text("Compute").weight(Some(
                                                                        TextWeight::Semibold,
                                                                    )),
                                                                )
                                                                .child(
                                                                    text("4 vCPU, 16 GB RAM")
                                                                        .text_type(
                                                                            TextType::Supporting,
                                                                        )
                                                                        .color(Some(
                                                                            TextColor::Secondary,
                                                                        )),
                                                                )
                                                        },
                                                    )))
                                                }),
                                                NodeContent::new(|| {
                                                    table_cell().children(Some(NodeContent::from(
                                                        "Autoscaling enabled across 3 availability zones",
                                                    )))
                                                }),
                                                NodeContent::new(|| {
                                                    table_cell().children(Some(NodeContent::new(
                                                        || {
                                                            badge()
                                                                .label("Ready")
                                                                .variant(BadgeVariant::Success)
                                                        },
                                                    )))
                                                }),
                                            ]))
                                        }),
                                        NodeContent::new(|| {
                                            table_row().children(NodeContent::List(vec![
                                                NodeContent::new(|| {
                                                    table_cell().children(Some(NodeContent::new(
                                                        || {
                                                            stack()
                                                                .direction(StackDirection::Vertical)
                                                                .gap(0.5)
                                                                .child(
                                                                    text("Storage").weight(Some(
                                                                        TextWeight::Semibold,
                                                                    )),
                                                                )
                                                                .child(
                                                                    text("500 GB NVMe")
                                                                        .text_type(
                                                                            TextType::Supporting,
                                                                        )
                                                                        .color(Some(
                                                                            TextColor::Secondary,
                                                                        )),
                                                                )
                                                        },
                                                    )))
                                                }),
                                                NodeContent::new(|| {
                                                    table_cell().children(Some(NodeContent::from(
                                                        "Nightly encrypted snapshots retained for 30 days",
                                                    )))
                                                }),
                                                NodeContent::new(|| {
                                                    table_cell().children(Some(NodeContent::new(
                                                        || {
                                                            badge()
                                                                .label("Provisioning")
                                                                .variant(BadgeVariant::Info)
                                                        },
                                                    )))
                                                }),
                                            ]))
                                        }),
                                    ]))
                                }),
                                NodeContent::new(|| {
                                    table_footer().children(NodeContent::new(|| {
                                        table_row().children(NodeContent::List(vec![
                                            NodeContent::new(|| {
                                                table_cell().col_span(2).children(Some(
                                                    NodeContent::new(|| {
                                                        text("All regions inherit organization compliance defaults (colSpan=2)")
                                                            .text_type(TextType::Supporting)
                                                            .color(Some(TextColor::Secondary))
                                                    }),
                                                ))
                                            }),
                                            NodeContent::new(|| {
                                                table_cell().children(Some(NodeContent::new(|| {
                                                    text("2 items")
                                                        .weight(Some(TextWeight::Semibold))
                                                })))
                                            }),
                                        ]))
                                    }))
                                }),
                            ])))
                    }))),
            ),
    )
}
