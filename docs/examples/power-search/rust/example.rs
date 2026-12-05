use astryx_nsh::{
    PowerSearchChangeType, PowerSearchConfig, PowerSearchField, PowerSearchFilter,
    PowerSearchOperator, PowerSearchOperatorValue, SyncCallbackProp, power_search,
};
use nsh_core::prelude::*;
pub fn scene() -> impl IntoElement {
    let filters = signal(Vec::<PowerSearchFilter>::new());
    let config = PowerSearchConfig {
        name: "projects".into(),
        content_search_field_key: Some("name".into()),
        fields: vec![PowerSearchField {
            key: "name".into(),
            label: "Name".into(),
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
        }],
    };
    power_search()
        .label(Some("Search projects".into()))
        .config(config)
        .filters(filters)
        .on_change(Some(SyncCallbackProp::new(
            move |(next, _, _): (Vec<PowerSearchFilter>, PowerSearchChangeType, u32)| {
                filters.set(next)
            },
        )))
}
