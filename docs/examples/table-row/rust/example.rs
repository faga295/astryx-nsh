use astryx_nsh::{
    ButtonSize, ButtonVariant, CodeBlockLength, NodeContent, StackAlignment, StackDirection,
    StackWrap, TableDensity, button, card, segmented_control, segmented_control_item, stack, table,
    table_body, table_cell, table_header, table_header_cell, table_row,
};
use nsh_core::prelude::*;

const RELEASES: &[(&str, &str, &str)] = &[
    ("v2.4.0", "Stable", "Alice Johnson"),
    ("v2.5.0-rc.1", "Canary", "Bob Smith"),
    ("v2.3.4", "LTS", "Charlie Brown"),
];

pub fn scene() -> impl IntoElement {
    let density_key = signal(SharedString::new_static("balanced"));
    let has_hover = signal(true);

    view().p(px(24.)).child(
        stack()
            .direction(StackDirection::Vertical)
            .gap(4.0)
            .child(
                stack()
                    .direction(StackDirection::Horizontal)
                    .gap(3.0)
                    .v_align(Some(StackAlignment::Center))
                    .wrap(StackWrap::Wrap)
                    .child(
                        segmented_control()
                            .label("Row density")
                            .value(density_key)
                            .on_change(move |next: &SharedString| density_key.set(next.clone()))
                            .child(segmented_control_item().value("compact").label("Compact"))
                            .child(segmented_control_item().value("balanced").label("Balanced"))
                            .child(segmented_control_item().value("spacious").label("Spacious")),
                    )
                    .child(
                        button(move || {
                            if has_hover.get() {
                                SharedString::new_static("Hover: On")
                            } else {
                                SharedString::new_static("Hover: Off")
                            }
                        })
                        .size(ButtonSize::Sm)
                        .variant(ButtonVariant::Secondary)
                        .on_click(move || has_hover.set(!has_hover.get_untracked())),
                    ),
            )
            .child(
                card()
                    .width(Some(CodeBlockLength::Points(560.0)))
                    .max_width(Some(CodeBlockLength::Css("100%".into())))
                    .children(Some(NodeContent::new(move || {
                        table()
                            .label(Some(SharedString::from("Releases")))
                            .density(move || match density_key.get().as_ref() {
                                "compact" => TableDensity::Compact,
                                "spacious" => TableDensity::Spacious,
                                _ => TableDensity::Balanced,
                            })
                            .has_hover(has_hover)
                            .children(Some(NodeContent::List(vec![
                                NodeContent::new(|| {
                                    table_header().children(NodeContent::new(|| {
                                        table_row().is_header_row(true).children(NodeContent::List(
                                            vec![
                                                NodeContent::new(|| {
                                                    table_header_cell().children(Some(
                                                        NodeContent::from("Version"),
                                                    ))
                                                }),
                                                NodeContent::new(|| {
                                                    table_header_cell().children(Some(
                                                        NodeContent::from("Channel"),
                                                    ))
                                                }),
                                                NodeContent::new(|| {
                                                    table_header_cell()
                                                        .children(Some(NodeContent::from("Owner")))
                                                }),
                                            ],
                                        ))
                                    }))
                                }),
                                NodeContent::new(|| {
                                    table_body().children(NodeContent::List(
                                        RELEASES
                                            .iter()
                                            .map(|(version, channel, owner)| {
                                                let (version, channel, owner) =
                                                    (*version, *channel, *owner);
                                                NodeContent::new(move || {
                                                    table_row().children(NodeContent::List(vec![
                                                        NodeContent::new(move || {
                                                            table_cell().children(Some(
                                                                NodeContent::from(version),
                                                            ))
                                                        }),
                                                        NodeContent::new(move || {
                                                            table_cell().children(Some(
                                                                NodeContent::from(channel),
                                                            ))
                                                        }),
                                                        NodeContent::new(move || {
                                                            table_cell().children(Some(
                                                                NodeContent::from(owner),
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
