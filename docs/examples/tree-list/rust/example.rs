use astryx_nsh::{ButtonClickHandler, TreeListItemData, tree_list};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let leaf = |id: &'static str, label: &'static str| TreeListItemData {
        on_click: Some(ButtonClickHandler::new(|_| {})),
        ..TreeListItemData::new(id, label)
    };
    view().p(px(24.)).child(tree_list().items(vec![
        TreeListItemData {
            is_expanded: true,
            children: vec![
                TreeListItemData {
                    children: vec![
                        leaf("button", "Button.tsx"),
                        leaf("card", "Card.tsx"),
                        leaf("list", "List.tsx"),
                    ],
                    ..TreeListItemData::new("components", "components")
                },
                leaf("app", "App.tsx"),
                leaf("index", "index.tsx"),
            ],
            ..TreeListItemData::new("src", "src")
        },
        TreeListItemData {
            children: vec![
                leaf("favicon", "favicon.ico"),
                leaf("index-html", "index.html"),
            ],
            ..TreeListItemData::new("public", "public")
        },
        leaf("pkg", "package.json"),
        leaf("readme", "README.md"),
    ]))
}
