use astryx_nsh::{ButtonClickHandler, NodeContent, TreeListItemData, tree_list};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let file = signal("Choose a file");
    let item = move |id, label: &'static str| TreeListItemData {
        is_selected: file.get() == label,
        on_click: Some(ButtonClickHandler::new(move |_| file.set(label))),
        ..TreeListItemData::new(id, label)
    };
    view()
        .gap(px(16.))
        .child(
            tree_list()
                .header(NodeContent::from("Files"))
                .items(move || {
                    vec![
                        TreeListItemData {
                            is_expanded: true,
                            children: vec![
                                TreeListItemData {
                                    description: Some("Meeting notes".into()),
                                    ..item("notes", "Notes")
                                },
                                TreeListItemData {
                                    is_disabled: true,
                                    ..TreeListItemData::new("private", "Private folder")
                                },
                            ],
                            ..TreeListItemData::new("docs", "Documents")
                        },
                        item("images", "Images"),
                    ]
                }),
        )
        .child(text(move || file.get()))
}
