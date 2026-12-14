use astryx_nsh::{
    BadgeVariant, CodeBlockLength, NodeContent, StackDirection, badge, card, segmented_control,
    segmented_control_item, stack, table, table_body, table_cell, table_header, table_header_cell,
    table_row,
};
use nsh_core::prelude::*;

const JOBS: &[(&str, &str, &str)] = &[
    ("Daily billing sync", "02:00 UTC", "active"),
    ("Search index rebuild", "04:30 UTC", "active"),
    ("Archive old exports", "Sun 01:00 UTC", "paused"),
];

pub fn scene() -> impl IntoElement {
    let filter = signal(SharedString::new_static("all"));

    view().p(px(24.)).child(
        stack()
            .direction(StackDirection::Vertical)
            .gap(4.0)
            .child(
                segmented_control()
                    .label("Filter jobs")
                    .value(filter)
                    .on_change(move |next: &SharedString| filter.set(next.clone()))
                    .child(segmented_control_item().value("all").label("All"))
                    .child(segmented_control_item().value("active").label("Active"))
                    .child(segmented_control_item().value("paused").label("Paused")),
            )
            .child(
                card()
                    .width(Some(CodeBlockLength::Points(560.0)))
                    .max_width(Some(CodeBlockLength::Css("100%".into())))
                    .children(Some(NodeContent::new(move || {
                        table()
                            .label(Some(SharedString::from("Scheduled jobs")))
                            .has_hover(true)
                            .children(Some(NodeContent::List(vec![
                                NodeContent::new(|| {
                                    table_header().children(NodeContent::new(|| {
                                        table_row().is_header_row(true).children(NodeContent::List(
                                            vec![
                                                NodeContent::new(|| {
                                                    table_header_cell()
                                                        .children(Some(NodeContent::from("Job")))
                                                }),
                                                NodeContent::new(|| {
                                                    table_header_cell().children(Some(
                                                        NodeContent::from("Schedule"),
                                                    ))
                                                }),
                                                NodeContent::new(|| {
                                                    table_header_cell()
                                                        .children(Some(NodeContent::from("Status")))
                                                }),
                                            ],
                                        ))
                                    }))
                                }),
                                NodeContent::new(move || {
                                    table_body().children(move || {
                                        let current = filter.get();
                                        let rows = JOBS
                                            .iter()
                                            .filter(|(_, _, status)| {
                                                current.as_ref() == "all"
                                                    || current.as_ref() == *status
                                            })
                                            .map(|(name, schedule, status)| {
                                                let (name, schedule, active) =
                                                    (*name, *schedule, *status == "active");
                                                NodeContent::new(move || {
                                                    table_row().children(NodeContent::List(vec![
                                                        NodeContent::new(move || {
                                                            table_cell().children(Some(
                                                                NodeContent::from(name),
                                                            ))
                                                        }),
                                                        NodeContent::new(move || {
                                                            table_cell().children(Some(
                                                                NodeContent::from(schedule),
                                                            ))
                                                        }),
                                                        NodeContent::new(move || {
                                                            table_cell().children(Some(
                                                                NodeContent::new(move || {
                                                                    if active {
                                                                        badge()
                                                                            .label("Active")
                                                                            .variant(
                                                                                BadgeVariant::Success,
                                                                            )
                                                                    } else {
                                                                        badge()
                                                                            .label("Paused")
                                                                            .variant(
                                                                                BadgeVariant::Neutral,
                                                                            )
                                                                    }
                                                                }),
                                                            ))
                                                        }),
                                                    ]))
                                                })
                                            })
                                            .collect();
                                        NodeContent::List(rows)
                                    })
                                }),
                            ])))
                    }))),
            ),
    )
}
