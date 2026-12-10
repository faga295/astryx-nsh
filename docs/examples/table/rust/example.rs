use astryx_nsh::{
    CodeBlockLength, NodeContent, TableColumn, TableIdKey, TableRecord, card, pixel, proportional,
    table,
};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    view().p(px(24.0)).child(
        card()
            .width(Some(CodeBlockLength::Points(600.0)))
            .max_width(Some(CodeBlockLength::Css("100%".into())))
            .children(Some(NodeContent::new(|| {
                let columns = vec![
                    TableColumn {
                        key: "name".into(),
                        header: Some("Name".into()),
                        width: Some(proportional(Some(1.0), None)),
                        ..Default::default()
                    },
                    TableColumn {
                        key: "email".into(),
                        header: Some("Email".into()),
                        width: Some(proportional(Some(2.0), None)),
                        ..Default::default()
                    },
                    TableColumn {
                        key: "role".into(),
                        header: Some("Role".into()),
                        width: Some(proportional(Some(1.0), None)),
                        ..Default::default()
                    },
                    TableColumn {
                        key: "age".into(),
                        header: Some("Age".into()),
                        width: Some(pixel(80.0)),
                        ..Default::default()
                    },
                ];
                let users = vec![
                    TableRecord::new([
                        ("id".into(), "1".into()),
                        ("name".into(), "Alice Johnson".into()),
                        ("email".into(), "alice@example.com".into()),
                        ("role".into(), "Engineer".into()),
                        ("age".into(), 30.into()),
                    ]),
                    TableRecord::new([
                        ("id".into(), "2".into()),
                        ("name".into(), "Bob Smith".into()),
                        ("email".into(), "bob@example.com".into()),
                        ("role".into(), "Designer".into()),
                        ("age".into(), 25.into()),
                    ]),
                    TableRecord::new([
                        ("id".into(), "3".into()),
                        ("name".into(), "Charlie Brown".into()),
                        ("email".into(), "charlie@example.com".into()),
                        ("role".into(), "PM".into()),
                        ("age".into(), 35.into()),
                    ]),
                ];
                table()
                    .columns(Some(columns))
                    .data(Some(users))
                    .id_key(Some(TableIdKey::from("id")))
                    .has_hover(true)
            }))),
    )
}
