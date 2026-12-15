use astryx_nsh::{
    PowerSearchConfig, PowerSearchField, PowerSearchFilter, PowerSearchFilterValue,
    PowerSearchOperator, PowerSearchOperatorValue, StackCrossAlignment, UiAction, h_stack,
    power_search_token, text,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let operator = PowerSearchOperator {
        key: "is".into(),
        label: Some("is".into()),
        value: PowerSearchOperatorValue {
            r#type: "string".into(),
            ..Default::default()
        },
        ..Default::default()
    };
    let field = PowerSearchField {
        key: "status".into(),
        label: "Status".into(),
        default_operator: Some("is".into()),
        operators: vec![operator.clone()],
        ..Default::default()
    };
    let config = PowerSearchConfig {
        name: "TokenDemo".into(),
        content_search_field_key: None,
        fields: vec![field.clone()],
    };
    let filter = PowerSearchFilter {
        field: "status".into(),
        operator: "is".into(),
        value: PowerSearchFilterValue::string("open"),
        is_read_only: None,
    };
    let status = signal(SharedString::from("Ready"));
    let activated = status;
    let removed = status;
    h_stack()
        .gap(8.0)
        .p(px(24.))
        .v_align(Some(StackCrossAlignment::Center))
        .child(
            power_search_token()
                .config(config)
                .filter(filter)
                .field(field)
                .operator(operator)
                .max_length(60u32)
                .on_click(Some(UiAction::new(move || {
                    activated.set(SharedString::from("Activated"));
                })))
                .on_remove(Some(UiAction::new(move || {
                    removed.set(SharedString::from("Removed"));
                })))
                .is_disabled(false),
        )
        .child(text(move || status.get().to_string()))
}
