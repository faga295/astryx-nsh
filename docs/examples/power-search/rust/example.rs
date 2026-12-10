use astryx_nsh::{
    PowerSearchChangeType, PowerSearchConfig, PowerSearchField, PowerSearchFilter,
    PowerSearchFilterValue, PowerSearchOperator, PowerSearchOperatorValue, SelectorOptionData,
    SyncCallbackProp, power_search,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let filters = signal(vec![
        PowerSearchFilter {
            field: "status".into(),
            operator: "is".into(),
            value: PowerSearchFilterValue::enum_value("open"),
            ..Default::default()
        },
        PowerSearchFilter {
            field: "title".into(),
            operator: "contains".into(),
            value: PowerSearchFilterValue::string("dashboard"),
            ..Default::default()
        },
    ]);
    let config = PowerSearchConfig {
        name: "BasicSearch".into(),
        content_search_field_key: None,
        fields: vec![
            PowerSearchField {
                key: "status".into(),
                label: "Status".into(),
                default_operator: Some("is".into()),
                operators: vec![PowerSearchOperator {
                    key: "is".into(),
                    label: Some("is".into()),
                    value: PowerSearchOperatorValue {
                        r#type: "enum".into(),
                        values: Some(vec![
                            SelectorOptionData {
                                value: "open".into(),
                                label: Some("Open".into()),
                                ..Default::default()
                            },
                            SelectorOptionData {
                                value: "in_progress".into(),
                                label: Some("In Progress".into()),
                                ..Default::default()
                            },
                            SelectorOptionData {
                                value: "closed".into(),
                                label: Some("Closed".into()),
                                ..Default::default()
                            },
                        ]),
                        ..Default::default()
                    },
                    ..Default::default()
                }],
                ..Default::default()
            },
            PowerSearchField {
                key: "title".into(),
                label: "Title".into(),
                default_operator: Some("contains".into()),
                operators: vec![PowerSearchOperator {
                    key: "contains".into(),
                    label: Some("contains".into()),
                    value: PowerSearchOperatorValue {
                        r#type: "string".into(),
                        ..Default::default()
                    },
                    ..Default::default()
                }],
                ..Default::default()
            },
        ],
    };

    view().p(px(24.0)).child(
        view().w(relative(1.0)).max_w(px(400.0)).child(
            power_search()
                .config(config)
                .filters(filters)
                .placeholder("Search by status, title...")
                .on_change(Some(SyncCallbackProp::new(
                    move |(next, _, _): (Vec<PowerSearchFilter>, PowerSearchChangeType, u32)| {
                        filters.set(next)
                    },
                ))),
        ),
    )
}
