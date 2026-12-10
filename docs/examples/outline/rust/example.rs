use astryx_nsh::{OutlineItem, outline};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let items = [
        ("showcase-overview", "Overview", 2),
        ("showcase-installation", "Installation", 2),
        ("showcase-theming", "Theming", 2),
        ("showcase-tokens", "Tokens", 3),
        ("showcase-accessibility", "Accessibility", 2),
    ]
    .map(|(id, label, level)| OutlineItem {
        id: id.into(),
        label: label.into(),
        level,
    })
    .to_vec();

    view().p(px(24.0)).child(
        view()
            .w(px(240.0))
            .child(outline().items(items).active_id("showcase-theming")),
    )
}
