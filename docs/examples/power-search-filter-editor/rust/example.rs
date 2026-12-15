use astryx_nsh::{
    PowerSearchConfig, PowerSearchEditorMode, PowerSearchField, PowerSearchFilter,
    PowerSearchFilterValue, PowerSearchOperator, PowerSearchOperatorValue,
    PowerSearchPartialFilter, SelectorOptionData, SyncCallbackProp, UiAction,
    power_search_filter_editor, text, v_stack,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let config = PowerSearchConfig {
        name: "FilterEditorDemo".into(),
        content_search_field_key: None,
        fields: vec![PowerSearchField {
            key: "status".into(),
            label: "Status".into(),
            default_operator: Some("is".into()),
            operators: vec![
                PowerSearchOperator {
                    key: "is".into(),
                    label: Some("is".into()),
                    value: PowerSearchOperatorValue {
                        r#type: "string".into(),
                        values: Some(vec![
                            SelectorOptionData {
                                value: "open".into(),
                                label: Some("Open".into()),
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
                },
                PowerSearchOperator {
                    key: "contains".into(),
                    label: Some("contains".into()),
                    value: PowerSearchOperatorValue {
                        r#type: "string".into(),
                        ..Default::default()
                    },
                    ..Default::default()
                },
            ],
            ..Default::default()
        }],
    };
    let filter = signal(Some(PowerSearchFilter {
        field: "status".into(),
        operator: "is".into(),
        value: PowerSearchFilterValue::string("open"),
        is_read_only: None,
    }));
    let status = signal(SharedString::from("Ready"));
    let saved_status = status;
    let cancelled_status = status;
    let cancel = UiAction::new(move || cancelled_status.set(SharedString::from("Cancelled")));
    v_stack()
        .gap(12.0)
        .p(px(24.))
        .max_w(px(420.))
        .child(
            power_search_filter_editor()
                .config(config)
                .filter(PowerSearchPartialFilter {
                    field: "status".into(),
                    operator: Some("is".into()),
                    value: Some(PowerSearchFilterValue::string("open")),
                })
                .mode(PowerSearchEditorMode::Edit)
                .on_save(Some(SyncCallbackProp::new(
                    move |next: Option<PowerSearchFilter>| {
                        let state = if next.is_some() { "Saved" } else { "Deleted" };
                        saved_status.set(SharedString::from(state));
                        filter.set(next);
                    },
                )))
                .on_cancel(Some(cancel))
                .save_button_label(Some("Save".into())),
        )
        .child(text(move || status.get().to_string()))
}
