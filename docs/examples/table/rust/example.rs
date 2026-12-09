use astryx_nsh::{TableColumn, TableRecord, table};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let columns = vec![
        TableColumn {
            key: "name".into(),
            header: Some("Name".into()),
            ..Default::default()
        },
        TableColumn {
            key: "role".into(),
            header: Some("Role".into()),
            ..Default::default()
        },
        TableColumn {
            key: "status".into(),
            header: Some("Status".into()),
            ..Default::default()
        },
    ];
    let data = vec![
        TableRecord::new([
            ("name".into(), "Alice Chen".into()),
            ("role".into(), "Engineer".into()),
            ("status".into(), "Active".into()),
        ]),
        TableRecord::new([
            ("name".into(), "Bob Smith".into()),
            ("role".into(), "Designer".into()),
            ("status".into(), "Active".into()),
        ]),
        TableRecord::new([
            ("name".into(), "Carol Wu".into()),
            ("role".into(), "PM".into()),
            ("status".into(), "Away".into()),
        ]),
    ];
    view()
        .p(px(24.0))
        .child(table().columns(Some(columns)).data(Some(data)))
}
