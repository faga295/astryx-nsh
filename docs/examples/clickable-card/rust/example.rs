use astryx_nsh::clickable_card;
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    view().gap(px(12.)).child(
        clickable_card()
            .label("Read the release notes")
            .href("https://example.org/releases")
            .children(Some("Release notes".into())),
    )
}
