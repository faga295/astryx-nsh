use astryx_nsh::{ButtonClickHandler, TreeListItemData, tree_list};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let selected = signal(None::<&'static str>);
    let leaf = move |id: &'static str, label: &'static str| TreeListItemData {
        is_selected: selected.get() == Some(id),
        on_click: Some(ButtonClickHandler::new(move |_| selected.set(Some(id)))),
        ..TreeListItemData::new(id, label)
    };
    view().p(px(24.)).child(tree_list().items(move || {
        vec![
            TreeListItemData {
                children: vec![leaf("1a", "Report.pdf"), leaf("1b", "Notes.md")],
                ..TreeListItemData::new("1", "Documents")
            },
            TreeListItemData {
                children: vec![leaf("2a", "Photo.jpg")],
                ..TreeListItemData::new("2", "Images")
            },
            leaf("3", "README.md"),
        ]
    }))
}
