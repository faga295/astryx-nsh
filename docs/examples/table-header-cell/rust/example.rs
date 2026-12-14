use astryx_nsh::{
    ButtonSize, ButtonVariant, CodeBlockLength, IconSize, NodeContent, StackDirection,
    TableDensity, TableDividers, button, card, icon, segmented_control, segmented_control_item,
    stack, table, table_body, table_cell, table_header, table_header_cell, table_row,
};
use nsh_core::prelude::*;

const ENDPOINTS: &[(&str, &str, u32)] = &[
    ("/v1/orders", "POST", 42),
    ("/v1/catalog", "GET", 18),
    ("/v1/sessions", "DELETE", 29),
];

pub fn scene() -> impl IntoElement {
    let density_key = signal(SharedString::new_static("balanced"));
    let sort_asc = signal(true);

    view().p(px(24.)).child(
        stack()
            .direction(StackDirection::Vertical)
            .gap(4.0)
            .child(
                segmented_control()
                    .label("Table density")
                    .value(density_key)
                    .on_change(move |next: &SharedString| density_key.set(next.clone()))
                    .child(segmented_control_item().value("compact").label("Compact"))
                    .child(segmented_control_item().value("balanced").label("Balanced"))
                    .child(segmented_control_item().value("spacious").label("Spacious")),
            )
            .child(
                card()
                    .width(Some(CodeBlockLength::Points(560.0)))
                    .max_width(Some(CodeBlockLength::Css("100%".into())))
                    .children(Some(NodeContent::new(move || {
                        table()
                            .label(Some(SharedString::from("API latency")))
                            .density(move || match density_key.get().as_ref() {
                                "compact" => TableDensity::Compact,
                                "spacious" => TableDensity::Spacious,
                                _ => TableDensity::Balanced,
                            })
                            .dividers(TableDividers::Grid)
                            .children(Some(NodeContent::List(vec![
                                NodeContent::new(move || {
                                    table_header().children(NodeContent::new(move || {
                                        table_row().is_header_row(true).children(NodeContent::List(
                                            vec![
                                                NodeContent::new(|| {
                                                    table_header_cell().children(Some(
                                                        NodeContent::from("Endpoint"),
                                                    ))
                                                }),
                                                NodeContent::new(|| {
                                                    table_header_cell().children(Some(
                                                        NodeContent::from("Method"),
                                                    ))
                                                }),
                                                NodeContent::new(move || {
                                                    table_header_cell().children(Some(
                                                        NodeContent::new(move || {
                                                            button(move || {
                                                                if sort_asc.get() {
                                                                    SharedString::new_static(
                                                                        "Latency (asc)",
                                                                    )
                                                                } else {
                                                                    SharedString::new_static(
                                                                        "Latency (desc)",
                                                                    )
                                                                }
                                                            })
                                                            .variant(ButtonVariant::Ghost)
                                                            .size(ButtonSize::Sm)
                                                            .icon(move || {
                                                                let name = if sort_asc.get() {
                                                                    "arrowUp"
                                                                } else {
                                                                    "arrowDown"
                                                                };
                                                                Some(NodeContent::new(move || {
                                                                    icon(name).size(IconSize::Xsm)
                                                                }))
                                                            })
                                                            .on_click(move || {
                                                                sort_asc.set(
                                                                    !sort_asc.get_untracked(),
                                                                )
                                                            })
                                                        }),
                                                    ))
                                                }),
                                            ],
                                        ))
                                    }))
                                }),
                                NodeContent::new(move || {
                                    table_body().children(move || {
                                        let mut rows = ENDPOINTS.to_vec();
                                        let asc = sort_asc.get();
                                        rows.sort_by(|a, b| {
                                            if asc { a.2.cmp(&b.2) } else { b.2.cmp(&a.2) }
                                        });
                                        NodeContent::List(
                                            rows.into_iter()
                                                .map(|(name, method, latency)| {
                                                    NodeContent::new(move || {
                                                        table_row().children(NodeContent::List(
                                                            vec![
                                                                NodeContent::new(move || {
                                                                    table_cell().children(Some(
                                                                        NodeContent::from(name),
                                                                    ))
                                                                }),
                                                                NodeContent::new(move || {
                                                                    table_cell().children(Some(
                                                                        NodeContent::from(method),
                                                                    ))
                                                                }),
                                                                NodeContent::new(move || {
                                                                    table_cell().children(Some(
                                                                        NodeContent::from(format!(
                                                                            "{latency} ms"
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
                            ])))
                    }))),
            ),
    )
}
