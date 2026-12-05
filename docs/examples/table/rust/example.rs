use astryx_nsh::{
    SyncCallbackProp, TableColumn, TableColumnWidth, TablePlugins, TableRecord, TableWidthType,
    UseTableColumnsVirtualizationConfig, UseTablePaginationConfig, UseTableStickyColumnsConfig,
    paginate_data, table, use_table_columns_virtualization, use_table_pagination,
    use_table_sticky_columns,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let column = |key: String, header: String, width| TableColumn {
        key: key.into(),
        header: Some(header.into()),
        width: Some(TableColumnWidth {
            r#type: TableWidthType::Pixel,
            value: width,
            min_width: None,
        }),
        ..Default::default()
    };
    let mut columns = vec![column("project".into(), "Project".into(), 100.)];
    columns.extend((1..=26).map(|week| column(format!("w{week}"), format!("Week {week}"), 88.)));
    let projects = ["Design", "Docs", "Research", "Support"]
        .into_iter()
        .enumerate()
        .map(|(index, name)| {
            let mut fields = vec![("id".into(), name.into()), ("project".into(), name.into())];
            fields.extend((1..=26).map(|week| (format!("w{week}"), (week * (index + 1)).into())));
            TableRecord::new(fields)
        })
        .collect::<Vec<_>>();
    let total = projects.len() as f64;
    let page = signal(1.);
    view().w(px(340.)).h(px(190.)).child(
        table()
            .label(Some("Projects".into()))
            .id_key(Some("id".into()))
            .data(move || Some(paginate_data(&projects, page.get(), 2.).to_vec()))
            .columns(Some(columns))
            .plugins(move || {
                Some(TablePlugins(vec![
                    (
                        "sticky".into(),
                        use_table_sticky_columns(UseTableStickyColumnsConfig {
                            start_keys: Some(vec!["project".into()]),
                            ..Default::default()
                        })
                        .into(),
                    ),
                    (
                        "pagination".into(),
                        use_table_pagination(
                            UseTablePaginationConfig::new(
                                page.get(),
                                SyncCallbackProp::new(move |next| page.set(next)),
                            )
                            .with_items(total, 2.),
                        )
                        .into(),
                    ),
                ]))
            })
            .is_striped(true)
            .virtualization(Some(use_table_columns_virtualization(
                UseTableColumnsVirtualizationConfig {
                    initial_viewport_width: 340.,
                },
            ))),
    )
}
