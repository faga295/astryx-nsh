use astryx_nsh::{SectionEdge, SectionVariant, section};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    view()
        .gap(px(12.))
        .child(
            section()
                .padding(4.)
                .dividers(vec![SectionEdge::Bottom])
                .children(Some("Workspace".into())),
        )
        .child(
            section()
                .variant(SectionVariant::Muted)
                .padding_inline_start(6.)
                .children(Some("Recent files".into())),
        )
}
