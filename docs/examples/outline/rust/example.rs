use astryx_nsh::{OutlineItem, outline};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let items = [
        ("overview", "Overview", 2),
        ("installation", "Installation", 2),
        ("configuration", "Configuration", 3),
        ("api-reference", "API reference", 2),
    ]
    .map(|(id, label, level)| OutlineItem {
        id: id.into(),
        label: label.into(),
        level,
    })
    .to_vec();

    view()
        .p(px(24.0))
        .child(view().w(px(240.0)).child(outline().items(items)))
}
