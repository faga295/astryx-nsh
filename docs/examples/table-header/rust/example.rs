use astryx_nsh::{
    CodeBlockLength, NodeContent, StackDirection, TableDividers, card, segmented_control,
    segmented_control_item, stack, table, table_body, table_cell, table_header, table_header_cell,
    table_row,
};
use nsh_core::prelude::*;

const SERVICES: &[(&str, &str, &str)] = &[
    ("auth-gateway", "us-west-2", "99.98%"),
    ("billing-worker", "us-east-1", "99.95%"),
    ("search-index", "eu-central-1", "99.99%"),
];

pub fn scene() -> impl IntoElement {
    let divider_key = signal(SharedString::new_static("rows"));

    view().p(px(24.)).child(
        stack()
            .direction(StackDirection::Vertical)
            .gap(4.0)
            .child(
                segmented_control()
                    .label("Table dividers")
                    .value(divider_key)
                    .on_change(move |next: &SharedString| divider_key.set(next.clone()))
                    .child(segmented_control_item().value("rows").label("Rows"))
                    .child(segmented_control_item().value("grid").label("Grid"))
                    .child(segmented_control_item().value("none").label("None")),
            )
            .child(
                card()
                    .width(Some(CodeBlockLength::Points(560.0)))
                    .max_width(Some(CodeBlockLength::Css("100%".into())))
                    .children(Some(NodeContent::new(move || {
                        table()
                            .label(Some(SharedString::from("Service status")))
                            .dividers(move || match divider_key.get().as_ref() {
                                "grid" => TableDividers::Grid,
                                "none" => TableDividers::None,
                                _ => TableDividers::Rows,
                            })
                            .has_hover(true)
                            .children(Some(NodeContent::List(vec![
                                NodeContent::new(|| {
                                    table_header().children(NodeContent::new(|| {
                                        table_row().is_header_row(true).children(NodeContent::List(
                                            vec![
                                                NodeContent::new(|| {
                                                    table_header_cell().children(Some(
                                                        NodeContent::from("Service"),
                                                    ))
                                                }),
                                                NodeContent::new(|| {
                                                    table_header_cell().children(Some(
                                                        NodeContent::from("Region"),
                                                    ))
                                                }),
                                                NodeContent::new(|| {
                                                    table_header_cell().children(Some(
                                                        NodeContent::from("Uptime"),
                                                    ))
                                                }),
                                            ],
                                        ))
                                    }))
                                }),
                                NodeContent::new(|| {
                                    table_body().children(NodeContent::List(
                                        SERVICES
                                            .iter()
                                            .map(|(name, region, uptime)| {
                                                let (name, region, uptime) =
                                                    (*name, *region, *uptime);
                                                NodeContent::new(move || {
                                                    table_row().children(NodeContent::List(vec![
                                                        NodeContent::new(move || {
                                                            table_cell().children(Some(
                                                                NodeContent::from(name),
                                                            ))
                                                        }),
                                                        NodeContent::new(move || {
                                                            table_cell().children(Some(
                                                                NodeContent::from(region),
                                                            ))
                                                        }),
                                                        NodeContent::new(move || {
                                                            table_cell().children(Some(
                                                                NodeContent::from(uptime),
                                                            ))
                                                        }),
                                                    ]))
                                                })
                                            })
                                            .collect(),
                                    ))
                                }),
                            ])))
                    }))),
            ),
    )
}
